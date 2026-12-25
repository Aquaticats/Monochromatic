/**
 The words of the AWS size listing: a row for each offer, and the sentence naming
 the limits Amazon reported.

 @module
 */

import {
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from '../sizes-listing.ts';
import { priceListClause, } from '../price-lists/price-list-clause.ts';
import type {
  AwsOffer,
  AwsRegionRead,
} from './sizes-candidates.ts';

/**
 What an hourly price does not hold.
 */
const PRICE_LEAVES_OUT = 'excluding tax, disk and public address';

/**
 What a row says about its price.

 @param offer - offer

 @param read - what its region answered

 @param readDay - day this listing asked the spot price history

 @returns the clause
 */
function priceWords({
  offer,
  read,
  readDay,
}: {
  readonly offer: AwsOffer;
  readonly read: AwsRegionRead;
  readonly readDay: string;
},): string {
  if (offer.market === 'spot') {
    return (offer.usdPerHour === undefined)
      ? `the spot price history read on ${readDay} holds no price for it here`
      : `${String(offer.usdPerHour,)} USD per hour in zone ${offer.zone ?? 'unnamed'}, from Amazon's spot price history read on ${readDay}, ${PRICE_LEAVES_OUT}`;
  }
  /**
   Where the on-demand prices came from and how old they are.
   */
  const clause = priceListClause({
    info: read.onDemandPrices ?? { status: 'unavailable', },
    provider: 'AWS',
  },);
  return (offer.usdPerHour === undefined)
    ? `no on-demand price was read for it in the ${clause}`
    : `${String(offer.usdPerHour,)} USD per hour, from the ${clause}, ${PRICE_LEAVES_OUT}`;
}

/**
 One row of the listing.

 @param offer - offer the row describes

 @param read - what its region answered

 @param readDay - day this listing asked the spot price history

 @param taken - whether a create would take this offer

 @returns the row as one printed line

 @example
 ```ts
 const row = awsSizesRow({ offer, read, readDay: '2026-12-25', taken: true });
 ```
 */
export function awsSizesRow({
  offer,
  read,
  readDay,
  taken,
}: {
  readonly offer: AwsOffer;
  readonly read: AwsRegionRead;
  readonly readDay: string;
  readonly taken: boolean;
},): string {
  return `${taken ? '* ' : NOT_TAKEN_MARK}${offer.name} ${offer.market} in ${offer.region} (${String(offer.vcpus,)} vCPUs, ${String(offer.memoryGiB,)} GiB): ${
    priceWords({
      offer,
      read,
      readDay,
    },)
  }${taken ? TAKEN_MARK : ''}`;
}

/**
 The limits Amazon reported, regions with the same two limits named together.

 @param reads - what the regions answered

 @returns the clause

 @example
 ```ts
 limitsClause(reads); // 'Amazon's limit for Standard instance types is 5 vCPUs for spot and 5 for on-demand in us-east-1'
 ```
 */
export function limitsClause(reads: readonly AwsRegionRead[],): string {
  /**
   Regions sharing each pair of limits, in the order first met.
   */
  const groups = new Map<string, string[]>();
  for (const read of reads) {
    /**
     The words of this region's pair.
     */
    const words = `${String(read.limits
      .spot,)} vCPUs for spot and ${String(read.limits
        .onDemand,)} for on-demand`;
    /**
     Regions already holding this pair.
     */
    const held = groups.get(words,);
    if (held === undefined) {
      groups.set(
        words,
        [read.region,],
      );
    }
    else
      held.push(read.region,);
  }
  return `Amazon's limit for Standard instance types is ${
    Array.from(
      groups,
      function group([
        words,
        regions,
      ]: readonly [
        string,
        readonly string[],
      ],) {
        return `${words} in ${regions.join(', ',)}`;
      },
    )
      .join('; ',)
  }`;
}
