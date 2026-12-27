/**
 Sharding for the Oxlint package check: how many matrix jobs a run starts from the measured package times. Which
 packages each shard lints, how a shard is named and how the shards' record states join are the per-package modules'.

 The measurements come from GitHub Actions job log of run 50496832081 on 2026-12-19: its 206 selected packages finished
 one after another between 14:12:44.762Z and 14:40:45.212Z, which is 1,680.5 seconds of package work, and the job
 spent 81.8 seconds from its start until the first package's work began. The round-robin assignment over that measured
 list gives a largest shard of 508.1 seconds, so four shards fit under ten minutes of work and leave room under the
 job's 30-minute limit. The second run, 50503325331, finished 189 of its 205 selected packages in 1,737.8 seconds before
 the 30-minute limit ended the job, a mean of 9.2 seconds per package against the first run's 8.2.

 @module
 */

import {
  listedFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
} from './ci-push-checks-per-package-shards.ts';
import { takesNamespaceMachineForTheTypeScriptJobs, } from './ci-push-checks-where-the-typescript-jobs-run.ts';

export {
  parsePackageShard as parseOxlintShard,
  PackageShardError as OxlintShardError,
  shardFoldersOf,
  shardOfText,
  shardTokenOf,
  type PackageShard as OxlintShard,
} from './ci-push-checks-per-package-shards.ts';
export { mergePackageRecordStates as mergeOxlintRecordStates, } from './ci-push-checks-per-package-record-state.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for, which is a third of the job's 30-minute limit.

 The package work one shard gets is this target less {@link OXLINT_MEASURED_SETUP_MILLISECONDS}.
 */
export const OXLINT_SHARD_TARGET_MILLISECONDS: number = 600_000;

/**
 The time one shard spends before its first package starts, measured from run 50496832081's job log.
 */
export const OXLINT_MEASURED_SETUP_MILLISECONDS: number = 82_000;

/**
 The package work of run 50496832081's whole 206-package selection, measured from its job log.
 */
export const OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS: number = 1_680_500;

/**
 The number of packages run 50496832081 selected, from its job log's first lint line.
 */
const OXLINT_MEASURED_PACKAGE_COUNT: number = 206;

/**
 The mean package work per package from run 50496832081's job log.
 */
export const OXLINT_MEASURED_PACKAGE_MILLISECONDS: number = Math.round(
  OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS
    / OXLINT_MEASURED_PACKAGE_COUNT,
);

//endregion The measured shard sizing

//region Sizing the shards

/**
 How many shards one run's selected packages need, from the measured package times.

 An empty list gets one placeholder shard, because GitHub refuses an empty matrix before the job's condition can skip
 it. Every package selection uses the measured full-selection total, and a named list uses the measured mean per
 package.

 @param packages - the plan's package list, `*` for every package, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 shardCountOf({ packages: '*' }); // 4
 ```
 */
export function shardCountOf({ packages, }: { readonly packages: string; },): number {
  /**
   The package list without surrounding whitespace.
   */
  const trimmed = packages.trim();
  if (trimmed === '') return 1;
  /**
   The package work this selection is estimated to take.
   */
  const estimated = trimmed === '*'
    ? OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS
    : listedFoldersOf({ packages: trimmed, },)
      .length
      * OXLINT_MEASURED_PACKAGE_MILLISECONDS;
  return shardCountOfWork({
    estimatedMilliseconds: estimated,
    targetMilliseconds: OXLINT_SHARD_TARGET_MILLISECONDS,
    setupMilliseconds: OXLINT_MEASURED_SETUP_MILLISECONDS,
  },);
}

/**
 The matrix a workflow's `fromJSON` reads for the Oxlint shards.

 Oxlint reads source and runs no package test, so a Namespace machine can lint every package; a leg stays on GitHub only
 when the plan did not ask for a Namespace machine.

 @param packages - the plan's package list, `*` for every package, or empty when nothing is selected

 @param machines - the machine choice the hand-started run asked for

 @param runnerName - the name of the runner the plan runs on

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 oxlintShardMatrixOf({ packages: 'package/a/core' });
 // '[{"shard":1,"shards":1}]'
 ```
 */
export function oxlintShardMatrixOf({
  packages,
  machines = 'github',
  runnerName = '',
}: {
  readonly packages: string;
  readonly machines?: string;
  readonly runnerName?: string;
},): string {
  /**
   How many shards the selection needs.
   */
  const shards = shardCountOf({ packages, },);
  /**
   Whether this run asks the TypeScript jobs for Namespace machines.
   */
  const asksForNamespace = takesNamespaceMachineForTheTypeScriptJobs({
    runnerName,
    machines,
  },);
  return shardMatrixOf({
    shards,
    namespaceOf: function legTakesNamespace(): boolean {
      return asksForNamespace;
    },
  },);
}

//endregion Sizing the shards
