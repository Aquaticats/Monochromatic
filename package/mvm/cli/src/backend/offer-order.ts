/**
 Which machine sizes meet a request, and in what order a listing holds them:
 cheapest first by the hour, and by size where the price does not decide.

 @module
 */

import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import { NO_PRICE_RATE, } from './price-lists/price-list-types.ts';
import type { SizeRequest, } from './size-request.ts';

/**
 The two numbers every provider's machine size carries.

 @example
 ```ts
 const size: MachineSize = { memoryGiB: 8, vcpus: 4 };
 ```
 */
export type MachineSize = {
  /**
   Virtual CPUs the size has.
   */
  readonly vcpus: number;
  /**
   Memory the size has, in gibibytes.
   */
  readonly memoryGiB: number;
};

/**
 Whether a machine size meets the floors in effect.

 @param type - size to test

 @param request - floors in effect; an absent floor constrains nothing

 @returns whether both present floors are met

 @example
 ```ts
 meetsFloors({ request: { vcpus: 4 }, type: { memoryGiB: 8, vcpus: 4 } }); // true
 ```
 */
export function meetsFloors({
  request,
  type,
}: {
  readonly request: SizeRequest;
  readonly type: MachineSize;
},): boolean {
  if ((request.vcpus !== undefined) && (type.vcpus < request.vcpus))
    return false;
  if ((request.memoryGiB !== undefined) && (type.memoryGiB < request.memoryGiB))
    return false;
  return true;
}

/**
 Reads one offer's virtual CPUs.

 @param offer - offer to read

 @returns the offer's vCPUs
 */
function offerVcpus(offer: MachineSize,): number {
  return offer.vcpus;
}

/**
 Reads one offer's memory.

 @param offer - offer to read

 @returns the offer's memory in gibibytes
 */
function offerMemory(offer: MachineSize,): number {
  return offer.memoryGiB;
}

/**
 Orders two offers by size: vCPUs, then memory, then each name in turn.

 @param left - first offer

 @param namesOf - words telling equal sizes apart, most important first

 @param right - second offer

 @returns a negative value, zero or a positive value in ascending size order

 @example
 ```ts
 compareBySize({ left: bigger, namesOf: (offer) => [offer.name], right: smaller });
 ```
 */
export function compareBySize<const Offer extends MachineSize,>({
  left,
  namesOf,
  right,
}: {
  readonly left: Offer;
  readonly namesOf: (offer: Offer,) => readonly string[];
  readonly right: Offer;
},): number {
  /**
   Comparator applying the size keys in order.
   */
  const comparator = compareBy<Offer>({
    keys: [
      {
        select: offerVcpus,
      },
      {
        select: offerMemory,
      },
      ...namesOf(left,)
        .map(function nameKey(
          _word,
          index,
        ) {
          return {
            select: function nameAt(offer: Offer,): string {
              return namesOf(offer,)[index]
                ?? '';
            },
            strings: 'locale' as const,
          };
        },),
    ],
    label: compareBySize.name,
  },);
  return comparator(
    left,
    right,
  );
}

/**
 Orders offers cheapest first by the hour, with unpriced offers after every
 priced one; equal and unpriced offers go by size.

 @param namesOf - words telling equal sizes apart, most important first

 @param priceOf - hourly price of an offer, or {@link NO_PRICE_RATE} when it was not read

 @returns a comparator for `toSorted`

 @example
 ```ts
 offers.toSorted(byHourlyPrice({ namesOf: (offer) => [offer.name], priceOf: (offer) => offer.usdPerHour ?? NO_PRICE_RATE }));
 ```
 */
export function byHourlyPrice<const Offer extends MachineSize,>({
  namesOf,
  priceOf,
}: {
  readonly namesOf: (offer: Offer,) => readonly string[];
  readonly priceOf: (offer: Offer,) => number | typeof NO_PRICE_RATE;
},): (
  left: Offer,
  right: Offer,
) => number {
  return function compare(
    left,
    right,
  ) {
    /**
     Price of the first offer, when one was read.
     */
    const leftPrice = priceOf(left,);
    /**
     Price of the second offer, when one was read.
     */
    const rightPrice = priceOf(right,);
    if ((leftPrice !== NO_PRICE_RATE) && (rightPrice !== NO_PRICE_RATE)
      && (leftPrice !== rightPrice))
      return leftPrice - rightPrice;
    if ((leftPrice === NO_PRICE_RATE) && (rightPrice !== NO_PRICE_RATE))
      return 1;
    if ((leftPrice !== NO_PRICE_RATE) && (rightPrice === NO_PRICE_RATE))
      return -1;
    return compareBySize({
      left,
      namesOf,
      right,
    },);
  };
}
