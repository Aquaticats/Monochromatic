/**
 How many matrix jobs the Rust lint check needs, from the measured crate times, and which crates each job lints.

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
import { orderedCrateFoldersOf, } from './ci-push-checks-rust-crates.ts';
import {
  DEFAULT_RUST_LINT_MILLISECONDS,
  RUST_LINT_MILLISECONDS,
} from './ci-push-checks-rust-lint-times.data.ts';
import { namespaceMachineCountOf, } from './ci-push-checks-where-the-rust-jobs-run.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for.
 */
export const RUST_LINT_SHARD_TARGET_MILLISECONDS: number = 1_200_000;

/**
 The time one shard spends before its first crate starts: checkout, Ubuntu packages, the Rust toolchain, the tools and
 Pants.
 */
export const RUST_LINT_SETUP_MILLISECONDS: number = 180_000;

/**
 How many times faster one Namespace machine of 16 processors lints than the list of GitHub's measured times says. In
 runs 52069167487 and 52071599303 of 2026-12-27 UTC the crates each run linted list 4,278 and 4,267 seconds, with
 `package/system-monitor/app` at its 410 seconds, and the Clippy step took 765 and 835 seconds, 5.6 and 5.1 times faster.
 Rounded down to five.
 */
export const RUST_LINT_TIMES_FASTER_ON_NAMESPACE: number = 5;

/**
 How many times longer crates take on a GitHub machine than their listed times say when a run lints a part of them. The
 list comes from runs over every crate, where an earlier crate has compiled what a later one shares. The two push runs of
 2026-12-27 UTC with more than twenty crates took 2.54 and 2.18 times as long for the crates the list names (runs
 52038703240 and 52046965297). Rounded down to two.
 */
export const RUST_LINT_TIMES_LONGER_IN_A_PART_RUN: number = 2;

//endregion The measured shard sizing

//region Sizing and filling the shards

/**
 The measured time of one crate, or the default for a crate no run has measured.

 @param folder - the crate folder

 @returns the time in milliseconds

 @example
 ```ts
 rustLintMillisecondsOf({ folder: 'package/a/core' });
 ```
 */
export function rustLintMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return RUST_LINT_MILLISECONDS[folder] ?? DEFAULT_RUST_LINT_MILLISECONDS;
}

/**
 One folder's measured time, as the shared assignment reads it.

 @param folder - the crate folder

 @returns the time in milliseconds

 @example
 ```ts
 millisecondsOfFolder('package/a/core');
 ```
 */
function millisecondsOfFolder(folder: string,): number {
  return rustLintMillisecondsOf({ folder, },);
}

/**
 What one run's selected crates are estimated to take, one after another.

 @param folders - the selected folders, each once

 @returns the time in milliseconds

 @example
 ```ts
 estimatedMillisecondsOf(['package/a/core']);
 ```
 */
function estimatedMillisecondsOf(folders: readonly string[],): number {
  return folders.reduce(
    function addFolder(
      total: number,
      folder: string,
    ): number {
      return total + millisecondsOfFolder(folder,);
    },
    0,
  );
}

/**
 How many shards one run's selected crates need on GitHub's machines.

 @param packages - the plan's crate list, or empty when nothing is selected

 @returns at least one shard, and never more shards than crates

 @example
 ```ts
 rustLintShardCountOf({ packages: 'package/a/core' }); // 1
 ```
 */
export function rustLintShardCountOf({ packages, }: { readonly packages: string; },): number {
  /**
   The selected folders, each once.
   */
  const folders = orderedCrateFoldersOf(listedFoldersOf({ packages, },),);
  // More shards than crates would leave a shard with nothing to lint, which the step refuses.
  return Math.min(
    shardCountOfWork({
      estimatedMilliseconds: estimatedMillisecondsOf(folders,),
      targetMilliseconds: RUST_LINT_SHARD_TARGET_MILLISECONDS,
      setupMilliseconds: RUST_LINT_SETUP_MILLISECONDS,
    },),
    Math.max(
      1,
      folders.length,
    ),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the Rust lint shards.

 @param packages - the plan's crate list, or empty when nothing is selected

 @param takesNamespaceMachine - whether the check chooser chose a Namespace machine for the check

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 rustLintShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function rustLintShardMatrixOf({
  packages,
  takesNamespaceMachine = false,
}: {
  readonly packages: string;
  readonly takesNamespaceMachine?: boolean;
},): string {
  /**
   The selected crates, each once.
   */
  const folders = orderedCrateFoldersOf(listedFoldersOf({ packages, },),);
  /**
   What they are estimated to take on the list.
   */
  const estimated = estimatedMillisecondsOf(folders,) * RUST_LINT_TIMES_LONGER_IN_A_PART_RUN;
  /**
   How many Namespace machines the check takes.
   */
  const machines = namespaceMachineCountOf({
    // A run over every crate is far beyond the saving that pays with or without the factor.
    estimatedMilliseconds: estimated,
    timesFaster: RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
    takesNamespaceMachine,
    packageCount: folders.length,
  },);
  if (machines > 0) return namespaceMachineMatrix({ machines, },);
  return shardMatrixOf({ shards: rustLintShardCountOf({ packages, },), },);
}

/**
 The crates one matrix leg lints.

 @param packages - the plan's crate list

 @param shard - the matrix leg

 @returns the leg's folders, longest first

 @example
 ```ts
 rustLintShardFoldersOf({ packages: 'package/a/core', shard: { index: 1, total: 1 } }); // ['package/a/core']
 ```
 */
export function rustLintShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  return longestFirstShardFoldersOf({
    folders: orderedCrateFoldersOf(listedFoldersOf({ packages, },),),
    shard,
    millisecondsOf: millisecondsOfFolder,
  },);
}

//endregion Sizing and filling the shards
