/**
 Ordering every fitting Beam and Google Cloud machine offer by hourly price,
 naming each answer's price, region and read date, and naming the fallback when
 a provider's price list is stale or unreadable.

 This workstation is not one of these offers: it is tried first while the `LXO`
 probe admits it and costs nothing by the hour. Among cloud offers, a priced
 offer precedes every unpriced one; priced offers sort cheapest first, with ties
 in provider order Beam before Google Cloud; unpriced offers of an unreadable
 list follow in provider order and their own fallback order.

 @module
 */

import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import {
  beamPriceUsd,
  type BeamPriceListRead,
} from '../price-lists/beam-price-list.ts';
import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import {
  NO_PRICE_RATE,
  type PriceListStatus,
} from '../price-lists/price-list-types.ts';
import {
  beamAllocation,
  beamTiersToTry,
} from '../beam/size.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Types

/**
 One cloud provider offer in the price order the virtual provider tries.

 @example
 ```ts
 const offer: CloudOffer = { args: { name: 'dev-01' }, description: 'Beam spot tier in region global', priceReadOn: '2026-12-19', priceStatus: 'current', priceUsdPerHour: 0.036, provider: 'beam', region: 'global' };
 ```
 */
export type CloudOffer = {
  /**
   Provider that would make the machine.
   */
  readonly provider: 'beam' | 'gcloud';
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

//region Provider arguments

/**
 Builds Beam's create arguments for one tier offer.

 @param args - base virtual create request

 @param tier - Beam capacity tier this offer asks for

 @returns Beam create arguments pinned to that tier and a zero quota wait

 @example
 ```ts
 const args = beamOfferArgs({ args: { name: 'dev-01' }, tier: 'spot' });
 ```
 */
function beamOfferArgs({
  args,
  tier,
}: {
  readonly args: VirtualCreateRequest;
  readonly tier: 'performance' | 'shared' | 'spot';
},): VirtualCreateRequest {
  return {
    cpuTier: tier,
    name: args.name,
    quotaWaitSeconds: 0,
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.network === undefined) ? {} : { network: args.network, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.screen === undefined) ? {} : { screen: args.screen, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  };
}

/**
 Builds Google Cloud's create arguments for one priced offer.

 @param args - base virtual create request

 @param offer - Google Cloud offer chosen from the provider listing

 @returns Google Cloud create arguments pinned to the offer's zone, type and model

 @example
 ```ts
 const args = gcloudOfferArgs({ args: { name: 'dev-01' }, offer });
 ```
 */
function gcloudOfferArgs({
  args,
  offer,
}: {
  readonly args: VirtualCreateRequest;
  readonly offer: GcloudPricedOffer;
},): VirtualCreateRequest {
  return {
    location: offer.zone,
    name: args.name,
    provisioningModel: offer.model,
    ...((offer.custom) ? {
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    } : { serverType: offer.machineType, }),
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.network === undefined) ? {} : { network: args.network, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...((args.screen === undefined) ? {} : { screen: args.screen, }),
  };
}

//endregion Provider arguments

//region Ordering

/**
 One cloud offer paired with its fallback sequence number.
 */
type OrderedCloudOffer = {
  readonly offer: CloudOffer;
  readonly order: number;
};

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
        if (left.offer
          .provider
          !== right.offer
            .provider) {
          return (left.offer
            .provider
            === 'beam') ? -1 : 1;
        }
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
      if (left.offer
        .provider
        !== right.offer
          .provider) {
        return (left.offer
          .provider
          === 'beam') ? -1 : 1;
      }
      return left.order - right.order;
    },)
    .map(function offerOf(entry: OrderedCloudOffer,) {
      return entry.offer;
    },);
}

/**
 Builds the ordered offers of both cloud providers and the named fallback notes
 for their price lists.

 @param args - base virtual create request

 @param beamPrices - Beam price list answer

 @param gcloudOffers - Google Cloud offers built from its price list

 @param gcloudPrices - Google Cloud price list answer

 @returns ordered offers and fallback notes

 @example
 ```ts
 const plan = planCloudOffers({ args, beamPrices, gcloudOffers, gcloudPrices });
 ```
 */
