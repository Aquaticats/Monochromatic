/**
 The words of the AWS size listing: a row for each offer, and the sentence naming
 the limits Amazon reported.

 @module
 */

import { localDateString, } from '../price-lists/price-list-types.ts';
import {
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from '../sizes-listing.ts';
import {
  priceListClause,
  type PriceListFacts,
} from '../price-lists/price-list-clause.ts';
import type {
  AwsOffer,
  AwsRegionRead,
} from './sizes-candidates.ts';

/**
 What an hourly price does not hold.
 */
const PRICE_LEAVES_OUT = 'excluding tax, disk and public address';

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in one day.
 */
const HOURS_PER_DAY = 24;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How old an answer read at one time is, in words a person reads beside its
 price.

 @param readAt - ISO time the answer was read

 @param now - moment of this listing

 @returns how long ago it was read, such as `3 minutes old`
 */
function ageWords({
  readAt,
  now,
}: {
  readonly readAt: string;
  readonly now: Date;
},): string {
  /**
   Milliseconds since the answer was read, never below zero.
   */
  const milliseconds = Math.max(
    0,
    now.getTime() - Date.parse(readAt,),
  );
  /**
   Whole seconds since the answer was read.
   */
  const seconds = Math.floor(milliseconds / MILLISECONDS_PER_SECOND,);
  if (seconds < SECONDS_PER_MINUTE)
    return `${String(seconds,)} seconds old`;
  /**
   Whole minutes since the answer was read.
   */
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE,);
  if (minutes < MINUTES_PER_HOUR)
    return `${String(minutes,)} minutes old`;
  /**
   Whole hours since the answer was read.
   */
  const hours = Math.floor(minutes / MINUTES_PER_HOUR,);
  if (hours < HOURS_PER_DAY)
    return `${String(hours,)} hours old`;
  return `${String(Math.floor(hours / HOURS_PER_DAY,),)} days old`;
}

/**
 What a row says about its price.

 @param offer - offer

 @param read - what its region answered

 @param now - moment of this listing

 @returns the clause
 */
function priceWords({
  offer,
  read,
  now,
}: {
  readonly offer: AwsOffer;
  readonly read: AwsRegionRead;
  readonly now: Date;
},): string {
  // A spot offer exists only where the history named its price and zone.
  if (offer.market === 'spot') {
    /**
     Time the spot prices were read.
     */
    const readAt = read.spotPricesReadAt ?? now.toISOString();
    /**
     How old the spot prices are, in words.
     */
    const age = ageWords({
      now,
      readAt,
    },);
    /**
     Why the spot prices are stale, or empty text when they are current.
     */
    const stale = (read.spotPricesReason === undefined)
      ? ''
      : `, stale: ${read.spotPricesReason}`;
    return `${String(offer.usdPerHour,)} USD per hour in zone ${offer.zone ?? 'unnamed'}, from Amazon's spot price history read on ${
      localDateString(new Date(readAt,),)
    } (${age})${stale}, ${PRICE_LEAVES_OUT}`;
  }
  /**
   Where the on-demand prices came from and how old they are.
   */
  const info: PriceListFacts = read.onDemandPrices ?? { status: 'unavailable', };
  /**
   The clause naming the list's source and read day.
   */
  const clause = priceListClause({
    info,
    provider: 'AWS',
  },);
  /**
   The clause with how old the list is, when its read time is kept.
   */
  const aged = (info.readAt === undefined)
    ? clause
    : `${clause}, ${
      ageWords({
        now,
        readAt: info.readAt,
      },)
    }`;
  return (offer.usdPerHour === undefined)
    ? `no on-demand price was read for it in the ${aged}`
    : `${String(offer.usdPerHour,)} USD per hour, from the ${aged}, ${PRICE_LEAVES_OUT}`;
}

/**
 One row of the listing.

 @param offer - offer the row describes

 @param read - what its region answered

 @param now - moment of this listing

 @param taken - whether a create would take this offer

 @returns the row as one printed line

 @example
 ```ts
 const row = awsSizesRow({ offer, read, now: new Date('2026-12-25T12:00:00Z'), taken: true });
 ```
 */
export function awsSizesRow({
  offer,
  read,
  now,
  taken,
}: {
  readonly offer: AwsOffer;
  readonly read: AwsRegionRead;
  readonly now: Date;
  readonly taken: boolean;
},): string {
  return `${taken ? '* ' : NOT_TAKEN_MARK}${offer.name} ${offer.market} in ${offer.region} (${String(offer.vcpus,)} vCPUs, ${String(offer.memoryGiB,)} GiB): ${
    priceWords({
      now,
      offer,
      read,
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
