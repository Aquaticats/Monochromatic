#!/usr/bin/env node

/**
 The step of the package tests check of `.github/workflows/push-checks.yml`: the packages the plan selected, this matrix
 leg's part of them built, type checked and tested.

 The work is `ci-push-checks-package-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, the leg's
 `SHARD` and the time the leg may keep starting packages, `START_LIMIT_MINUTES`, which the workflow gives the step as
 environment variables; writes the state token the record step carries; and turns a red package into the step's status.

 @example
 ```bash
 PACKAGES='package/or-throw/core' node package/monorepo-task/core-exec/src/ci-push-checks-package-tests-changed.ts
 ```
 */

import { packageTestsShardFoldersOf, } from './ci-push-checks-package-tests-shards.ts';
import {
  summaryLinesOf,
  testPackages,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import { encodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import { commandLineOfTask, } from './ci-push-checks-task-list-logic.ts';
import {
  parsePackageShard,
  shardTokenOf,
} from './ci-push-checks-per-package-shards.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 How many milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 The moment after which this leg starts no further package.

 @param startedAt - when the step started

 @returns the moment, or no limit when `START_LIMIT_MINUTES` is unset

 @example
 ```ts
 startDeadlineOf(Date.now());
 ```
 */
function startDeadlineOf(startedAt: number,): number {
  /**
   The workflow's limit, as text.
   */
  const text = process.env
    .START_LIMIT_MINUTES
    ?? '';
  if (text === '') return Number.POSITIVE_INFINITY;
  /**
   The limit as a number of minutes.
   */
  const minutes = Number(text,);
  if ((!Number.isFinite(minutes,)) || (minutes <= 0)) {
    failWith({
      message: `::error::START_LIMIT_MINUTES is not a number of minutes: ${text}`,
      status: 1,
    },);
  }
  return startedAt + (minutes * MILLISECONDS_PER_MINUTE);
}

/**
 Tests this leg's packages, writing the state its record step carries even when some package is red.

 @throws {@link StepExitError} With status 1 when a package is red

 @example
 ```ts
 await runPackageTestsStep();
 ```
 */
async function runPackageTestsStep(): Promise<void> {
  /**
   The moment the step started.
   */
  const startedAt = Date.now();
  /**
   The shard this matrix leg tests.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This leg's packages.
   */
  const folders = packageTestsShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The plan starts this job only for packages to test and never more legs than packages, so an empty leg means the list
  // was lost on the way. Passing it would record that nothing is red.
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no package for this shard, so nothing would be checked; the plan step writes the list',
      status: 1,
    },);
  }
  say(`Type checking and testing ${String(folders.length,)} package(s): ${folders.join(' ',)}`,);
  /**
   What became of each.
   */
  const outcomes = await testPackages({
    folders,
    cwd: process.cwd(),
    deadline: startDeadlineOf(startedAt,),
  },);
  for (const line of summaryLinesOf({ outcomes, },)) say(line,);
  /**
   The packages the next push must look at again.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function folderOfOutcome(outcome: PackageTestOutcome,): string {
      return outcome.folder;
    },);
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') !== '') {
    /**
     The token that names this leg's part of the matrix.
     */
    const partToken = shardTokenOf({ shard, },);
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `record-state=${encodePackageRecordState(red,)}${partToken === '' ? '' : ` ${partToken}`}\n`,
    },);
    /**
     The commands that run again what failed, which the job's last step prints beside the check's name.
     */
    const again = outcomes.flatMap(function tasksOfOutcome(outcome: PackageTestOutcome,): readonly string[] {
      return outcome.redTasks;
    },)
      .map(function commandOfTask(task: string,): string {
        return commandLineOfTask({ words: [task,], },);
      },);
    if (again.length > 0) await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `repeat=${JSON.stringify([...new Set(again,),],)}\n`,
    },);
    // The job's last step prints these beside the check's name, one command for each red package.
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `repeat=${JSON.stringify(red.map(function commandOf(folder: string,): string {
        return `pants --no-pantsd export-codegen //${folder}:test.unit`;
      },),)}\n`,
    },);
  }
  if (red.length > 0) throw new StepExitError(1,);
}

await runStep(runPackageTestsStep,);
