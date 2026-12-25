/**
 Collecting every offer that fits a job and handing them to the rule that orders
 them by what they are worth (`offers-worth-their-price.ts`), naming the fallback
 when a provider's price list is stale or unreadable.

 A job that declares no need is offered containers and whole machines: a
 container that costs no more than the same company's machine is tried first, and
 a machine takes the job before a dearer container does. A job that declares a
 need only a virtual machine meets is offered virtual machines alone, and only
 those of the providers whose machines meet that need.

 This workstation is not one of these cloud offers: it is tried first while the
 `LXO` probe admits it and costs nothing by the hour. Unpriced offers follow
 every priced one, in the order they are handed in.

 @module
 */

import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import { beamContainerLocationNotes, } from './beam-container-exclusion-notes.ts';
import {
  beamContainerOfferArgs,
  beamOfferArgs,
  gcloudOfferArgs,
  gcloudRunOfferArgs,
} from './create-offer-args.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import {
  gcloudRunPricedOffers,
  type CloudRunPricedOffer,
} from '../gcloud-run/offers.ts';
import {
  beamPriceUsd,
  type BeamPriceListRead,
} from '../price-lists/beam-price-list.ts';
import type {
  CloudRunPriceListRead,
} from '../price-lists/cloudrun-price-list.ts';
import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import {
  offersWorthTheirPrice,
  type OfferLeftOut,
  type OfferWithAPrice,
} from '../offers-worth-their-price.ts';
import { providersWithoutTheNeed, } from '../which-providers-meet-a-need.ts';
import {
  NO_PRICE_RATE,
  type PriceListStatus,
} from '../price-lists/price-list-types.ts';
import {
  PREFERRED_TIER,
  type BeamTier,
} from '../beam/config.ts';
import {
  beamAllocation,
  beamTiersToTry,
  type BeamAllocation,
} from '../beam/size.ts';
import type { SizeRequest, } from '../size-request.ts';
import { machineKindForNeeds, } from '../machine-kind.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Types

/**
 One cloud provider offer in the price order the virtual provider tries.

 @example
 ```ts
 const offer: CloudOffer = { args: { name: 'dev-01' }, description: 'Beam spot tier in region global', kind: 'virtual-machine', priceReadOn: '2026-12-19', priceStatus: 'current', priceUsdPerHour: 0.036, provider: 'beam', region: 'global', company: 'Beam', memoryGiB: 8, oneLimitForContainersAndMachines: true, vcpus: 4 };
 ```
 */
export type CloudOffer = OfferWithAPrice & {
  /**
   Provider that would make the machine.
   */
  readonly provider: 'beam' | 'beam-container' | 'gcloud' | 'gcloud-run';
  /**
   Region the machine would stand in.
   */
  readonly region: string;
  /**
   Short words naming the machine and offer.
   */
  readonly description: string;
  /**
   Calendar day the price was read, absent when it was unreadable.
   */
  readonly priceReadOn?: string;
  /**
   Whether the price came from a current list, stale copy, or no list.
   */
  readonly priceStatus: PriceListStatus;
  /**
   Why a stale or unavailable price list fell back.
   */
  readonly priceReason?: string;
  /**
   Exact create arguments this offer passes to its provider.
   */
  readonly args: VirtualCreateRequest;
};

/**
 The ordered cloud offers and the named fallback notes that go with them.
 */
export type CloudOfferPlan = {
  readonly offers: readonly CloudOffer[];
  /**
   The containers among them that cost no more than the machine they replace,
   which are tried before everything else.
   */
  readonly preferredContainers: readonly CloudOffer[];
  /**
   Containers never tried, because the same company's machine costs less.
   */
  readonly leftOut: readonly OfferLeftOut<CloudOffer>[];
  readonly notes: readonly string[];
};

//endregion Types

//region Companies

/**
 How each company's offers are compared with one another.

 Beam counts containers and machines against one limit ("Concurrent vCPUs is the
 total CPU running at once across VMs, sandboxes, and serverless apps",
 `https://www.beam.cloud/pricing.md`, read on 2026-12-25). Google counts Cloud Run
 jobs apart from Compute Engine machines
 (`https://cloud.google.com/run/quotas`).
 */
const BEAM_COMPANY = {
  company: 'Beam',
  oneLimitForContainersAndMachines: true,
} as const;

