/**
 Sharding for the closure rule check: how many matrix jobs a run starts from the measured package times, and the
 matrix the workflow expands.

 The owner's decision of 2026-12-23 measured on a rented machine with 4 processors and 16 GiB: the driver and the
 library took 43 seconds once, a small package 33 to 52 seconds, `package/git-policy/cli` 267 seconds and a repeat 1 to
 6 seconds.

 @module
 */

import {
  type OxlintShard,
  shardFoldersOf,
} from './ci-push-checks-oxlint-shards.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for, one third of a 60-minute target beside the job's 90-minute limit.
 */
export const CLOSURE_SHARD_TARGET_MILLISECONDS: number = 1_200_000;

/**
 The time one shard spends before its first package is checked: tool install, system libraries, driver warm and the
 first package's cargo fetch.
 */
export const CLOSURE_MEASURED_SETUP_MILLISECONDS: number = 120_000;

/**
 The measured time of one small Rust package, from the owner's decision of 2026-12-23.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS: number = 60_000;

/**
 The folder whose measured check is longer than a small package's.
 */
const LONGEST_PACKAGE_FOLDER = 'package/git-policy/cli';

/**
 The measured time of {@link LONGEST_PACKAGE_FOLDER}, from the owner's decision of 2026-12-23.
 */
const LONGEST_PACKAGE_MILLISECONDS: number = 267_000;

//endregion The measured shard sizing

//region Sizing the shards

/**
 The package folders a space-separated plan package list names.

 @param packages - the plan's package list

 @returns each named folder, without empty words

 @example
 ```ts
 foldersOfPackageList({ packages: 'package/a/core package/b/core' }); // ['package/a/core', 'package/b/core']
 ```
 */
function foldersOfPackageList({ packages, }: { readonly packages: string; },): readonly string[] {
  return packages.split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },);
}

/**
 The package folders one matrix leg checks.

 The step that installs the system libraries and the step that checks the packages both ask here, so a leg installs
 what its own packages need and nothing else.

 @param packages - the plan's package list

 @param shard - the matrix leg

 @returns the leg's folders, sorted and kept once each

 @example
 ```ts
 closureShardFoldersOf({ packages: 'package/b/core package/a/core', shard: { index: 1, total: 2 } }); // ['package/a/core']
 ```
 */
export function closureShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: OxlintShard;
},): readonly string[] {
  return shardFoldersOf({
    folders: [...new Set(foldersOfPackageList({ packages, },),),].toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },),
    shard,
  },);
}

/**
 The estimated check time of one selected package list.

 @param packages - the plan's package list

 @returns the estimated milliseconds

 @example
 ```ts
 estimatedMillisecondsOf({ packages: 'package/wg/cli-quicker-exempt' }); // 60000
 ```
 */
function estimatedMillisecondsOf({ packages, }: { readonly packages: string; },): number {
  /**
   The folders the list names.
   */
  const folders = foldersOfPackageList({ packages, },);
  /**
   The total so far.
   */
  let total = 0;
  for (const folder of folders) {
    total += folder === LONGEST_PACKAGE_FOLDER ? LONGEST_PACKAGE_MILLISECONDS : CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
  }
  return total;
}

/**
 How many shards one run's selected packages need, from the measured package times.

 An empty list gets one placeholder shard, because GitHub refuses an empty matrix before the job's condition can skip it.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 closureShardCountOf({ packages: '' }); // 1
 ```
 */
export function closureShardCountOf({ packages, }: { readonly packages: string; },): number {
  /**
   What the selected packages are estimated to take.
   */
  const estimated = estimatedMillisecondsOf({ packages, },);
  /**
   The package work one shard may take beside its setup time.
   */
  const budget = Math.max(
    1,
    CLOSURE_SHARD_TARGET_MILLISECONDS - CLOSURE_MEASURED_SETUP_MILLISECONDS,
  );
  return Math.max(
    1,
    Math.ceil(estimated / budget,),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the closure shards.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 closureShardMatrixOf({ packages: 'package/wg/cli-quicker-exempt' });
 // '[{"shard":1,"shards":1}]'
 ```
 */
export function closureShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  /**
   How many shards the matrix has.
   */
  const shards = closureShardCountOf({ packages, },);
  return JSON.stringify(Array.from(
    { length: shards, },
    function legAt(
      _value: unknown,
      index: number,
    ) {
      return {
        shard: index + 1,
        shards,
      };
    },
  ),);
}

//endregion Sizing the shards
