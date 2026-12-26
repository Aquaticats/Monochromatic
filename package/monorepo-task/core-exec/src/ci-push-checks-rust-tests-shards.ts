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
import { takesNamespaceMachine, } from './ci-push-checks-where-the-rust-jobs-run.ts';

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
 How many times faster one Namespace machine finishes the tests than GitHub's machines beside each other do. It is one, so
 the check stays on GitHub, as long as a leg tests one crate after another: all crates took 39 minutes on one machine of
 16 processors on 2026-12-26 with nothing built before (run 51965926356), and the longest of GitHub's ten legs took 31
 that night (run 51937708363).
 */
export const RUST_TESTS_TIMES_FASTER_ON_NAMESPACE: number = 1;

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

 @param runnerName - the name of the runner the plan runs on, or empty for a GitHub machine

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 rustTestsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function rustTestsShardMatrixOf({
  packages,
  runnerName = '',
}: {
  readonly packages: string;
  readonly runnerName?: string;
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
  if (takesNamespaceMachine({
    estimatedMilliseconds: estimated,
    timesFaster: RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
    runnerName,
  },)) return namespaceMachineMatrix();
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