/**
 Google Cloud's side of the same comparison; see {@link BEAM_COMPANY}.
 */
const GOOGLE_COMPANY = {
  company: 'Google Cloud',
  oneLimitForContainersAndMachines: false,
} as const;

//endregion Companies

//region Notes

/**
 Builds the named fallback note for one provider's price list, or empty text when
 it is current.

 @param provider - provider name a person reads

 @param prices - price list answer

 @returns fallback note, or empty text

 @example
 ```ts
 priceListFallbackNote({ prices, provider: 'Beam' });
 ```
 */
function priceListFallbackNote({
  prices,
  provider,
}: {
  readonly prices: {
    readonly status: PriceListStatus;
    readonly readOn?: string;
    readonly reason?: string;
  };
  readonly provider: string;
},): string {
  if (prices.status === 'stale') {
    return `mvm: using the stale ${provider} price list read on ${prices.readOn ?? 'an unrecorded date'} (${prices.reason ?? 'refresh failed'})`;
  }
  if (prices.status === 'unavailable') {
    return `mvm: ${provider} price list could not be read (${prices.reason ?? 'unknown reason'}); its machines fall back to unpriced provider order after priced machines`;
  }
  return '';
}

//endregion Notes

//region Offers of one provider

/**
 What Beam's price list says about an offer, in an offer's own fields.

 @param allocation - virtual CPUs and memory of the offer

 @param prices - Beam price list answer

 @param tier - capacity tier the offer asks for

 @returns the price fields

 @example
 ```ts
 beamPriceFields({ allocation: { memoryGiB: 8, vcpus: 4 }, prices, tier: 'spot' });
 ```
 */
function beamPriceFields({
  allocation,
  prices,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly prices: BeamPriceListRead;
  readonly tier: BeamTier;
},): Pick<CloudOffer, 'priceReadOn' | 'priceReason' | 'priceStatus' | 'priceUsdPerHour'> {
  /**
   Hourly rate at Beam's published rates, or the no-rate sentinel when unreadable.
   */
  const priceUsdPerHour = beamPriceUsd({
    memoryGiB: allocation.memoryGiB,
    prices,
    tier,
    vcpus: allocation.vcpus,
  },);
  return {
    ...((priceUsdPerHour === NO_PRICE_RATE) ? {} : { priceUsdPerHour, }),
    ...((prices.readOn === undefined) ? {} : { priceReadOn: prices.readOn, }),
    ...((prices.reason === undefined) ? {} : { priceReason: prices.reason, }),
    priceStatus: prices.status,
  };
}

/**
 Beam's container sandbox on each tier. Without a price list nothing shows that a
 dearer tier is worth its price, so only the cheapest tier is offered then.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @returns one offer per tier

 @example
 ```ts
 beamContainerOffers({ args: { name: 'dev-01' }, beamPrices });
 ```
 */
function beamContainerOffers({
  args,
  beamPrices,
}: {
  readonly args: VirtualCreateRequest;
  readonly beamPrices: BeamPriceListRead;
},): readonly CloudOffer[] {
  /**
   Numbers a Beam container sandbox would be made at.
   */
  const allocation = beamAllocation({ request: floorsOf(args,), },);
  return beamTiersToTry()
    .map(function onTier(tier,): CloudOffer {
      return {
        ...BEAM_COMPANY,
        ...allocation,
        ...beamPriceFields({
          allocation,
          prices: beamPrices,
          tier,
        },),
        args: beamContainerOfferArgs({
          args,
          memoryGiB: allocation.memoryGiB,
          tier,
          vcpus: allocation.vcpus,
        },),
        description: `Beam container sandbox on the ${tier} tier for ${String(allocation.vcpus,)} vCPUs and ${String(allocation.memoryGiB,)} GiB`,
        kind: 'container',
        provider: 'beam-container',
        region: 'global',
      };
    },)
    .filter(function worthOffering(offer,) {
      return (offer.priceUsdPerHour !== undefined) || (offer.args
        .cpuTier
        === PREFERRED_TIER);
    },);
}

/**
 Beam's virtual machine on each tier.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @returns one offer per tier

 @example
 ```ts
 beamMachineOffers({ args: { name: 'dev-01' }, beamPrices });
 ```
 */
