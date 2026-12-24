/**
 Ordering every fitting offer of the kind a job needs by hourly price, naming
 each answer's price, region and read date, and naming the fallback when a
 provider's price list is stale or unreadable.

 A job that declares no need runs only on container offers (this workstation's
 Podman, then Beam's container sandbox and Google Cloud Run jobs in price order);
 a job that declares a need only a virtual machine meets runs only on virtual
 machine offers (this workstation's libvirt, then Beam and Google Cloud Compute
 Engine in price order). No offer of the other kind is ever included.

 This workstation is not one of these cloud offers: it is tried first while the
 `LXO` probe admits it and costs nothing by the hour. Among cloud offers of the
 needed kind, a priced offer precedes every unpriced one; priced offers sort
 cheapest first, with ties in provider order; unpriced offers follow in provider
 order and their own fallback order.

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
  NO_PRICE_RATE,
  type PriceListStatus,
} from '../price-lists/price-list-types.ts';
import {
  beamAllocation,
  beamTiersToTry,
} from '../beam/size.ts';
import {
  machineKindForNeeds,
  type MachineKind,
} from '../machine-kind.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Types

/**
 One cloud provider offer in the price order the virtual provider tries.

 @example
 ```ts
 const offer: CloudOffer = { args: { name: 'dev-01' }, description: 'Beam spot tier in region global', kind: 'virtual-machine', priceReadOn: '2026-12-19', priceStatus: 'current', priceUsdPerHour: 0.036, provider: 'beam', region: 'global' };
 ```
 */
export type CloudOffer = {
  /**
   Whether this offer runs a container or a virtual machine.
   */
  readonly kind: MachineKind;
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
   Hourly rate in USD, absent when the provider's price list was unreadable.
   */
  readonly priceUsdPerHour?: number;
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
  readonly notes: readonly string[];
};

//endregion Types

//region Ordering

/**
 One cloud offer paired with its fallback sequence number.
 */
type OrderedCloudOffer = {
  readonly offer: CloudOffer;
  readonly order: number;
};

/**
 Rank of a provider for a price tie, keeping Beam before Google Cloud and the
 container route of each provider before its virtual-machine route.

 @param provider - provider word

 @returns tie-break rank, smaller first

 @example
 ```ts
 providerRank('beam-container'); // 1
 ```
 */
const PROVIDER_TIE_ORDER: readonly CloudOffer['provider'][] = [
  'beam',
  'beam-container',
  'gcloud',
  'gcloud-run',
];

/**
 Rank of a provider for a price tie, keeping Beam before Google Cloud and the
 container route of each provider before its virtual-machine route.

 @param provider - provider word

 @returns tie-break rank, smaller first

 @example
 ```ts
 providerRank('beam-container'); // 1
 ```
 */
function providerRank(provider: CloudOffer['provider'],): number {
  return PROVIDER_TIE_ORDER.indexOf(provider,);
}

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

/**
 Orders cloud offers cheapest first by hourly price, with priced offers before
 unpriced ones and unpriced offers in their own fallback sequence.

 @param offers - offers in provider fallback order

 @returns offers sorted in the price order the create tries

 @example
 ```ts
 const ordered = orderCloudOffers({ offers });
 ```
 */
