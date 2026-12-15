// The two reads the first watcher's transient counter poll made beside the interrupt rows: the pool
// health line from `zpool status -x`, and every non-zero device error count under
// `/sys/fs/btrfs/*/devinfo/*/error_stats`, both at every counter pass.
//
// This module runs both readers for one pass and gathers what each found and any first notice that a
// source could not be read.

import { btrfsPass, } from './btrfs-health.ts';
import { POOL_COMMAND_DEADLINE_MS, } from './constants.ts';
import { poolPass, } from './pool-health.ts';
import type { TreeReader, } from './read-tree.ts';
import type {
  BtrfsErrorStatsSnapshot,
  Finding,
  Paths,
  PoolHealthSnapshot,
} from './types.ts';

/**
 What one counter pass read and found for the pool and Btrfs health sources.
 */
export type HealthPassResult = Readonly<{
  /**
   What the next pass compares with, with the latest attempt's failure kept where there was one.
   */
  readonly poolHealth: PoolHealthSnapshot;
  /**
   What the next pass compares with, with the latest attempt's failure kept where there was one.
   */
  readonly btrfsErrorStats: BtrfsErrorStatsSnapshot;
  /**
   The findings this pass made, in pool-then-Btrfs order.
   */
  readonly findings: readonly Finding[];
  /**
   One notice per source that could not be read and has not already been said with this reason.
   */
  readonly notices: readonly string[];
}>;

/**
 Reads both health sources and compares them with the snapshots the last pass left.
 
 @param tree - the host being read
 
 @param paths - the locations and command to read
 
 @param previous - the snapshots the last pass left
 
 @param at - ISO 8601 time of the pass
 
 @param signal - aborts the pool command when the watch ends
 
 @returns the snapshots to keep, the findings, and any first notice of an unreadable source

 @example
 ```ts
 await healthPass({ tree, paths, previous: {}, at, signal, },);
 ```
 */
export async function healthPass({
  tree,
  paths,
  previous,
  at,
  signal,
  poolDeadlineMs,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
  previous: Readonly<{
    poolHealth?: PoolHealthSnapshot;
    btrfsErrorStats?: BtrfsErrorStatsSnapshot;
  }>;
  at: string;
  signal: AbortSignal;
  /**
   How long the pool command may run; absent means the shipped constant, which a test may shorten.
   */
  poolDeadlineMs?: number;
}>): Promise<HealthPassResult> {
  /**
   The pool health snapshot, finding and any first notice.
   */
  const poolResult = await poolPass({
    words: paths.zpoolStatus,
    ...(previous.poolHealth === undefined ? {} : { previous: previous.poolHealth, }),
    at,
    signal,
    deadlineMs: poolDeadlineMs ?? POOL_COMMAND_DEADLINE_MS,
  },);
  /**
   The Btrfs snapshot, finding and any first notice.
   */
  const btrfsResult = await btrfsPass({
    tree,
    root: paths.btrfsRoot,
    ...(previous.btrfsErrorStats === undefined ? {} : { previous: previous.btrfsErrorStats, }),
    at,
  },);
  /**
   The findings this pass made, in pool-then-Btrfs order.
   */
  const findings: Finding[] = [];
  /**
   The two step results, read in one loop for their findings.
   */
  for (const result of [
    poolResult,
    btrfsResult,
  ]) {
    /**
     The finding this source made, or the absence.
     */
    const { finding, } = result;
    if (!finding.found) continue;
    findings.push(finding.value,);
  }
  /**
   The notices this pass says about a source that could not be read.
   */
  const notices: string[] = [];
  if (poolResult.notice !== undefined) notices.push(poolResult.notice,);
  if (btrfsResult.notice !== undefined) notices.push(btrfsResult.notice,);
  return {
    poolHealth: poolResult.snapshot,
    btrfsErrorStats: btrfsResult.snapshot,
    findings,
    notices,
  };
}
