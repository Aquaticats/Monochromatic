/**
 How many matrix jobs the Rust lint check needs, from the measured crate times, and which crates each job lints.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import {
  listedFoldersOf,
  longestFirstShardFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedCrateFoldersOf, } from './ci-push-checks-rust-crates.ts';
import { cratesAtOnceOf, } from './ci-push-checks-rust-lint-crates-at-once.ts';
import {
  DEFAULT_RUST_LINT_MILLISECONDS,
  RUST_LINT_MILLISECONDS,
} from './ci-push-checks-rust-lint-times.data.ts';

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
 How many shards one run's selected crates need.

 Each crate's measured time is wall time while up to the machine's share of crates ran beside it, so the sum of the
 times is divided by that share before it is compared with one leg's crate-work budget. A single crate longer than a
 leg's budget still bounds its leg's wall time, which no extra shard can shorten.

 @param packages - the plan's crate list, or empty when nothing is selected

 @param processors - whole processors the planning machine has, read from the machine at run time

 @param totalMemoryBytes - the planning machine's memory in bytes, read from the machine at run time

 @returns at least one shard, and never more shards than crates

 @example
 ```ts
 rustLintShardCountOf({ packages: 'package/a/core' }); // 1
 ```
 */
export function rustLintShardCountOf({
  packages,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
}: {
  readonly packages: string;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
},): number {
  /**
   The selected folders, each once.
   */
  const folders = orderedCrateFoldersOf(listedFoldersOf({ packages, },),);
  /**
   What they are estimated to take, summed across the crates.
   */
  const estimatedSum = folders.reduce(
    function addFolder(
      total: number,
      folder: string,
    ): number {
      return total + millisecondsOfFolder(folder,);
    },
    0,
  );
  /**
   How many crates a leg runs at once on the planning machine.
   */
  const atOnce = cratesAtOnceOf({
    processors,
    totalMemoryBytes,
  },);
  // More shards than crates would leave a shard with nothing to lint, which the step refuses.
  return Math.min(
    shardCountOfWork({
      estimatedMilliseconds: estimatedSum / atOnce,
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

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 rustLintShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function rustLintShardMatrixOf({ packages, }: { readonly packages: string; },): string {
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
