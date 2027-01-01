#!/usr/bin/env node

/**
 The step of the container tests check of `.github/workflows/push-checks.yml`: the tasks the check chooser selected,
 this matrix job's part of them run.

 The work is `ci-push-checks-container-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, which
 holds task addresses, the job's `SHARD` and the time the job may keep starting tasks, `START_LIMIT_MINUTES`, which the
 workflow gives the step as environment variables; settles the toolchain the tasks compile with; writes the state token
 the record step carries; and turns a red task into the step's status.

 @example
 ```bash
 PACKAGES='//package/search-shadow/cli:test.container' node package/monorepo-task/core-exec/src/ci-push-checks-container-tests-changed.ts
 ```
 */

import { glob, } from 'node:fs/promises';
import { dirname, } from 'node:path';

import { runContainerTasks, } from './ci-push-checks-container-tests-run.ts';
import {
  containerSummaryLinesOf,
  type ContainerTaskOutcome,
} from './ci-push-checks-container-tests-summary.ts';
import { containerTestsShardTasksOf, } from './ci-push-checks-container-tests-shards.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  publishRedState,
  startDeadlineOf,
} from './ci-push-checks-per-package-step.ts';
import { settleToolchain, } from './ci-push-checks-rust-tests-toolchain.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';

/**
 Writes the commands that run the red tasks again, which the job's last step prints beside the check's name.

 @param addresses - the red tasks

 @example
 ```ts
 await publishRepeatCommands([]);
 ```
 */
async function publishRepeatCommands(addresses: readonly string[],): Promise<void> {
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') === '') return;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `repeat=${JSON.stringify(addresses.map(function commandOfTask(task: string,): string {
      return pantsCommandLineOf({ task, },);
    },),)}\n`,
  },);
}

/**
 Runs this job's tasks, writing the state its record step carries even when some task is red.

 @throws {@link StepExitError} With status 1 when a task is red

 @example
 ```ts
 await runContainerTestsStep();
 ```
 */
async function runContainerTestsStep(): Promise<void> {
  /**
   The moment the step started.
   */
  const startedAt = Date.now();
  /**
   The shard this matrix job runs.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This job's tasks.
   */
  const addresses = containerTestsShardTasksOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The check chooser starts this job only for tasks to run and never more jobs than packages, so an empty job means
  // the list was lost on the way. Passing it would record that nothing is red.
  if (addresses.length === 0) {
    failWith({
      message: '::error::PACKAGES names no task for this shard, so nothing would be run; the plan step writes the list',
      status: 1,
    },);
  }
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  say(`Running ${String(addresses.length,)} container task(s): ${addresses.join(' ',)}`,);
  await settleToolchain({ cwd, },);
  /**
   The folders that hold a crate, whose locked dependencies are fetched before their tasks.
   */
  const crateFolders = new Set((await Array.fromAsync(glob(
    'package/*/*/Cargo.toml',
    { cwd, },
  ),)).map(function folderOfManifest(manifest: string,): string {
    return dirname(manifest,);
  },),);
  /**
   What became of each.
   */
  const outcomes = await runContainerTasks({
    addresses,
    cwd,
    crateFolders,
    deadline: startDeadlineOf(startedAt,),
  },);
  for (const line of containerSummaryLinesOf({ outcomes, },)) say(line,);
  /**
   The tasks the next night must run again.
   */
  const red = outcomes.filter(function isRed(outcome: ContainerTaskOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function addressOfOutcome(outcome: ContainerTaskOutcome,): string {
      return outcome.address;
    },);
  await publishRedState({
    redPackages: red,
    shard,
  },);
  if (red.length === 0) return;
  await publishRepeatCommands(red,);
  throw new StepExitError(1,);
}

await runStep(runContainerTestsStep,);
