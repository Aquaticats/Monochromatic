/**
 The containers and machines each provider offers for one job, in the shape the
 plan orders (`create-offers.ts`).

 @module
 */

import {
  PREFERRED_TIER,
  type BeamTier,
} from '../beam/config.ts';
import type { AwsChainOffer, } from '../aws/chain-offers.ts';
import {
  beamAllocation,
  beamTiersForRental,
  type BeamAllocation,
} from '../beam/size.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import {
  beamPriceUsd,
  type BeamPriceListRead,
} from '../price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import type { SizeRequest, } from '../size-request.ts';
import type { CloudOffer, } from './cloud-offer.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import {
  awsOfferArgs,
  beamContainerOfferArgs,
  beamOfferArgs,
  gcloudOfferArgs,
  gcloudRunOfferArgs,
} from './create-offer-args.ts';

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
 Amazon's side of the same comparison; Amazon sells no container mvm can use.
 */
const AMAZON_COMPANY = {
  company: 'Amazon',
  oneLimitForContainersAndMachines: false,
} as const;

/**
 Google Cloud's side of the same comparison; see {@link BEAM_COMPANY}.
 */
const GOOGLE_COMPANY = {
  company: 'Google Cloud',
  oneLimitForContainersAndMachines: false,
} as const;

//endregion Companies

//region Offers of one provider

/**
 The floors a request wrote, without the ones it left out.

 @param args - virtual create request

 @returns the written floors

 @example
 ```ts
 floorsOf({ name: 'dev-01', vcpus: 4 }); // { vcpus: 4 }
 ```
 */
export function floorsOf(args: VirtualCreateRequest,): SizeRequest {
  return {
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  };
}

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
export function beamContainerOffers({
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
  /**
   Capacity tiers this rental kind may take, cheapest first.
   */
  const tiers = beamTiersForRental(args.rental === undefined ? {} : { rental: args.rental, },);
  /**
   Cheapest tier of this rental kind, kept alone when no price list shows a dearer one is worth its price.
   */
  const first = tiers[0] ?? PREFERRED_TIER;
  return tiers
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
        spot: false,
      };
    },)
    .filter(function worthOffering(offer,) {
      return (offer.priceUsdPerHour !== undefined) || (offer.args
        .cpuTier
        === first);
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
export function beamMachineOffers({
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
  return beamTiersForRental(args.rental === undefined ? {} : { rental: args.rental, },)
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
        spot: tier === PREFERRED_TIER,
      };
    },);
}

/**
 Amazon's EC2 machines, each with the price the size listing read. Every line
 says that Amazon keeps no template between runs, so each later run pays the
 setup again on a fresh machine.

 @param args - base virtual create request

 @param offers - offers built from Amazon's size listing, spot prices and limits

 @returns the same machines as cloud offers

 @example
 ```ts
 awsMachineOffers({ args: { name: 'dev-01' }, offers });
 ```
 */
export function awsMachineOffers({
  args,
  offers,
}: {
  readonly args: VirtualCreateRequest;
  readonly offers: readonly AwsChainOffer[];
},): readonly CloudOffer[] {
  return offers.map(function machine({
    offer,
    priceReadOn,
    priceReason,
    priceStatus,
  },): CloudOffer {
    return {
      ...AMAZON_COMPANY,
      args: awsOfferArgs({
        args,
        offer,
      },),
      description: `AWS ${offer.name} ${offer.market} in ${offer.region}, which keeps no template between runs so each run prepares a fresh machine from scratch`,
      ...((offer.usdPerHour === undefined) ? {} : { priceUsdPerHour: offer.usdPerHour, }),
      ...((priceReadOn === undefined) ? {} : { priceReadOn, }),
      ...((priceReason === undefined) ? {} : { priceReason, }),
      kind: 'virtual-machine',
      memoryGiB: offer.memoryGiB,
      priceStatus,
      provider: 'aws',
      region: offer.region,
      spot: offer.market === 'spot',
      vcpus: offer.vcpus,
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
export function gcloudMachineOffers({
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
      spot: offer.model === 'SPOT',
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
export function cloudRunJobOffers({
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
      spot: false,
      vcpus: offer.vcpus,
    };
  },);
}

//endregion Offers of one provider
