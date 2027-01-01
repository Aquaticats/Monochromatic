/**
 Sharding for the Oxlint package check: how many matrix jobs a run starts from the measured package times. Which
 packages each shard lints, how a shard is named and how the shards' record states join are the per-package modules'.

 The measurements come from two trial runs of 2026-12-31 that took every package on one machine with four processors:
 run 53010415521 linted all of them in 635 seconds with nothing kept from earlier runs, and run 53015007846 built what the
 lint reads in 83 seconds. With the kept results of the slowest rule the same lint took 192 seconds. The sizing takes the
 slower case, so a run after a change of the lock file fits as well. One machine is enough for every selection then, which
 the kept results need: only a run on one machine stores them.

 @module
 */

import {
  listedFoldersOf,
  shardCountOfWork,
  shardMatrixOf,
} from './ci-push-checks-per-package-shards.ts';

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
 The wall time one shard aims for, which is half of the job's 30-minute limit.

 The package work one shard gets is this target less {@link OXLINT_MEASURED_SETUP_MILLISECONDS}.
 */
export const OXLINT_SHARD_TARGET_MILLISECONDS: number = 900_000;

/**
 The time one shard spends before the step that lints, measured from run 53010415521.
 */
export const OXLINT_MEASURED_SETUP_MILLISECONDS: number = 48_000;

/**
 The work of the whole selection: the builds of run 53015007846 and the lint of run 53010415521.
 */
export const OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS: number = 718_000;

/**
 The number of packages both runs selected, from the first line of the lint.
 */
const OXLINT_MEASURED_PACKAGE_COUNT: number = 225;

/**
 The mean work of one package in those runs.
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
 shardCountOf({ packages: '*' }); // 1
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
 when the check chooser did not ask for a Namespace machine.

 @param packages - the plan's package list, `*` for every package, or empty when nothing is selected

 @param takesNamespaceMachine - whether the check chooser chose Namespace machines for the check

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 oxlintShardMatrixOf({ packages: 'package/a/core' });
 // '[{"shard":1,"shards":1}]'
 ```
 */
export function oxlintShardMatrixOf({
  packages,
  takesNamespaceMachine = false,
}: {
  readonly packages: string;
  readonly takesNamespaceMachine?: boolean;
},): string {
  /**
   How many shards the selection needs.
   */
  const shards = shardCountOf({ packages, },);
  return shardMatrixOf({
    shards,
    namespaceOf: function legTakesNamespace(): boolean {
      return takesNamespaceMachine;
    },
  },);
}

//endregion Sizing the shards
