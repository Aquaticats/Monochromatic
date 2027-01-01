/**
 Sharding for the Rust tests check: how many matrix jobs a run starts from the measured crate times, and which crates each
 shard tests.

 @module
 */

import {
  listedFoldersOf,
  longestFirstShardFoldersOf,
  namespaceMachineMatrix,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import {
  CRATE_TEST_MILLISECONDS,
  DEFAULT_CRATE_TEST_MILLISECONDS,
} from './ci-push-checks-rust-tests-times.data.ts';
import { namespaceMachineCountOf, } from './ci-push-checks-where-the-rust-jobs-run.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for.
 */
export const RUST_TESTS_SHARD_TARGET_MILLISECONDS: number = 900_000;

/**
 The time one shard spends before its first crate starts.
 */
export const RUST_TESTS_SETUP_MILLISECONDS: number = 130_000;

/**
 How many times faster one Namespace machine finishes the tests than GitHub's machines one after another do, when nothing
 is built yet. The step took 1,537 seconds for 83 crates on one machine of 16 processors and 32 GB on 2026-12-26 with an
 empty cache (run 51985617526), where the list sums to 9,281 with the 30-second default for the crates no run measured.
 With the last run's build in the cache it took 661 seconds for 78 crates (run 51974561335). In the two runs of
 2026-12-27 UTC the 82 crates of run 52069167487 list 7,767 seconds and their tests took 1,227 seconds, 6.3 times faster,
 and the 75 crates of run 52071599303 list 7,724 seconds and their tests took 1,086 seconds, 7.1 times faster. Rounded down
 the figure stays six, the one for an empty cache, because a machine can start without the cache at any time.
 */
export const RUST_TESTS_TIMES_FASTER_ON_NAMESPACE: number = 6;

//endregion The measured shard sizing

//region Sizing and filling the shards

/**
 The measured time of one crate's tests, or the default for a crate no run has measured.

 @param folder - the crate folder

 @returns the time in milliseconds

 @example
 ```ts
 crateTestMillisecondsOf('package/a/core-rust');
 ```
 */
export function crateTestMillisecondsOf(folder: string,): number {
  return CRATE_TEST_MILLISECONDS[folder] ?? DEFAULT_CRATE_TEST_MILLISECONDS;
}

/**
 The matrix a workflow's `fromJSON` reads for the Rust tests shards.

 @param packages - the plan's crate list, or empty when nothing is selected

 @param takesNamespaceMachine - whether the check chooser chose a Namespace machine for the check

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 rustTestsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function rustTestsShardMatrixOf({
  packages,
  takesNamespaceMachine = false,
}: {
  readonly packages: string;
  readonly takesNamespaceMachine?: boolean;
},): string {
  /**
   The selected folders, each once.
   */
  const folders = orderedFoldersOf(listedFoldersOf({ packages, },),);
  /**
   What they are estimated to take.
   */
  const estimated = folders.reduce(
    function addFolder(
      total: number,
      folder: string,
    ): number {
      return total + crateTestMillisecondsOf(folder,);
    },
    0,
  );
  /**
   How many Namespace machines the check takes.
   */
  const machines = namespaceMachineCountOf({
    estimatedMilliseconds: estimated,
    timesFaster: RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
    takesNamespaceMachine,
    packageCount: folders.length,
  },);
  if (machines > 0) return namespaceMachineMatrix({ machines, },);
  // More shards than crates would leave a shard with nothing to test, which the step refuses.
  return shardMatrixOf({
    shards: Math.min(
      shardCountOfWork({
        estimatedMilliseconds: estimated,
        targetMilliseconds: RUST_TESTS_SHARD_TARGET_MILLISECONDS,
        setupMilliseconds: RUST_TESTS_SETUP_MILLISECONDS,
      },),
      Math.max(
        1,
        folders.length,
      ),
    ),
  },);
}

/**
 The crates one matrix leg tests.

 @param packages - the plan's crate list

 @param shard - the matrix leg

 @returns the leg's folders, sorted

 @example
 ```ts
 rustTestsShardFoldersOf({ packages: 'package/a/core-rust', shard: { index: 1, total: 1 } });
 ```
 */
export function rustTestsShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  return longestFirstShardFoldersOf({
    folders: orderedFoldersOf(listedFoldersOf({ packages, },),),
    shard,
    millisecondsOf: crateTestMillisecondsOf,
  },);
}

//endregion Sizing and filling the shards
