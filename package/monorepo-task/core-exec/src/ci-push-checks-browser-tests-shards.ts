/**
 Sharding for the browser tests check: how many matrix jobs a run starts from the measured suite times, and which
 packages each shard builds and tests. Each shard pulls the image again, so shards are few.

 @module
 */

import {
  listedFoldersOf,
  longestFirstShardFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import {
  BROWSER_SUITE_MILLISECONDS,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
} from './ci-push-checks-browser-tests-times.data.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for.
 */
export const BROWSER_TESTS_SHARD_TARGET_MILLISECONDS: number = 900_000;

/**
 The time one shard spends before its first suite, its checkout, setup, preparation and image pull: between 96 s and
 124 s in the legs of runs 51713914393 and 51718066724.
 */
export const BROWSER_TESTS_SETUP_MILLISECONDS: number = 110_000;

//endregion The measured shard sizing

//region Sizing and filling the shards

/**
 The measured time of one suite's builds and tests, or the default for one no run has measured.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 browserSuiteMillisecondsOf('package/a/core');
 ```
 */
export function browserSuiteMillisecondsOf(folder: string,): number {
  return BROWSER_SUITE_MILLISECONDS.get(folder,) ?? DEFAULT_BROWSER_SUITE_MILLISECONDS;
}

/**
 How many shards one run's selected suites need.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 browserTestsShardCountOf({ packages: 'package/a/core' }); // 1
 ```
 */
export function browserTestsShardCountOf({ packages, }: { readonly packages: string; },): number {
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
      return total + browserSuiteMillisecondsOf(folder,);
    },
    0,
  );
  // More shards than suites would leave a shard with nothing to test, which the step refuses.
  return Math.min(
    shardCountOfWork({
      estimatedMilliseconds: estimated,
      targetMilliseconds: BROWSER_TESTS_SHARD_TARGET_MILLISECONDS,
      setupMilliseconds: BROWSER_TESTS_SETUP_MILLISECONDS,
    },),
    Math.max(
      1,
      folders.length,
    ),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the browser tests shards.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 browserTestsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function browserTestsShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  return shardMatrixOf({ shards: browserTestsShardCountOf({ packages, },), },);
}

/**
 The suites one matrix leg builds and runs.

 @param packages - the plan's package list

 @param shard - the matrix leg

 @returns the leg's folders, sorted

 @example
 ```ts
 browserTestsShardFoldersOf({ packages: 'package/a/core', shard: { index: 1, total: 1 } }); // ['package/a/core']
 ```
 */
export function browserTestsShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  return longestFirstShardFoldersOf({
    folders: orderedFoldersOf(listedFoldersOf({ packages, },),),
    shard,
    millisecondsOf: browserSuiteMillisecondsOf,
  },);
}

//endregion Sizing and filling the shards