function orderCloudOffers(offers: readonly CloudOffer[],): readonly CloudOffer[] {
  /**
   Offers paired with their original fallback sequence.
   */
  const entries: readonly OrderedCloudOffer[] = offers.map(function withOrder(
    offer,
    order,
  ): OrderedCloudOffer {
    return {
      offer,
      order,
    };
  },);
  return entries
    .toSorted(function compare(
      left: OrderedCloudOffer,
      right: OrderedCloudOffer,
    ) {
      if ((left.offer
        .priceUsdPerHour
        !== undefined)
        && (right.offer
          .priceUsdPerHour
          !== undefined)) {
        if (left.offer
          .priceUsdPerHour
          !== right.offer
            .priceUsdPerHour) {
          return left.offer
            .priceUsdPerHour
            - right.offer
              .priceUsdPerHour;
        }
        /**
         Tie rank between the two offers' providers.
         */
        const ranks = providerRank(left.offer
          .provider,) - providerRank(right.offer
            .provider,);
        if (ranks !== 0)
          return ranks;
        return left.order - right.order;
      }
      if (left.offer
        .priceUsdPerHour
        !== undefined)
        return -1;
      if (right.offer
        .priceUsdPerHour
        !== undefined)
        return 1;
      /**
       Tie rank between the two unpriced offers' providers.
       */
      const ranks = providerRank(left.offer
        .provider,) - providerRank(right.offer
          .provider,);
      if (ranks !== 0)
        return ranks;
      return left.order - right.order;
    },)
    .map(function offerOf(entry: OrderedCloudOffer,) {
      return entry.offer;
    },);
}

/**
 Builds the ordered offers of the kind this job needs and the named fallback
 notes for their price lists.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @param gcloudOffers - Google Cloud virtual-machine offers built from its price list

 @param gcloudPrices - Google Cloud Compute Engine price list answer

 @param cloudRunPrices - Cloud Run price list answer

 @param cloudRunOffers - Cloud Run offers, built from the price list when omitted

 @param exclusions - places that cannot make the request's image: Beam and the container places are offered
 nothing, and the caller lists no Google Cloud offer for one

 @returns ordered offers and fallback notes

 @example
 ```ts
 const plan = planCloudOffers({ args, beamPrices, cloudRunPrices, exclusions, gcloudOffers, gcloudPrices });
 ```
 */
