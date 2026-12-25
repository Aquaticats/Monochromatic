/**
 Printing which machines a request may get at AWS and what each costs an hour,
 read from Amazon, without making anything.

 A request asks for floors of virtual CPUs and memory. The limits are Amazon's,
 read at this listing: mvm holds no number of its own and asks for no raise, so a
 request above them is refused with the limit and the largest size that fits.
 Offers are ordered cheapest first by the hour, spot and on-demand alike.

 @module
 */

import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  byHourlyPrice,
  meetsFloors,
} from '../offer-order.ts';
import {
  localDateString,
  NO_PRICE_RATE,
} from '../price-lists/price-list-types.ts';
import {
  describeFloors,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import { LISTED_SIZES, } from '../sizes-listing.ts';
import type {
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import { AWS_INSTANCE_TYPE_ENV, } from './config.ts';
import { AwsCallError, } from './failure.ts';
import {
  readInstanceTypes,
  readLimits,
  readOnDemandPrices,
  readRegions,
  readSpotPrices,
  type AwsLimits,
} from './reads.ts';
import {
  largestOffer,
  NO_OFFER,
  offerNames,
  offersWithinLimits,
  someTypeMeets,
  type AwsOffer,
  type AwsRegionRead,
} from './sizes-candidates.ts';
import {
  awsSizesRow,
  limitsClause,
} from './sizes-lines.ts';

//region Reading

/**
 The regions a listing searches: those the caller named, else every region
 enabled for the account.

 @param location - region names separated by commas or spaces, or omitted

 @returns the region names

 @throws Error when a named region is not enabled for the account
 */
async function regionsToSearch(location?: string,): Promise<readonly string[]> {
  /**
   Regions enabled for the account.
   */
  const enabled = await readRegions();
  /**
   Words the caller wrote.
   */
  const named = (location ?? '').replaceAll(
    ',',
    ' ',
  )
    .split(' ',)
    .filter(function notEmpty(word,) {
      return word !== '';
    },);
  if (named.length === 0)
    return enabled;
  for (const region of named) {
    if (!enabled.includes(region,)) {
      throw new Error(
        `no AWS region enabled for this account is named "${region}"; the enabled ones are ${enabled.join(', ',)}`,
      );
    }
  }
  // A region written twice is one region, listed once.
  return Array.from(new Set(named,),);
}

/**
 Whether the limits leave the account nothing to rent.

 @param spot - vCPUs that may run as spot

 @param onDemand - vCPUs that may run on demand

 @returns whether both are zero
 */
function allowsNothing({
  onDemand,
  spot,
}: AwsLimits,): boolean {
  return (spot <= 0) && (onDemand <= 0);
}

/**
 Reads one region: its limits first, so that a region where the account may use
 nothing is asked nothing more.

 @param now - moment of this listing

 @param region - region asked

 @returns what the region answered
 */
async function readRegion({
  now,
  region,
}: {
  readonly now: Date;
  readonly region: string;
},): Promise<AwsRegionRead> {
  /**
   What the account may run here.
   */
  const limits = await readLimits(region,);
  if (allowsNothing(limits,)) {
    return {
      limits,
      region,
      spotPrices: new Map(),
      types: [],
    };
  }
  /**
   What the region offers and what it costs.
   */
  const [
    types,
    spotPrices,
    onDemandPrices,
  ] = await Promise.all([
    readInstanceTypes(region,),
    (limits.spot > 0)
      ? readSpotPrices({
        now,
        region,
      },)
      : new Map<string, never>(),
    (limits.onDemand > 0)
      ? readOnDemandPrices({
        now,
        region,
      },)
      : undefined,
  ],);
  return {
    limits,
    ...((onDemandPrices === undefined) ? {} : { onDemandPrices, }),
    region,
    spotPrices,
    types,
  };
}

/**
 Reads every region at once. A region Amazon refuses is named and left out; a
 sign-in that is missing or ended stops the listing.

 @param now - moment of this listing

 @param regions - regions asked

 @returns what answered, and a line for each region left out

 @throws the first refusal when no region answered, and any failure that is not
 one call's
 */
async function readEveryRegion({
  now,
  regions,
}: {
  readonly now: Date;
  readonly regions: readonly string[];
},): Promise<{
  readonly reads: readonly AwsRegionRead[];
  readonly leftOut: readonly string[];
}> {
  /**
   How each region's reading ended.
   */
  const settled = await Promise.allSettled(regions.map(function oneRegion(region,) {
    return readRegion({
      now,
      region,
    },);
  },),);
  /**
   Regions that answered.
   */
  const reads: AwsRegionRead[] = [];
  /**
   One line for each region Amazon refused.
   */
  const leftOut: string[] = [];
  /**
   The first refusal, thrown when nothing answered.
   */
  const refusals: AwsCallError[] = [];
  for (const [
    index,
    outcome,
  ] of settled.entries()) {
    if (outcome.status === 'fulfilled') {
      reads.push(outcome.value,);
      continue;
    }
    /**
     Why this region's reading failed.
     */
    const reason: unknown = outcome.reason;
    if (!(reason instanceof AwsCallError))
      throw reason;
    refusals.push(reason,);
    leftOut.push(`left out ${regions[index] ?? 'a region'}: ${reason.message}`,);
  }
  /**
   The first refusal, when there was one.
   */
  const [first,] = refusals;
  if ((reads.length === 0) && (first !== undefined))
    throw first;
  return {
    leftOut,
    reads,
  };
}

//endregion Reading

//region Listing

/**
 An offer's hourly price.

 @param offer - offer

 @returns USD per hour, or {@link NO_PRICE_RATE}
 */
function hourlyPrice(offer: AwsOffer,): number | typeof NO_PRICE_RATE {
  return offer.usdPerHour ?? NO_PRICE_RATE;
}

/**
 Prints which machines a request may get at AWS and what each costs an hour.

 @param image - image a create would boot, which decides the processor

 @param location - regions to search, or omitted for every enabled one

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param overrideFlag - option the calling command parses to name a type, or omitted

 @param serverType - instance type named outright, or omitted

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the listing's lines

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws Error when Amazon's limits allow nothing that was asked, or no type
 meets it

 @example
 ```ts
 const answer = await awsSizes({ memoryGiB: 8, vcpus: 4 });
 ```
 */
export async function awsSizes({
  image,
  location,
  memoryGiB,
  overrideFlag,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Floors this listing asks about, read as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Instance type a person named, or empty text.
   */
  const named = (serverType ?? process.env[AWS_INSTANCE_TYPE_ENV]
    ?? '')
    .trim();
  /**
   How the calling command can name a type outright.
   */
  const overrideOptions = overrideWords({
    environmentVariable: AWS_INSTANCE_TYPE_ENV,
    ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
  },);
  refuseSizeAndOverride({
    override: named,
    overrideOptions,
    request,
  },);
  /**
   Floors in effect; a named type has none.
   */
  const floors = floorsInEffect({
    named: named !== '',
    request,
  },);
  /**
   Processor the image needs.
   */
  const architecture = imageArchitectureOf(image,);
  /**
   Moment of this listing.
   */
  const now = new Date();
  /**
   Regions the listing searches.
   */
  const regions = await regionsToSearch(location,);
  /**
   What the regions answered, and a line for each Amazon refused.
   */
  const {
    reads,
    leftOut,
  } = await readEveryRegion({
    now,
    regions,
  },);
  /**
   Where the answering regions are, as messages name them.
   */
  const place = reads.map(function regionOf(read,) {
    return read.region;
  },)
    .join(', ',);
  /**
   Lines after the rows or the refusal: the regions left out.
   */
  const leftOutClause = leftOut.map(function clause(line,) {
    return `; ${line}`;
  },)
    .join('',);
  if (reads.every(function nothingAllowed(read,) {
    return allowsNothing(read.limits,);
  },)) {
    throw new Error(
      `nothing may be rented at AWS in ${place}: ${limitsClause(reads,)}${leftOutClause}`,
    );
  }
  /**
   Every offer Amazon's limits allow.
   */
  const allowed: readonly AwsOffer[] = reads.flatMap(function offersOf(read,) {
    return offersWithinLimits({
      architecture,
      named,
      read,
    },);
  },);
  /**
   Those of them that meet the floors.
   */
  const fitting = allowed.filter(function meets(offer,) {
    return meetsFloors({
      request: floors.request,
      type: offer,
    },);
  },);
  /**
   What was asked, in words.
   */
  const asked = (named === '') ? describeFloors(floors,) : `the instance type "${named}"`;
  if (fitting.length === 0) {
    if (!someTypeMeets({
      architecture,
      named,
      reads,
      request: floors.request,
    },)) {
      throw new Error(
        `nothing a request may get at AWS in ${place} meets ${asked} on ${architecture}${
          (named === '') ? `; name a type outright with ${overrideOptions}` : ''
        }${leftOutClause}`,
      );
    }
    /**
     The largest size the limits allow.
     */
    const largest = largestOffer(allowed,);
    throw new Error(
      `nothing at AWS can be made with ${asked}: ${limitsClause(reads,)}; ${
        (largest === NO_OFFER)
          ? 'no size fits within those limits'
          : `the largest size that fits is ${largest.name} ${largest.market} in ${largest.region} (${String(largest.vcpus,)} vCPUs, ${String(largest.memoryGiB,)} GiB)`
      }${leftOutClause}`,
    );
  }
  /**
   Offers cheapest first.
   */
  const ordered = fitting.toSorted(byHourlyPrice<AwsOffer>({
    namesOf: offerNames,
    priceOf: hourlyPrice,
  },),);
  /**
   The rows this listing prints.
   */
  const rows = ordered.slice(
    0,
    LISTED_SIZES,
  );
  /**
   What each region answered, by its name.
   */
  const byRegion = new Map(reads.map(function entry(read,) {
    return [
      read.region,
      read,
    ] as const;
  },),);
  return {
    lines: [
      `on AWS in ${place}, ${String(ordered.length,)} offer${(ordered.length === 1) ? ' fits' : 's fit'} ${asked} on ${architecture}, ordered cheapest first by the hourly price; the first ${String(rows.length,)}:`,
      ...rows.flatMap(function oneRow(
        offer,
        index,
      ) {
        /**
         The region that answered this offer.
         */
        const read = byRegion.get(offer.region,);
        return (read === undefined)
          ? []
          : [awsSizesRow({
            offer,
            read,
            readDay: localDateString(now,),
            taken: index === 0,
          },),];
      },),
      `${limitsClause(reads,)}; what already runs there is not subtracted`,
      ...leftOut,
    ],
  };
}

//endregion Listing
