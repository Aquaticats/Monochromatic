/**
 A Beam machine's size, the tiers it may be made on, and the words that say what
 it cost.

 Beam has no catalogue of fixed sizes: a machine is made at the virtual CPUs and
 memory asked for, and each CPU tier is billed from the same published per-vCPU
 and per-GiB rates. A create asks for spot first; when spot is unavailable it
 falls back to a tier that cannot be interrupted, shared when the machine fits
 shared's 8 vCPU and 16 GiB ceiling and performance otherwise.

 @module
 */

import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
  describeFloors,
  type SizeFloors,
} from '../size-request.ts';
import {
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from '../sizes-listing.ts';
import {
  BEAM_TIER_RATES_USD,
  beamHourUsd,
  formatBeamHour,
  PREFERRED_TIER,
  SHARED_MAX_MEMORY_GIB,
  SHARED_MAX_VCPUS,
  type BeamTier,
} from './config.ts';

//region Constants

/**
 Mebibytes in one gibibyte, the factor between a machine's GiB and Beam's MiB.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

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
 beamAllocation({ request: { vcpus: 2 } }); // { memoryGiB: 8, vcpus: 2 }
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
  return {
    memoryGiB: request.memoryGiB ?? DEFAULT_FLOOR_MEMORY_GIB,
    vcpus: request.vcpus ?? DEFAULT_FLOOR_VCPUS,
  };
}

/**
 Whether a machine of this size fits the shared tier.

 @param allocation - the machine's size

 @returns whether shared can hold it, at most 8 vCPUs and 16 GiB

 @example
 ```ts
 fitsShared({ memoryGiB: 16, vcpus: 8 }); // true
 fitsShared({ memoryGiB: 32, vcpus: 16 }); // false
 ```
 */
export function fitsShared(allocation: BeamAllocation,): boolean {
  return (allocation.vcpus <= SHARED_MAX_VCPUS)
    && (allocation.memoryGiB <= SHARED_MAX_MEMORY_GIB);
}

/**
 Every tier a create of this size tries, in order: spot first, then shared when
 the size fits shared, then performance; a size that does not fit shared skips
 shared and tries performance after spot.

 @param allocation - the machine's size

 @returns the tiers to try, in order

 @example
 ```ts
 beamTiersToTry({ memoryGiB: 4, vcpus: 2 }); // ['spot', 'shared', 'performance']
 beamTiersToTry({ memoryGiB: 32, vcpus: 16 }); // ['spot', 'performance']
 ```
 */
export function beamTiersToTry(allocation: BeamAllocation,): readonly BeamTier[] {
  return fitsShared(allocation,)
    ? [
      'spot',
      'shared',
      'performance',
    ]
    : [
      'spot',
      'performance',
    ];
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
 The line a create prints about the size and tier it made, and what an hour of
 that machine costs at Beam's published rates.

 @param allocation - the machine's virtual CPUs and memory

 @param floors - the floors in effect, saying whether the default set them

 @param tier - the tier the machine was made on

 @param requestedTier - the tier the create asked for first, which is spot

 @returns the one-line description

 @example
 ```ts
 describeBeamMachine({ allocation: { memoryGiB: 8, vcpus: 4 }, floors: { fromDefault: true, request: { memoryGiB: 8, vcpus: 4 } }, tier: 'spot' });
 ```
 */
export function describeBeamMachine({
  allocation,
  floors,
  requestedTier,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly floors: SizeFloors;
  readonly requestedTier: BeamTier;
  readonly tier: BeamTier;
},): string {
  /**
   What an hour of the machine on this tier costs at the published rates.
   */
  const hour = beamHourUsd({
    memoryGiB: allocation.memoryGiB,
    tier,
    vcpus: allocation.vcpus,
  },);
  /**
   Why a tier other than the one asked for was taken, in words.
   */
  const fallback = (tier === requestedTier)
    ? ''
    : (tier === 'shared')
      ? ` (${requestedTier} was unavailable, so shared, which cannot be interrupted, was taken)`
      : ` (${requestedTier} was unavailable, so performance, which cannot be interrupted and is not limited to shared's ${String(SHARED_MAX_VCPUS,)} vCPUs and ${String(SHARED_MAX_MEMORY_GIB,)} GiB, was taken)`;
  return `size ${describeFloors(floors,)} fits ${String(allocation.vcpus,)} vCPUs and ${
    describeBeamMemory(allocation.memoryGiB,)
  } of memory on Beam's ${tier} tier, ${formatBeamHour(hour,)} USD per hour at Beam's published ${tier} rates, excluding tax${fallback}`;
}

/**
 One tier's row in the size listing.

 @param allocation - the machine's virtual CPUs and memory

 @param tier - tier the row describes

 @param taken - whether this is the tier a create asks for first

 @returns the row as one printed line

 @example
 ```ts
 beamTierRow({ allocation: { memoryGiB: 8, vcpus: 4 }, taken: true, tier: 'spot' });
 ```
 */
function beamTierRow({
  allocation,
  taken,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly taken: boolean;
  readonly tier: BeamTier;
},): string {
  /**
   What an hour of the machine on this tier costs at the published rates.
   */
  const hour = beamHourUsd({
    memoryGiB: allocation.memoryGiB,
    tier,
    vcpus: allocation.vcpus,
  },);
  /**
   Where this tier stands among the fallback tiers, in words.
   */
  const role = (tier === PREFERRED_TIER)
    ? 'the tier a create asks for first'
    : (tier === 'shared')
      ? `taken when spot is unavailable and the size fits shared, at most ${String(SHARED_MAX_VCPUS,)} vCPUs and ${String(SHARED_MAX_MEMORY_GIB,)} GiB`
      : 'taken when spot is unavailable and the size does not fit shared';
  /**
   Published rates of this tier.
   */
  const rates = BEAM_TIER_RATES_USD[tier];
  return `${(taken) ? '* ' : NOT_TAKEN_MARK}on Beam's ${tier} tier, ${role}: ${
    formatBeamHour(hour,)
  } USD per hour for ${String(allocation.vcpus,)} vCPUs and ${
    describeBeamMemory(allocation.memoryGiB,)
  } of memory at the published rates (${String(rates.cpuPerHour,)} USD per vCPU-hour and ${
    String(rates.memoryGiBHour,)
  } USD per GiB-hour), excluding tax${(taken) ? TAKEN_MARK : ''}`;
}

/**
 The lines the `sizes` command prints for Beam: the allocation a create with these
 floors would ask for, every tier it may be made on and what an hour costs, with
 the tier a create asks for first marked.

 @param allocation - the machine's virtual CPUs and memory

 @param floors - the floors in effect, saying whether the default set them

 @returns the listing's lines

 @example
 ```ts
 beamSizesLines({ allocation: { memoryGiB: 8, vcpus: 4 }, floors });
 ```
 */
export function beamSizesLines({
  allocation,
  floors,
}: {
  readonly allocation: BeamAllocation;
  readonly floors: SizeFloors;
},): readonly string[] {
  /**
   Tiers a create of this size may take, in the order it tries them.
   */
  const tiers = beamTiersToTry(allocation,);
  return [
    `Beam has no fixed server types: a create asks for ${String(allocation.vcpus,)} vCPUs and ${
      describeBeamMemory(allocation.memoryGiB,)
    } of memory to satisfy ${describeFloors(floors,)}; it asks for spot first, and when spot is unavailable it takes shared if the size fits shared (at most ${String(SHARED_MAX_VCPUS,)} vCPUs and ${String(SHARED_MAX_MEMORY_GIB,)} GiB), otherwise performance:`,
    ...tiers.map(function oneRow(tier,) {
      return beamTierRow({
        allocation,
        taken: tier === PREFERRED_TIER,
        tier,
      },);
    },),
  ];
}

//endregion Words
