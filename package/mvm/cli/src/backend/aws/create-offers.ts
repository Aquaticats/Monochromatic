/**
 The offers one create may take, read from Amazon as `sizes` reads them and
 ordered as it lists them, and the fleet requests they are asked for in.

 @module
 */

import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  byHourlyPrice,
  meetsFloors,
} from '../offer-order.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  describeFloors,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
} from '../size-request.ts';
import { AWS_INSTANCE_TYPE_ENV, } from './config.ts';
import { AwsCallError, } from './failure.ts';
import {
  readInstanceTypes,
  readLimits,
  readOnDemandPrices,
  readRegions,
  readSpotPrices,
} from './reads.ts';
import {
  AwsCreateFailureError,
} from './refusal-kinds.ts';
import {
  offerNames,
  offersWithinLimits,
  type AwsMarket,
  type AwsOffer,
  type AwsRegionRead,
} from './sizes-candidates.ts';
import { limitsClause, } from './sizes-lines.ts';

/**
 Most instance types one fleet request names, the cheapest of its turn. Amazon
 picks among them by what it has, so a few suffice, and a short request keeps
 each refusal readable.
 */
export const TYPES_PER_REQUEST = 10;

//region Reading

/**
 What a create's offers were read from and what came of it.
 */
export type AwsCreateOffers = {
  /**
   Offers that meet the floors and the limits, cheapest first.
   */
  readonly offers: readonly AwsOffer[];
  readonly reads: readonly AwsRegionRead[];
};

/**
 Reads one region: its limits first, so that a region where the account may use
 nothing is asked nothing more.

 @param now - moment of the read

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
  if ((limits.spot <= 0) && (limits.onDemand <= 0)) {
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
 The regions a create searches: those the caller named, else every region
 enabled for the account.

 @param location - region names separated by commas or spaces, or omitted

 @returns their names

 @throws Error when a named region is not enabled for the account
 */
async function regionsFor(location?: string,): Promise<readonly string[]> {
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
  /**
   Regions enabled for the account.
   */
  const enabled = await readRegions();
  for (const region of named) {
    if (!enabled.includes(region,)) {
      throw new Error(
        `no AWS region enabled for this account is named "${region}"; the enabled ones are ${enabled.join(', ',)}`,
      );
    }
  }
  return (named.length === 0) ? enabled : Array.from(new Set(named,),);
}

/**
 Reads every offer a create may take.

 @param image - image the machine boots, which decides the processor

 @param location - regions to search, or omitted for every enabled one

 @param memoryGiB - least memory, or omitted

 @param overrideFlag - option the calling command parses to name a type, or omitted

 @param serverType - instance type named outright, or omitted

 @param vcpus - fewest virtual CPUs, or omitted

 @returns the offers, cheapest first, and what the regions answered

 @throws {@link AwsCreateFailureError} when no offer meets the floors within the
 account's limits, or no region answered

 @example
 ```ts
 const { offers } = await readAwsCreateOffers({ location: 'us-east-1', vcpus: 4 });
 ```
 */
export async function readAwsCreateOffers({
  image,
  location,
  memoryGiB,
  overrideFlag,
  serverType,
  vcpus,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly vcpus?: number;
},): Promise<AwsCreateOffers> {
  /**
   Floors the caller wrote.
   */
  const request = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Instance type a person named, or empty text.
   */
  const named = (serverType ?? process.env[AWS_INSTANCE_TYPE_ENV]
    ?? '')
    .trim();
  refuseSizeAndOverride({
    override: named,
    overrideOptions: overrideWords({
      environmentVariable: AWS_INSTANCE_TYPE_ENV,
      ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
    },),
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
   Moment of this read.
   */
  const now = new Date();
  /**
   Regions searched.
   */
  const regions = await regionsFor(location,);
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
   Words of the regions Amazon refused.
   */
  const leftOut: string[] = [];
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
    leftOut.push(`left out ${regions[index] ?? 'a region'}: ${reason.message}`,);
  }
  if (reads.length === 0) {
    throw new AwsCreateFailureError({
      kind: 'outage',
      message: `Amazon answered for no region: ${leftOut.join('; ',)}`,
    },);
  }
  /**
   Offers that meet the floors, cheapest first.
   */
  const offers = reads.flatMap(function offersOf(read,) {
    return offersWithinLimits({
      architecture: imageArchitectureOf(image,),
      named,
      read,
    },);
  },)
    .filter(function meets(offer,) {
      return meetsFloors({
        request: floors.request,
        type: offer,
      },);
    },)
    .toSorted(byHourlyPrice<AwsOffer>({
      namesOf: offerNames,
      priceOf: function hourlyPrice(offer,) {
        return offer.usdPerHour ?? NO_PRICE_RATE;
      },
    },),);
  if (offers.length === 0) {
    throw new AwsCreateFailureError({
      kind: 'quota',
      message: `nothing at AWS can be made with ${
        (named === '') ? describeFloors(floors,) : `the instance type "${named}"`
      }: ${limitsClause(reads,)}; \`mvm --backend aws sizes\` lists what fits${
        leftOut.map(function clause(line,) {
          return `; ${line}`;
        },)
          .join('',)
      }`,
    },);
  }
  return {
    offers,
    reads,
  };
}

//endregion Reading

//region Turns

/**
 One fleet request: instance types of one region rented one way.
 */
export type FleetTurn = {
  readonly region: string;
  readonly market: AwsMarket;
  /**
   The offers asked for, cheapest first.
   */
  readonly offers: readonly AwsOffer[];
};

/**
 Words naming the region and market of an offer.

 @param offer - offer

 @returns the words
 */
function placeOf(offer: AwsOffer,): string {
  return `${offer.region} ${offer.market}`;
}

/**
 The next fleet request over the offers still open: the cheapest offer's region
 and market, with its other types that cost no more than the cheapest offer of
 any other region or market. So the requests go up in price as the listing does,
 and Amazon still chooses among several types at once.

 @param offers - offers not yet asked for, cheapest first

 @returns the request

 @throws Error when no offer is left

 @example
 ```ts
 const turn = nextFleetTurn(offers);
 ```
 */
export function nextFleetTurn(offers: readonly AwsOffer[],): FleetTurn {
  /**
   The cheapest offer left.
   */
  const [head,] = offers;
  if (head === undefined)
    throw new Error('no offer is left to ask a fleet for',);
  /**
   Where the request goes.
   */
  const place = placeOf(head,);
  /**
   The cheapest offer of any other region or market.
   */
  const other = offers.find(function elsewhere(offer,) {
    return placeOf(offer,) !== place;
  },);
  /**
   Price no type of this request is above.
   */
  const ceiling = other?.usdPerHour ?? Number.POSITIVE_INFINITY;
  return {
    market: head.market,
    offers: offers.filter(function ofThisTurn(offer,) {
      return (placeOf(offer,) === place)
        && ((offer === head) || ((offer.usdPerHour ?? Number.POSITIVE_INFINITY) <= ceiling));
    },)
      .slice(
        0,
        TYPES_PER_REQUEST,
      ),
    region: head.region,
  };
}

//endregion Turns
