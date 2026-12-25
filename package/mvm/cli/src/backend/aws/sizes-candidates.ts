/**
 From what each region answered to the offers a listing orders: one instance
 type in one region, rented one way, within the limit Amazon reported there.

 @module
 */

import {
  compareBySize,
  meetsFloors,
} from '../offer-order.ts';
import type { PriceListRead, } from '../price-lists/price-list-types.ts';
import type { SizeRequest, } from '../size-request.ts';
import {
  bootsImage,
  countsAgainstStandardQuota,
  slowsUnderSteadyWork,
} from './instance-type-kinds.ts';
import type { AwsLimits, } from './reads.ts';
import type {
  AwsInstanceType,
  AwsSpotPrice,
} from './records.ts';
import type { AwsOnDemandPrice, } from './records-on-demand.ts';

/**
 Sentinel returned where there is no offer to name.
 */
export const NO_OFFER: unique symbol = Symbol('returned when the limits allow no offer at all');

/**
 What one region answered.
 */
export type AwsRegionRead = {
  readonly region: string;
  readonly limits: AwsLimits;
  /**
   Instance types the region offers, none where the account may use nothing.
   */
  readonly types: readonly AwsInstanceType[];
  readonly spotPrices: ReadonlyMap<string, AwsSpotPrice>;
  /**
   The region's on-demand price list, absent where on-demand may not be used.
   */
  readonly onDemandPrices?: PriceListRead<readonly AwsOnDemandPrice[]>;
};

/**
 How a machine is rented, in the words of `SupportedUsageClasses`.
 */
export type AwsMarket = 'spot' | 'on-demand';

/**
 One instance type in one region, rented one way.

 @example
 ```ts
 const offer: AwsOffer = { market: 'spot', memoryGiB: 16, name: 'm7i.xlarge', region: 'us-east-1', usdPerHour: 0.08, vcpus: 4, zone: 'us-east-1a' };
 ```
 */
export type AwsOffer = {
  readonly name: string;
  readonly vcpus: number;
  readonly memoryGiB: number;
  readonly region: string;
  readonly market: AwsMarket;
  /**
   Price of an hour, absent when none was read.
   */
  readonly usdPerHour?: number;
  /**
   Cheapest zone of a priced spot offer.
   */
  readonly zone?: string;
};

/**
 Words telling offers of equal size apart, in the order a listing sorts them.

 @param offer - offer

 @returns type name, region and market

 @example
 ```ts
 offerNames(offer); // ['m7i.xlarge', 'us-east-1', 'spot']
 ```
 */
export function offerNames(offer: AwsOffer,): readonly string[] {
  return [
    offer.name,
    offer.region,
    offer.market,
  ];
}

/**
 The price of one type in one region and market, when one was read.

 @param market - how it is rented

 @param name - instance type

 @param read - what the region answered

 @returns the offer's price fields
 */
function priceOf({
  market,
  name,
  read,
}: {
  readonly market: AwsMarket;
  readonly name: string;
  readonly read: AwsRegionRead;
},): Pick<AwsOffer, 'usdPerHour' | 'zone'> {
  if (market === 'spot') {
    /**
     The spot price history's answer for this type.
     */
    const spot = read.spotPrices
      .get(name,);
    return (spot === undefined)
      ? {}
      : {
        usdPerHour: spot.usdPerHour,
        zone: spot.zone,
      };
  }
  /**
   The price list's row for this type.
   */
  const listed = read.onDemandPrices
    ?.entries
    ?.find(function sameType(price,) {
      return price.instanceType === name;
    },);
  return (listed === undefined) ? {} : { usdPerHour: listed.usdPerHour, };
}

/**
 Every offer one region has for the image, within its limits, before the floors
 are applied: what a refusal names the largest of.

 @param architecture - the image's processor

 @param named - instance type named outright, or empty text; a named type is
 taken whether or not its speed falls under steady work

 @param read - what the region answered

 @returns the offers Amazon's limits allow

 @example
 ```ts
 const offers = offersWithinLimits({ architecture: 'X86_64', named: '', read });
 ```
 */
export function offersWithinLimits({
  architecture,
  named,
  read,
}: {
  readonly architecture: 'ARM64' | 'X86_64';
  readonly named: string;
  readonly read: AwsRegionRead;
},): readonly AwsOffer[] {
  /**
   How much each market may run here.
   */
  const markets: readonly (readonly [
    AwsMarket,
    number,
  ])[] = [
    [
      'spot',
      read.limits
        .spot,
    ],
    [
      'on-demand',
      read.limits
        .onDemand,
    ],
  ];
  return read.types
    .filter(function mayBeAsked(type,) {
      return bootsImage({
        architecture,
        type,
      },)
        && countsAgainstStandardQuota(type.name,)
        && ((named === '') ? (!slowsUnderSteadyWork(type,)) : (type.name === named));
    },)
    .flatMap(function offersOfType(type,) {
      return markets
        .filter(function allowed([
          market,
          limit,
        ],) {
          return type.usageClasses
            .includes(market,)
            && (type.vcpus <= limit);
        },)
        .map(function offer([market,],): AwsOffer {
          return {
            market,
            memoryGiB: type.memoryGiB,
            name: type.name,
            region: read.region,
            vcpus: type.vcpus,
            ...priceOf({
              market,
              name: type.name,
              read,
            },),
          };
        },);
    },);
}

/**
 Whether any type a request may get meets the floors, whatever the limits say,
 which tells a request above a limit from one no type meets.

 @param architecture - the image's processor

 @param named - instance type named outright, or empty text

 @param reads - what the regions answered

 @param request - floors in effect

 @returns whether some type meets them

 @example
 ```ts
 someTypeMeets({ architecture: 'X86_64', named: '', reads, request: { vcpus: 8 } });
 ```
 */
export function someTypeMeets({
  architecture,
  named,
  reads,
  request,
}: {
  readonly architecture: 'ARM64' | 'X86_64';
  readonly named: string;
  readonly reads: readonly AwsRegionRead[];
  readonly request: SizeRequest;
},): boolean {
  return reads.some(function anyType(read,) {
    return offersWithinLimits({
      architecture,
      named,
      read: {
        ...read,
        limits: {
          onDemand: Number.POSITIVE_INFINITY,
          spot: Number.POSITIVE_INFINITY,
        },
      },
    },)
      .some(function meets(offer,) {
        return meetsFloors({
          request,
          type: offer,
        },);
      },);
  },);
}

/**
 The largest offer of those Amazon's limits allow.

 @param offers - offers within the limits

 @returns the largest by vCPUs and then memory, or {@link NO_OFFER}

 @example
 ```ts
 largestOffer(offers);
 ```
 */
export function largestOffer(offers: readonly AwsOffer[],): AwsOffer | typeof NO_OFFER {
  return offers.toSorted(function bySize(
    left,
    right,
  ) {
    return compareBySize({
      left,
      namesOf: offerNames,
      right,
    },);
  },)
    .at(-1,)
    ?? NO_OFFER;
}
