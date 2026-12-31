#!/usr/bin/env node

/**
 The Oxlint package check of `.github/workflows/push-checks.yml`: the packages the check chooser selected, each linted
 once by its Oxlint wrapper for every Oxlint task its `BUILD` file declares, as many at once as the machine has processors.

 The selection and the task runs are `ci-push-checks-oxlint-packages.ts` beside this file; this entry reads the plan's
 `SINCE` range and `PACKAGES` list, which the workflow gives the step as environment variables, writes the state token the
 record step carries, and turns the check's status into the step's. Imports only `node:` modules and sibling files that
 do, because the job runs it with the runner's Node.

 @example
 ```bash
 SINCE=whole-tree PACKAGES='*' node package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts
 ```
 */

import { availableParallelism, } from 'node:os';

import { buildInOneCall, } from './ci-push-checks-oxlint-builds.ts';
import { oxlintChangedPackages, } from './ci-push-checks-oxlint-packages.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { encodeOxlintRecordState, } from './ci-push-checks-oxlint-record-state.ts';
import {
  parseOxlintShard,
  shardTokenOf,
} from './ci-push-checks-oxlint-shards.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';
import {
  appendToRunnerFile,
  runProgram,
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Builds the Oxlint config once before the selected packages are linted.

 @param cwd - the checkout root
 */
async function buildOxlintConfig({ cwd, }: {
  readonly cwd: string;
},): Promise<void> {
  /**
   What building the config ended with.
   */
  const outcome = await runProgram({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: '//package/config/oxlint:build:js:node', },),
    cwd,
  },);
  if (outcome.status !== 0) {
    throw new Error(`building the Oxlint config ended with status ${String(outcome.status,)}`,);
  }
}

/**
 Runs the Oxlint package check for this step, writing the state its record step carries even when some package is red.

 @throws {@link StepExitError} With status 1 when a package failed or a known-red package became clean

 @example
 ```ts
 await runOxlintCheck();
 ```
 */
async function runOxlintCheck(): Promise<void> {
  /**
   The environment of this step.
   */
  const {
    SINCE,
    PACKAGES,
    SHARD,
    GITHUB_OUTPUT,
  } = process.env;
  /**
   The check chooser's own range value for this check, which it always writes.
   */
  const since = SINCE
    ?? WHOLE_TREE_START;
  /**
   The shard this matrix leg lints, or the one only shard when the variable is unset.
   */
  const shard = parseOxlintShard({ text: SHARD ?? '', },);
  /**
   The record token that marks this shard's state.
   */
  const partToken = shardTokenOf({ shard, },);
  /**
   How many packages are linted at once, one for each processor: one lint uses a single processor for most of its time, and
   the largest of eight measured on 2026-12-31 held 1.5 GB.
   */
  const atOnce = availableParallelism();
  /**
   The status the check ended with.
   */
  const status = await oxlintChangedPackages({
    since,
    cwd: process.cwd(),
    prepare: buildOxlintConfig,
    atOnce,
    buildTogether: async function buildAllOfThem({
      folders,
      cwd,
    },): Promise<readonly string[]> {
      return await buildInOneCall({
        folders,
        cwd,
        atOnce,
      },);
    },
    shard,
    ...(PACKAGES === undefined ? {} : { packages: PACKAGES, }),
    onRecord: async function writeState({ redPackages, },): Promise<void> {
      if ((GITHUB_OUTPUT === undefined) || (GITHUB_OUTPUT === '')) return;
      await appendToRunnerFile({
        variable: 'GITHUB_OUTPUT',
        text: `record-state=${encodeOxlintRecordState(redPackages,)}${partToken === '' ? '' : ` ${partToken}`}\n`,
      },);
    },
  },);
  if (status !== 0) throw new StepExitError(status,);
}

await runStep(runOxlintCheck,);
