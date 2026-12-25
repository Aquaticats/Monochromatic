/**
 Sharding for the closure rule check: how many matrix jobs a run starts from the measured package times, and the
 matrix the workflow expands.

 Each package has the measured check time {@link closurePackageMillisecondsOf} reads, so a shard's parts are filled
 longest first onto the lightest shard rather than dealt round-robin over equal estimates. That keeps every part's
 estimated time within the even share of the whole selection the test pins.

 @module
 */

import { closurePackageMillisecondsOf, } from './ci-push-checks-closure-package-times.ts';
import {
  longestFirstShardFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';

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

//endregion The measured shard sizing

//region Sizing the shards

/**
 The package folders a space-separated plan package list names, without repeats and sorted by path.

 @param packages - the plan's package list

 @returns each named folder once, sorted by path

 @example
 ```ts
 selectedFoldersOf({ packages: 'package/b/core package/a/core package/b/core' }); // ['package/a/core', 'package/b/core']
 ```
 */
function selectedFoldersOf({ packages, }: { readonly packages: string; },): readonly string[] {
  /**
   The named folders, each kept once.
   */
  const unique = [...new Set(packages.split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },),),];
  return unique.toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

/**
 One folder's measured check time, as the shared assignment reads it.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 millisecondsOfClosureFolder('package/wg/cli-quicker-exempt');
 ```
 */
function millisecondsOfClosureFolder(folder: string,): number {
  return closurePackageMillisecondsOf({ folder, },);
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
  readonly shard: PackageShard;
},): readonly string[] {
  return longestFirstShardFoldersOf({
    folders: selectedFoldersOf({ packages, },),
    shard,
    millisecondsOf: millisecondsOfClosureFolder,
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
   The total so far.
   */
  let total = 0;
  for (const folder of selectedFoldersOf({ packages, },)) {
    total += closurePackageMillisecondsOf({ folder, },);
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
  return shardCountOfWork({
    estimatedMilliseconds: estimated,
    targetMilliseconds: CLOSURE_SHARD_TARGET_MILLISECONDS,
    setupMilliseconds: CLOSURE_MEASURED_SETUP_MILLISECONDS,
    packageCount: selectedFoldersOf({ packages, },)
      .length,
  },);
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
  return shardMatrixOf({ shards: closureShardCountOf({ packages, },), },);
}

//endregion Sizing the shards
