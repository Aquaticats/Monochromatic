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
import { priceListClause, } from '../price-lists/price-list-clause.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  describeFloors,
  diskGiBArgument,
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
import {
  largestOffer,
  NO_OFFER,
  offerNames,
  offersWithinLimits,
  type AwsOffer,
  type AwsRegionRead,
} from './sizes-candidates.ts';
import {
  awsSizesRow,
  limitsClause,
} from './sizes-lines.ts';
import {
  readEveryRegion,
  readRequestableTypes,
  regionsToSearch,
} from './sizes-region-reads.ts';
import type { AwsLimits, } from './reads.ts';

//region Listing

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
  diskGiB,
  image,
  location,
  memoryGiB,
  overrideFlag,
  rental,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Floors this listing asks about, read as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    diskGiB: diskGiBArgument(diskGiB,),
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
   Types a request may get, read while the regions are.
   */
  const requestable = readRequestableTypes({
    architecture,
    named,
    now,
  },);
  /**
   Those types, what the regions answered, and a line for each Amazon refused.
   Awaited together, so that a failure to read the types is the one told.
   */
  const [
    types,
    {
      reads,
      leftOut,
    },
  ] = await Promise.all([
    requestable,
    readEveryRegion({
      now,
      regions,
      requestable,
    },),
  ],);
  /**
   Where the answering regions are, as messages name them.
   */
  const place = reads.map(function regionOf(read,) {
    return read.region;
  },)
    .join(', ',);
  /**
   What this listing could not show: regions Amazon refused, and regions whose
   on-demand price list, which also says what they offer on demand, was not read.
   */
  const missing = [
    ...leftOut,
    ...reads.flatMap(function unlisted({
      onDemandPrices,
      region,
    }: AwsRegionRead,) {
      return (onDemandPrices?.status === 'unavailable')
        ? [`on demand in ${region}, only types with a spot price can be listed: ${
          priceListClause({
            info: onDemandPrices,
            provider: 'AWS',
          },)
        }`,]
        : [];
    },),
  ];
  /**
   The same, after a refusal.
   */
  const missingClause = missing.map(function clause(line,) {
    return `; ${line}`;
  },)
    .join('',);
  if (reads.every(function nothingAllowed(read,) {
    return allowsNothing(read.limits,);
  },)) {
    throw new Error(
      `nothing may be rented at AWS in ${place}: ${limitsClause(reads,)}${missingClause}; ask Amazon for a larger limit for this account or ask another region with --location`,
    );
  }
  /**
   Every offer Amazon's limits allow.
   */
  const allowed: readonly AwsOffer[] = reads.flatMap(function offersOf(read,) {
    return offersWithinLimits(read,);
  },);
  /**
   Those of them that meet the floors.
   */
  const fitting = allowed.filter(function meets(offer,) {
    return meetsFloors({
      request: floors.request,
      type: offer,
    },) && ((rental === undefined) || (offer.market === rental));
  },);
  /**
   What was asked, in words.
   */
  const asked = (named === '') ? describeFloors(floors,) : `the instance type "${named}"`;
  if (fitting.length === 0) {
    // Whether some type meets the floors, whatever the limits and the regions.
    if (!types.some(function meetsAsked(type,) {
      return meetsFloors({
        request: floors.request,
        type,
      },);
    },)) {
      throw new Error(
        `nothing a request may get at AWS in ${place} meets ${asked} on ${architecture}${
          (named === '') ? `; name a type outright with ${overrideOptions}` : ''
        }${missingClause}; lower the floors or ask another region with --location`,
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
      }${missingClause}; name a smaller size with --server-type or lower the floors`,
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
            now,
            offer,
            read,
            taken: index === 0,
          },),];
      },),
      `${limitsClause(reads,)}; what already runs there is not subtracted`,
      ...missing,
    ],
  };
}

//endregion Listing