export function planCloudOffers({
  args,
  beamPrices,
  gcloudOffers,
  gcloudPrices,
}: {
  readonly args: VirtualCreateRequest;
  readonly beamPrices: BeamPriceListRead;
  readonly gcloudOffers: readonly GcloudPricedOffer[];
  readonly gcloudPrices: GcloudPriceListRead;
},): CloudOfferPlan {
  /**
   Offers collected in provider fallback order.
   */
  const offers: CloudOffer[] = [];
  /**
   Whether Beam can run this request: Beam has no named server types or locations.
   */
  const beamCanRun = (((args.serverType ?? '') === '') && ((args.location ?? '') === ''));
  if (beamCanRun) {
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
      priceStatus: offer.priceStatus,
      provider: 'gcloud',
      region: offer.region,
    },);
  }
  /**
   Fallback notes for the two provider price lists.
   */
  const notes = [
    priceListFallbackNote({
      prices: beamPrices,
      provider: 'Beam',
    },),
    priceListFallbackNote({
      prices: gcloudPrices,
      provider: 'Google Cloud',
    },),
  ].filter(function nonEmpty(note,) {
    return note !== '';
  },);
  return {
    notes,
    offers: orderCloudOffers(offers,),
  };
}

//endregion Ordering

//region Answer lines

/**
 Decimals an answer line prints an hourly price with, enough to show a
 Cloud Billing Catalog rate such as 0.02964 USD per hour without rounding it.
 */
const PRICE_LINE_DECIMALS: number = 6;

/**
 Fewest decimals an answer line keeps when trimming trailing zeros.
 */
const PRICE_LINE_MIN_DECIMALS: number = 4;

/**
 Counts the fraction digits kept after trimming trailing zeros down to four.

 @param fraction - fraction digits as printed

 @param length - digits considered at this step

 @returns kept digit count

 @example
 ```ts
 trimmedDecimals({ fraction: '029640', length: 6 }); // 5
 ```
 */
function trimmedDecimals({
  fraction,
  length,
}: {
  readonly fraction: string;
  readonly length: number;
},): number {
  if ((length <= PRICE_LINE_MIN_DECIMALS) || (fraction.charAt(length - 1,) !== '0'))
    return length;
  return trimmedDecimals({
    fraction,
    length: length - 1,
  },);
}

/**
 Formats one hourly price for an answer line, trimming trailing zeros beyond
 four decimals so 0.029640 prints as 0.02964 and 0.036000 as 0.0360.

 @param usd - hourly rate in USD

 @returns printed price text

 @example
 ```ts
 formatUsdPrice(0.02964); // '0.02964'
 ```
 */
function formatUsdPrice(usd: number,): string {
  /**
   Fixed-decimals text of the rate.
   */
  const fixed = usd.toFixed(PRICE_LINE_DECIMALS,);
  /**
   Position of the decimal point.
   */
  const dot = fixed.indexOf('.',);
  if (dot === (-1))
    return fixed;
  /**
   Fraction digits as printed.
   */
  const fraction = fixed.slice(dot + 1,);
  /**
   Length kept after trimming trailing zeros.
   */
  const end = trimmedDecimals({
    fraction,
    length: fraction.length,
  },);
  /**
   Whole part of the rate.
   */
  const whole = fixed.slice(
    0,
    dot,
  );
  /**
   Fraction part kept after trimming.
   */
  const kept = fraction.slice(
    0,
    end,
  );
  return `${whole}.${kept}`;
}

/**
 Builds the line naming one chosen offer's price, region, read date and any
 fallback.

 @param offer - chosen cloud offer

 @returns one answer line

 @example
 ```ts
 const line = offerPriceLine(offer);
 ```
 */
export function offerPriceLine(offer: CloudOffer,): string {
  /**
   Price words, or that the price is unknown under fallback.
   */
  const priceWords = (offer.priceUsdPerHour === undefined)
    ? 'price unknown'
    : `${formatUsdPrice(offer.priceUsdPerHour,)} USD per hour`;
  /**
   Read-date words, or that no date was read.
   */
  const dateWords = (offer.priceReadOn === undefined)
    ? 'no price-read date'
    : `${(offer.priceStatus === 'stale') ? 'stale ' : ''}price list read on ${offer.priceReadOn}`;
  /**
   Named fallback clause, empty when the price was current.
   */
  const fallbackWords = (offer.priceStatus === 'current')
    ? ''
    : ` (fallback: ${offer.priceReason ?? ((offer.priceStatus === 'stale') ? 'refresh failed' : 'price list unreadable')})`;
  return `mvm: chose ${offer.description} at ${priceWords} in region ${offer.region}, ${dateWords}${fallbackWords}`;
}

/**
 Builds the line naming the local workstation choice's zero hourly charge.

 @param pricedOn - calendar day as `YYYY-MM-DD` this choice was made

 @returns one answer line

 @example
 ```ts
 const line = localPriceLine('2026-12-19');
 ```
 */
export function localPriceLine(pricedOn: string,): string {
  return `mvm: chose this workstation (local, libvirt) at 0.0000 USD per hour in region this-workstation, no provider price list (priced ${pricedOn})`;
}

//endregion Answer lines

export type { VirtualCreateRequest, } from './create-attempt.ts';
