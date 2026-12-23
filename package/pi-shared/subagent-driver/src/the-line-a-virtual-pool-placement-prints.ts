/**
 The line a placement on a virtual selection prints: the selection, the pools its router may take, and the counts of the runs pinned
 to each pool.

 It stands in a file of its own because both the launcher's placement and the pool gate print it, and the placement module reads
 the gate's choice function.

 @module
 */

import {
  type ProviderPool,
  type VirtualPool,
  virtualTextOf,
} from './pool-limits.ts';
import {
  type PoolTallies,
  summaryTextOf,
} from './pool-tallies.ts';

/**
 Says the line a virtual selection's placement prints: the selection, the pools its router may take, and the counts of the runs
 pinned to each pool.

 @param virtual - the selection the run named

 @param pools - the pools the selection's router may take, with the limits a caller set

 @param tallies - how many runs each pool holds, counted for this placement

 @returns the line

 @example
 ```ts
 const line = virtualPoolPlacementLineOf({ virtual: VIRTUAL_WRITER, pools: VIRTUAL_WRITER.memberPools, tallies, },);
 ```
 */
export function virtualPoolPlacementLineOf({
  virtual,
  pools,
  tallies,
}: {
  readonly virtual: VirtualPool;
  readonly pools: readonly ProviderPool[];
  readonly tallies: PoolTallies;
},): string {
  /**
   The names of the pools that selection's router may take, in its own order.
   */
  const members = pools
    .map(function nameOf(pool,) {
      return pool.name;
    },)
    .join(', ',);
  return `pool: ${virtualTextOf({ virtual, },)}, its router may take ${members}, and the run holds no slot in any pool: ${summaryTextOf(tallies,)}`;
}
