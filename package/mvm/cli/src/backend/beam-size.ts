/**
 A Beam machine's size, the tiers it may be made on, and the words that say what
 it cost.

 Beam has no catalogue of fixed sizes: a machine is made at the virtual CPUs and
 memory asked for, and each CPU tier is billed from the same published per-vCPU
 and per-GiB rates read from Beam's own price list. Beam places every machine in
 its global region. A create asks for spot first, then shared, then performance;
 Beam's refusal of the machine's size on shared is what moves it to performance,
 and no ceiling for a tier is written here.

 @module
 */

import {
  beamPriceUsd,
  type BeamPriceListRead,
} from './price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from './price-lists/price-list-types.ts';
import {
  memoryGiBForProcessors,
} from './memory-for-a-rented-machine.ts';
import {
  DEFAULT_FLOOR_VCPUS,
  describeFloors,
  type SizeFloors,
} from './size-request.ts';
import {
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from './sizes-listing.ts';
import {
  formatBeamHour,
  PREFERRED_TIER,
  type BeamTier,
} from './beam-configuration.ts';
import {
  rentalOfBeamTier,
  type RentalKind,
} from './rental-kind.ts';

//region Constants

/**
 Mebibytes in one gibibyte, the factor between a machine's GiB and Beam's MiB.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Region word Beam's published prices cover: Beam places every machine in its
 own global pool rather than in a caller-chosen region.
 */
export const BEAM_PRICE_REGION: string = 'global';

//endregion Constants

//region Allocation

/**
 The numbers one Beam machine is made at.

 @example
 ```ts
 const allocation: BeamAllocation = { memoryGiB: 8, vcpus: 4 };
 ```
 */
export type BeamAllocation = {
  /**
   Virtual CPUs the machine is asked for.
   */
  readonly vcpus: number;
  /**
   Memory the machine is asked for, in gibibytes.
   */
  readonly memoryGiB: number;
};

/**
 Reads the numbers one Beam machine is made at: the floors in effect, with either
 number the caller left out filled from the default floor, as the local backend
 fills the number its domain still needs.

 @param request - the floors the caller set, possibly neither or one

 @returns the virtual CPUs and memory the machine is made at

 @example
 ```ts
 beamAllocation({ request: {} }); // { memoryGiB: 8, vcpus: 4 }
 beamAllocation({ request: { vcpus: 2 } }); // { memoryGiB: 4, vcpus: 2 }
 ```
 */
export function beamAllocation({
  request,
}: {
  readonly request: {
    readonly vcpus?: number;
    readonly memoryGiB?: number;
  };
},): BeamAllocation {
  /**
   Processors the machine is made with.
   */
  const vcpus = request.vcpus ?? DEFAULT_FLOOR_VCPUS;
  return {
    memoryGiB: memoryGiBForProcessors({
      ...((request.memoryGiB === undefined) ? {} : { memoryGiB: request.memoryGiB, }),
      vcpus,
    },),
    vcpus,
  };
}

/**
 Every tier a create tries, in order: spot first, then shared, then performance.

 Beam's refusal of the machine's size on shared is what moves a create on to
 performance; no size skips a tier before Beam is asked.

 @returns the tiers to try, in order

 @example
 ```ts
 beamTiersToTry(); // ['spot', 'shared', 'performance']
 ```
 */
export function beamTiersToTry(): readonly BeamTier[] {
  return [
    PREFERRED_TIER,
    'shared',
    'performance',
  ];
}

/**
 The tiers a create with one rental kind may ask for: spot asks for the spot tier
 alone, on-demand for the tiers Beam keeps (shared then performance).

 @param rental - rental kind asked for, or absent for every tier in Beam's order

 @returns the tiers to try, in order

 @example
 ```ts
 beamTiersForRental({ rental: 'on-demand' }); // ['shared', 'performance']
 ```
 */
export function beamTiersForRental({ rental, }: { readonly rental?: RentalKind; },): readonly BeamTier[] {
  if (rental === undefined)
    return beamTiersToTry();
  return beamTiersToTry()
    .filter(function ofKind(tier,) {
      return rentalOfBeamTier(tier,) === rental;
    },);
}

//endregion Allocation

//region Words

/**
 Describes the memory of a Beam machine in the two units the other cloud backend
 prints: the MiB Beam was asked for and the gibibytes that come to.

 @param memoryGiB - memory in gibibytes

 @returns the MiB and GiB clause

 @example
 ```ts
 describeBeamMemory(8); // '8192 MiB (8.00 GiB)'
 ```
 */
function describeBeamMemory(memoryGiB: number,): string {
  /**
   Memory in mebibytes, which is the unit Beam's `--memory` takes.
   */
  const memoryMiB = memoryGiB * MEBIBYTES_PER_GIBIBYTE;
  return `${String(memoryMiB,)} MiB (${memoryGiB.toFixed(2,)} GiB)`;
}

/**
 Builds the clause naming Beam's price-list read date or its named fallback.

 @param prices - Beam price list answer

 @returns one clause a line carries

 @example
 ```ts
 beamPriceListClause(prices);
 ```
 */
function beamPriceListClause(prices: BeamPriceListRead,): string {
  if (prices.status === 'unavailable') {
    return `Beam price list could not be read${
      (prices.reason === undefined) ? '' : ` (${prices.reason})`
    }`;
  }
  /**
   Read date, or a phrase saying none was recorded.
   */
  const readOn = prices.readOn ?? 'an unrecorded date';
  if (prices.status === 'stale') {
    return `stale Beam price list dated ${readOn}${
      (prices.reason === undefined) ? ' (refresh failed)' : ` (${prices.reason})`
    }`;
  }
  return `Beam price list read on ${readOn}`;
}

/**
 Builds the price clause of one tier at one allocation.

 @param allocation - machine size

 @param prices - Beam price list answer

 @param tier - tier being described

 @returns price, region and read-date clause

 @example
 ```ts
 beamPriceClause({ allocation, prices, tier: 'spot' });
 ```
 */
function beamPriceClause({
  allocation,
  prices,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly prices: BeamPriceListRead;
  readonly tier: BeamTier;
},): string {
  /**
   Hourly price at the published rates, or undefined when the list was unavailable.
   */
  const hour = beamPriceUsd({
    memoryGiB: allocation.memoryGiB,
    prices,
    tier,
    vcpus: allocation.vcpus,
  },);
  if ((hour === NO_PRICE_RATE) || (prices.entries === undefined)) {
    return `${beamPriceListClause(prices)} has no price: price unknown in region ${BEAM_PRICE_REGION}, no price-read date (fallback: unnamed provider price)`;
  }
  /**
   Published rates of this tier.
   */
  const rates = prices.entries[tier];
  return `${formatBeamHour(hour,)} USD per hour in region ${BEAM_PRICE_REGION} at the published ${tier} rates of ${beamPriceListClause(prices)} (${
    String(rates.cpuPerHour,)
  } USD per vCPU-hour and ${
    String(rates.memoryGiBHour,)
  } USD per GiB-hour), excluding tax`;
}

/**
 The line a create prints about the size and tier it made, and what an hour of
 that machine costs at Beam's published rates.

 @param allocation - the machine's virtual CPUs and memory

 @param floors - the floors in effect, saying whether the default set them

 @param prices - Beam price list answer read at the choice

 @param tier - the tier the machine was made on

 @param requestedTier - the tier the create asked for first, which is spot

 @returns the one-line description

 @example
 ```ts
 describeBeamMachine({ allocation: { memoryGiB: 8, vcpus: 4 }, floors, prices, tier: 'spot' });
 ```
 */
export function describeBeamMachine({
  allocation,
  floors,
  prices,
  requestedTier,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly floors: SizeFloors;
  readonly prices: BeamPriceListRead;
  readonly requestedTier: BeamTier;
  readonly tier: BeamTier;
},): string {
  /**
   Why a tier other than the one asked for was taken, in words.
   */
  const fallback = (tier === requestedTier)
    ? ''
    : (tier === 'shared')
      ? ` (${requestedTier} was unavailable, so shared, which cannot be interrupted, was taken)`
      : ` (${requestedTier} was unavailable, so performance, which cannot be interrupted, was taken)`;
  return `size ${describeFloors(floors,)} fits ${String(allocation.vcpus,)} vCPUs and ${
    describeBeamMemory(allocation.memoryGiB,)
  } of memory on Beam's ${tier} tier: ${
    beamPriceClause({
      allocation,
      prices,
      tier,
    },)
  }${fallback}`;
}

/**
 One tier's row in the size listing.

 @param allocation - the machine's virtual CPUs and memory

 @param prices - Beam price list answer

 @param tier - tier the row describes

 @param taken - whether this is the tier a create asks for first

 @returns the row as one printed line

 @example
 ```ts
 beamTierRow({ allocation: { memoryGiB: 8, vcpus: 4 }, prices, taken: true, tier: 'spot' });
 ```
 */
function beamTierRow({
  allocation,
  preferred,
  prices,
  taken,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly preferred: boolean;
  readonly prices: BeamPriceListRead;
  readonly taken: boolean;
  readonly tier: BeamTier;
},): string {
  /**
   Where this tier stands among the fallback tiers, in words.
   */
  const role = preferred
    ? 'the tier a create asks for first'
    : (tier === 'shared')
      ? 'taken when spot is unavailable and Beam accepts the size on shared'
      : 'taken when spot is unavailable and shared refuses the size or is unavailable';
  return `${(taken) ? '* ' : NOT_TAKEN_MARK}on Beam's ${tier} tier, ${role}: ${
    beamPriceClause({
      allocation,
      prices,
      tier,
    },)
  }${(taken) ? TAKEN_MARK : ''}`;
}

/**
 The lines the `sizes` command prints for Beam: the allocation a create with these
 floors would ask for, every tier it may be made on and what an hour costs, with
 the tier a create asks for first marked.

 @param allocation - the machine's virtual CPUs and memory

 @param floors - the floors in effect, saying whether the default set them

 @param prices - Beam price list answer read at the listing

 @returns the listing's lines

 @example
 ```ts
 beamSizesLines({ allocation: { memoryGiB: 8, vcpus: 4 }, floors, prices });
 ```
 */
export function beamSizesLines({
  allocation,
  floors,
  prices,
  rental,
}: {
  readonly allocation: BeamAllocation;
  readonly floors: SizeFloors;
  readonly prices: BeamPriceListRead;
  readonly rental?: RentalKind;
},): readonly string[] {
  /**
   Tiers a create of this size may take, in the order it tries them.
   */
  const tiers = beamTiersForRental(rental === undefined ? {} : { rental, },);
  /**
   The first tier a create asks for among those of the rental kind.
   */
  const first = tiers[0] ?? PREFERRED_TIER;
  /**
   Words naming the order of the tiers printed.
   */
  const order = (rental === undefined)
    ? 'it asks for spot first, then shared, then performance, which is taken when spot or shared is unavailable or shared refuses the machine\'s size'
    : (rental === 'spot')
      ? 'it asks for the spot tier alone'
      : 'it asks for shared first, then performance, which is taken when shared is unavailable or shared refuses the machine\'s size';
  return [
    `Beam has no fixed server types: a create asks for ${String(allocation.vcpus,)} vCPUs and ${
      describeBeamMemory(allocation.memoryGiB,)
    } of memory to satisfy ${describeFloors(floors,)} in region ${BEAM_PRICE_REGION}; ${beamPriceListClause(prices)}; ${order}:`,
    ...tiers.map(function oneRow(tier,) {
      return beamTierRow({
        allocation,
        preferred: tier === first,
        prices,
        taken: tier === first,
        tier,
      },);
    },),
  ];
}

//endregion Words
