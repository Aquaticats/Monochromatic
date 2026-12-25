/**
 Sharding for the package tests check: how many matrix jobs a run starts from the measured package times, and which
 packages each shard builds and tests.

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
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for: about what the longest measured package, `package/mvm/cli`, takes by itself, so more
 shards would not end a run sooner and each would bill its own setup.
 */
export const PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS: number = 900_000;

/**
 The time one shard spends before its first package starts: between 74 s and 104 s in the legs of runs 51682254846 and
 51688631828 that installed no locked tool.
 */
export const PACKAGE_TESTS_SETUP_MILLISECONDS: number = 100_000;

/**
 What one package's type check adds to its leg: the median Pants run of a type check target in the legs of run
 51696884631, about a fifth of it the compiler and the rest Pants. The measured package times hold none of it.
 */
export const TYPE_CHECK_MILLISECONDS: number = 2_200;

//endregion The measured shard sizing

//region Sizing and filling the shards

/**
 The measured time of one package's build and tests, or the default for a package no run has measured, with its type
 check.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 testedPackageMillisecondsOf({ folder: 'package/a/core' });
 ```
 */
export function testedPackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return (TESTED_PACKAGE_MILLISECONDS.get(folder,) ?? DEFAULT_TESTED_PACKAGE_MILLISECONDS) + TYPE_CHECK_MILLISECONDS;
}

/**
 One folder's measured time, as the shared assignment reads it.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 millisecondsOfFolder('package/a/core');
 ```
 */
function millisecondsOfFolder(folder: string,): number {
  return testedPackageMillisecondsOf({ folder, },);
}

/**
 How many shards one run's selected packages need.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 packageTestsShardCountOf({ packages: 'package/a/core' }); // 1
 ```
 */
export function packageTestsShardCountOf({ packages, }: { readonly packages: string; },): number {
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
      return total + millisecondsOfFolder(folder,);
    },
    0,
  );
  // More shards than packages would leave a shard with nothing to test, which the step refuses.
  return Math.min(
    shardCountOfWork({
      estimatedMilliseconds: estimated,
      targetMilliseconds: PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS,
      setupMilliseconds: PACKAGE_TESTS_SETUP_MILLISECONDS,
    },),
    Math.max(
      1,
      folders.length,
    ),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the package tests shards.

 @param packages - the plan's package list, or empty when nothing is selected

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 packageTestsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function packageTestsShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  return shardMatrixOf({ shards: packageTestsShardCountOf({ packages, },), },);
}

/**
 The packages one matrix leg builds and tests.

 @param packages - the plan's package list

 @param shard - the matrix leg

 @returns the leg's folders, sorted

 @example
 ```ts
 packageTestsShardFoldersOf({ packages: 'package/a/core', shard: { index: 1, total: 1 } }); // ['package/a/core']
 ```
 */
export function packageTestsShardFoldersOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  return longestFirstShardFoldersOf({
    folders: orderedFoldersOf(listedFoldersOf({ packages, },),),
    shard,
    millisecondsOf: millisecondsOfFolder,
  },);
}

//endregion Sizing and filling the shards