function beamMachineOffers({
  args,
  beamPrices,
}: {
  readonly args: VirtualCreateRequest;
  readonly beamPrices: BeamPriceListRead;
},): readonly CloudOffer[] {
  /**
   Numbers a Beam machine would be made at.
   */
  const allocation = beamAllocation({ request: floorsOf(args,), },);
  return beamTiersToTry()
    .map(function onTier(tier,): CloudOffer {
      return {
        ...BEAM_COMPANY,
        ...allocation,
        ...beamPriceFields({
          allocation,
          prices: beamPrices,
          tier,
        },),
        args: beamOfferArgs({
          args,
          tier,
        },),
        description: `Beam ${tier} tier for ${String(allocation.vcpus,)} vCPUs and ${String(allocation.memoryGiB,)} GiB`,
        kind: 'virtual-machine',
        provider: 'beam',
        region: 'global',
      };
    },);
}

/**
 Google Cloud's Compute Engine machines.

 @param args - base virtual create request

 @param offers - offers built from Google Cloud's catalogue and price list

 @returns the same machines as cloud offers

 @example
 ```ts
 gcloudMachineOffers({ args: { name: 'dev-01' }, offers });
 ```
 */
function gcloudMachineOffers({
  args,
  offers,
}: {
  readonly args: VirtualCreateRequest;
  readonly offers: readonly GcloudPricedOffer[];
},): readonly CloudOffer[] {
  return offers.map(function machine(offer,): CloudOffer {
    return {
      ...GOOGLE_COMPANY,
      args: gcloudOfferArgs({
        args,
        offer,
      },),
      description: `Google Cloud ${offer.machineType}${offer.custom ? ' custom' : ''} on ${offer.model} in ${offer.zone}`,
      ...((offer.priceUsdPerHour === undefined) ? {} : { priceUsdPerHour: offer.priceUsdPerHour, }),
      ...((offer.priceReadOn === undefined) ? {} : { priceReadOn: offer.priceReadOn, }),
      ...((offer.priceReason === undefined) ? {} : { priceReason: offer.priceReason, }),
      kind: 'virtual-machine',
      memoryGiB: offer.memoryGiB,
      priceStatus: offer.priceStatus,
      provider: 'gcloud',
      region: offer.region,
      vcpus: offer.vcpus,
    };
  },);
}

/**
 Google Cloud Run's jobs.

 @param args - base virtual create request

 @param offers - offers built from the Cloud Run price list

 @returns the same jobs as cloud offers

 @example
 ```ts
 cloudRunJobOffers({ args: { name: 'dev-01' }, offers });
 ```
 */
function cloudRunJobOffers({
  args,
  offers,
}: {
  readonly args: VirtualCreateRequest;
  readonly offers: readonly CloudRunPricedOffer[];
},): readonly CloudOffer[] {
  return offers.map(function job(offer,): CloudOffer {
    return {
      ...GOOGLE_COMPANY,
      args: gcloudRunOfferArgs({
        args,
        offer,
      },),
      description: `Google Cloud Run job for ${String(offer.vcpus,)} vCPUs and ${String(offer.memoryGiB,)} GiB in ${offer.region}`,
      ...((offer.priceUsdPerHour === undefined) ? {} : { priceUsdPerHour: offer.priceUsdPerHour, }),
      ...((offer.priceReadOn === undefined) ? {} : { priceReadOn: offer.priceReadOn, }),
      ...((offer.priceReason === undefined) ? {} : { priceReason: offer.priceReason, }),
      kind: 'container',
      memoryGiB: offer.memoryGiB,
      priceStatus: offer.priceStatus,
      provider: 'gcloud-run',
      region: offer.region,
      vcpus: offer.vcpus,
    };
  },);
}

/**
 The floors a request wrote, without the ones it left out.

 @param args - virtual create request

 @returns the written floors

 @example
 ```ts
 floorsOf({ name: 'dev-01', vcpus: 4 }); // { vcpus: 4 }
 ```
 */
function floorsOf(args: VirtualCreateRequest,): SizeRequest {
  return {
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  };
}

//endregion Offers of one provider

//region Plan