export function planCloudOffers({
  args,
  beamPrices,
  cloudRunOffers,
  cloudRunPrices,
  exclusions,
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
   Machine kind the job's declared needs select.
   */
  const kind = machineKindForNeeds(args.needs ?? [],);
  /**
   Offers collected of that kind only.
   */
  const offers: CloudOffer[] = [];
  /**
   Named fallback notes of the price lists this kind uses.
   */
  const notes: string[] = [];
  /**
   Whether Beam can run this request: Beam has no named server types or locations.
   */
  const beamCanRun = (((args.serverType ?? '') === '') && ((args.location ?? '') === ''));
  if (kind === 'virtual-machine') {
    if (beamCanRun && (!exclusions.has('beam',))) {
      /**
       Numbers a Beam machine would be made at.
       */
      const allocation = beamAllocation({
        request: {
          ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
          ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
        },
      },);
      for (const tier of beamTiersToTry()) {
        /**
         Hourly rate at Beam's published rates, or the no-rate sentinel when unreadable.
         */
        const priceUsdPerHour = beamPriceUsd({
          memoryGiB: allocation.memoryGiB,
          prices: beamPrices,
          tier,
          vcpus: allocation.vcpus,
        },);
        offers.push({
          args: beamOfferArgs({
            args,
            tier,
          },),
          description: `Beam ${tier} tier for ${String(allocation.vcpus,)} vCPUs and ${String(allocation.memoryGiB,)} GiB`,
          ...((priceUsdPerHour === NO_PRICE_RATE) ? {} : { priceUsdPerHour, }),
          ...((beamPrices.readOn === undefined) ? {} : { priceReadOn: beamPrices.readOn, }),
          ...((beamPrices.reason === undefined) ? {} : { priceReason: beamPrices.reason, }),
          kind,
          priceStatus: beamPrices.status,
          provider: 'beam',
          region: 'global',
        },);
      }
    }
    for (const offer of gcloudOffers) {
      offers.push({
        args: gcloudOfferArgs({
          args,
          offer,
        },),
        description: `Google Cloud ${offer.machineType}${offer.custom ? ' custom' : ''} on ${offer.model} in ${offer.zone}`,
        ...((offer.priceUsdPerHour === undefined) ? {} : { priceUsdPerHour: offer.priceUsdPerHour, }),
        ...((offer.priceReadOn === undefined) ? {} : { priceReadOn: offer.priceReadOn, }),
        ...((offer.priceReason === undefined) ? {} : { priceReason: offer.priceReason, }),
        kind,
        priceStatus: offer.priceStatus,
        provider: 'gcloud',
        region: offer.region,
      },);
    }
    notes.push(
      priceListFallbackNote({
        prices: beamPrices,
        provider: 'Beam',
      },),
      priceListFallbackNote({
        prices: gcloudPrices,
        provider: 'Google Cloud',
      },),
      exclusions.get('beam',) ?? '',
      exclusions.get('gcloud',) ?? '',
    );
  }
  else {
    // Beam's container CLI takes no location.
    if ((!exclusions.has('beam-container',)) && ((args.location ?? '') === '')) {
      /**
       Numbers a Beam container sandbox would be made at.
       */
      const allocation = beamAllocation({
        request: {
          ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
          ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
        },
      },);
      /**
       Hourly sandbox rate at Beam's published performance rates.
       */
      const priceUsdPerHour = beamPriceUsd({
        memoryGiB: allocation.memoryGiB,
        prices: beamPrices,
        tier: 'performance',
        vcpus: allocation.vcpus,
      },);
      offers.push({
        args: beamContainerOfferArgs({
          args,
          memoryGiB: allocation.memoryGiB,
          vcpus: allocation.vcpus,
        },),
        description: `Beam container sandbox for ${String(allocation.vcpus,)} vCPUs and ${String(allocation.memoryGiB,)} GiB`,
        ...((priceUsdPerHour === NO_PRICE_RATE) ? {} : { priceUsdPerHour, }),
        ...((beamPrices.readOn === undefined) ? {} : { priceReadOn: beamPrices.readOn, }),
        ...((beamPrices.reason === undefined) ? {} : { priceReason: beamPrices.reason, }),
        kind,
        priceStatus: beamPrices.status,
        provider: 'beam-container',
        region: 'global',
      },);
    }
    /**
     Cloud Run prices read for this kind, or the empty fallback when omitted.
     */
    const runPrices: CloudRunPriceListRead = cloudRunPrices ?? {
      reason: 'Cloud Run price list was not read',
      status: 'unavailable',
    };
    /**
     Cloud Run offers built from the price list when the caller supplied none.
     */
    const runOffers = exclusions.has('gcloud-run',) ? [] : cloudRunOffers ?? gcloudRunPricedOffers({
      args: {
        name: args.name,
        ...((args.location === undefined) ? {} : { location: args.location, }),
        ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
        ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
      },
      prices: runPrices,
    },);
    for (const offer of runOffers) {
      offers.push({
        args: gcloudRunOfferArgs({
          args,
          offer,
        },),
        description: `Google Cloud Run job for ${String(offer.vcpus,)} vCPUs and ${String(offer.memoryGiB,)} GiB in ${offer.region}`,
        ...((offer.priceUsdPerHour === undefined) ? {} : { priceUsdPerHour: offer.priceUsdPerHour, }),
        ...((offer.priceReadOn === undefined) ? {} : { priceReadOn: offer.priceReadOn, }),
        ...((offer.priceReason === undefined) ? {} : { priceReason: offer.priceReason, }),
        kind,
        priceStatus: offer.priceStatus,
        provider: 'gcloud-run',
        region: offer.region,
      },);
    }
    notes.push(
      priceListFallbackNote({
        prices: beamPrices,
        provider: 'Beam',
      },),
      priceListFallbackNote({
        prices: runPrices,
        provider: 'Cloud Run',
      },),
      exclusions.get('beam-container',) ?? '',
      exclusions.get('gcloud-run',) ?? '',
      ...beamContainerLocationNotes(args,),
    );
  }
  return {
    notes: notes.filter(function nonEmpty(note,) {
      return note !== '';
    },),
    offers: orderCloudOffers(offers,),
  };
}

//endregion Ordering

export type { VirtualCreateRequest, } from './create-attempt.ts';
