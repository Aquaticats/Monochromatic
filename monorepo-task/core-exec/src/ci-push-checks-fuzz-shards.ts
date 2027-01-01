/**
 Sharding for the fuzz check: how many matrix jobs a run starts from the measured task times, and which tasks each one
 runs. The tasks of one package stay in one job, so they share the images and caches that job builds.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  folderOfFuzzTask,
} from './ci-push-checks-fuzz-targets.ts';
import {
  DEFAULT_FUZZ_TASK_MILLISECONDS,
  FUZZ_TASK_MILLISECONDS,
} from './ci-push-checks-fuzz-task-times.data.ts';
import {
  listedFoldersOf,
  longestFirstShardFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';

//region The shard sizing

/**
 The wall time one job aims for.
 */
export const FUZZ_TASKS_SHARD_TARGET_MILLISECONDS: number = 2_700_000;

/**
 The time one job spends before its first task starts.
 */
export const FUZZ_TASKS_SETUP_MILLISECONDS: number = 120_000;

//endregion The shard sizing

//region Sizing and filling the shards

/**
 The measured time of one package's selected tasks.

 @param addresses - the selected tasks

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 folderMillisecondsOf({ addresses: ['//package/a/core.fuzz:fuzz'], folder: 'package/a/core.fuzz' });
 ```
 */
function folderMillisecondsOf({
  addresses,
  folder,
}: {
  readonly addresses: readonly string[];
  readonly folder: string;
},): number {
  /**
   The folder's selected tasks.
   */
  const own = addresses.filter(function isOfFolder(address: string,): boolean {
    return folderOfFuzzTask(address,) === folder;
  },);
  return own.reduce(
    function addTask(
      total: number,
      address: string,
    ): number {
      return total + (FUZZ_TASK_MILLISECONDS[address] ?? DEFAULT_FUZZ_TASK_MILLISECONDS);
    },
    0,
  );
}

/**
 The package folders of some tasks, each once and ordered.

 @param addresses - the tasks

 @returns their folders

 @example
 ```ts
 foldersOfTasks(['//package/a/core.fuzz:fuzz']); // ['package/a/core.fuzz']
 ```
 */
function foldersOfTasks(addresses: readonly string[],): readonly string[] {
  return orderedFoldersOf(addresses.map(function folderOfAddress(address: string,): string {
    return folderOfFuzzTask(address,);
  },),);
}

/**
 The matrix a workflow's `fromJSON` reads for the fuzz shards.

 @param packages - the plan's task list, or empty when nothing is selected

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 fuzzTasksShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function fuzzTasksShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  /**
   The selected tasks.
   */
  const addresses = orderedFoldersOf(listedFoldersOf({ packages, },),);
  /**
   Their packages.
   */
  const folders = foldersOfTasks(addresses,);
  /**
   What they are estimated to take.
   */
  const estimated = folders.reduce(
    function addFolder(
      total: number,
      folder: string,
    ): number {
      return total + folderMillisecondsOf({
        addresses,
        folder,
      },);
    },
    0,
  );
  // More jobs than packages would leave a job with nothing to run, which the step refuses.
  return shardMatrixOf({
    shards: Math.min(
      shardCountOfWork({
        estimatedMilliseconds: estimated,
        targetMilliseconds: FUZZ_TASKS_SHARD_TARGET_MILLISECONDS,
        setupMilliseconds: FUZZ_TASKS_SETUP_MILLISECONDS,
      },),
      Math.max(
        1,
        folders.length,
      ),
    ),
  },);
}

/**
 The tasks one matrix job runs, the tasks of one package together and in the order of their addresses.

 @param packages - the plan's task list

 @param shard - the matrix job

 @returns the job's tasks

 @example
 ```ts
 fuzzTasksShardTasksOf({ packages: '//package/a/core.fuzz:fuzz', shard: { index: 1, total: 1 } });
 ```
 */
export function fuzzTasksShardTasksOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  /**
   The selected tasks, ordered by address.
   */
  const addresses = orderedFoldersOf(listedFoldersOf({ packages, },),);
  /**
   This job's packages.
   */
  const folders = new Set(longestFirstShardFoldersOf({
    folders: foldersOfTasks(addresses,),
    shard,
    millisecondsOf: function millisecondsOfFolder(folder: string,): number {
      return folderMillisecondsOf({
        addresses,
        folder,
      },);
    },
  },),);
  return addresses.filter(function isThisJobs(address: string,): boolean {
    return folders.has(folderOfFuzzTask(address,),);
  },);
}

//endregion Sizing and filling the shards