/**
 Collects every offer this job may run on, orders them by what they are worth,
 and names the fallback notes of the price lists they were read from.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @param gcloudOffers - Google Cloud virtual-machine offers built from its price list

 @param gcloudPrices - Google Cloud Compute Engine price list answer

 @param cloudRunPrices - Cloud Run price list answer

 @param cloudRunOffers - Cloud Run offers, built from the price list when omitted

 @param exclusions - places that cannot make the request's image: Beam and the container places are offered
 nothing, and the caller lists no Google Cloud offer for one

 @returns ordered offers, the containers left out, and fallback notes

 @example
 ```ts
 const plan = planCloudOffers({ args, beamPrices, cloudRunPrices, exclusions, gcloudOffers, gcloudPrices });
 ```
 */
export function planCloudOffers({
  args,
  beamPrices,
  cloudRunOffers,
  cloudRunPrices = {
    reason: 'Cloud Run price list was not read',
    status: 'unavailable',
  },
  exclusions: imageExclusions,
  gcloudOffers,
  gcloudPrices,
}: {
  readonly args: VirtualCreateRequest;
  readonly beamPrices: BeamPriceListRead;
  readonly cloudRunOffers?: readonly CloudRunPricedOffer[];
  readonly cloudRunPrices?: CloudRunPriceListRead;
  readonly exclusions: ImageExclusions;
  readonly gcloudOffers: readonly GcloudPricedOffer[];
  readonly gcloudPrices: GcloudPriceListRead;
},): CloudOfferPlan {
  /**
   Whether a container can run this job.
   */
  const aContainerWillDo = machineKindForNeeds(args.needs ?? [],) === 'container';
  /**
   Places that cannot make the image or cannot meet a declared need, with why.
   */
  const exclusions: ImageExclusions = new Map([
    ...imageExclusions,
    ...providersWithoutTheNeed(args.needs ?? [],),
  ],);
  /**
   Whether the caller named a place; Beam places everything itself.
   */
  const placeNamed = (args.location ?? '') !== '';
  /**
   Whether the caller named a machine type; Beam has none.
   */
  const typeNamed = (args.serverType ?? '') !== '';
  /**
   Beam's machines of the size, which show what the size costs there also when
   they cannot run this job.
   */
  const beamMachines = beamMachineOffers({
    args,
    beamPrices,
  },);
  /**
   Whether Beam's machines can run it.
   */
  const beamMachinesWillDo = (!placeNamed) && (!typeNamed) && (!exclusions.has('beam',));
  /**
   Containers and machines of every provider, containers first where prices tie
   or are unknown, and Beam before Google Cloud.
   */
  const collected: readonly CloudOffer[] = [
    ...((aContainerWillDo && (!placeNamed) && (!exclusions.has('beam-container',)))
      ? beamContainerOffers({
        args,
        beamPrices,
      },)
      : []),
    ...(beamMachinesWillDo ? beamMachines : []),
    ...gcloudMachineOffers({
      args,
      offers: gcloudOffers,
    },),
    ...((aContainerWillDo && (!exclusions.has('gcloud-run',)))
      ? cloudRunJobOffers({
        args,
        offers: cloudRunOffers ?? gcloudRunPricedOffers({
          args: {
            name: args.name,
            ...((args.location === undefined) ? {} : { location: args.location, }),
            ...floorsOf(args,),
          },
          prices: cloudRunPrices,
        },),
      },)
      : []),
  ];
  return {
    notes: [
      priceListFallbackNote({
        prices: beamPrices,
        provider: 'Beam',
      },),
      priceListFallbackNote({
        prices: gcloudPrices,
        provider: 'Google Cloud',
      },),
      ...(aContainerWillDo
        ? [
          priceListFallbackNote({
            prices: cloudRunPrices,
            provider: 'Cloud Run',
          },),
          exclusions.get('beam-container',) ?? '',
          exclusions.get('gcloud-run',) ?? '',
          ...beamContainerLocationNotes(args,),
        ]
        : []),
      exclusions.get('beam',) ?? '',
      exclusions.get('gcloud',) ?? '',
    ].filter(function nonEmpty(note,) {
      return note !== '';
    },),
    ...offersWorthTheirPrice({
      offers: collected,
      pricedOnly: beamMachinesWillDo ? [] : beamMachines,
    },),
  };
}

//endregion Plan

export type { VirtualCreateRequest, } from './create-attempt.ts';
