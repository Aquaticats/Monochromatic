#!/usr/bin/env node

/**
 The step of the Rust tests check of `.github/workflows/push-checks.yml`: the crates the check chooser selected, this
 matrix leg's part of them tested, and then the window tests of those that have one
 (`ci-push-checks-rust-tests-window.ts`) and the inspections of those that declare one
 (`ci-push-checks-rust-tests-inspections.ts`).

 The work is `ci-push-checks-rust-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, the leg's
 `SHARD` and the time the leg may keep starting crates, `START_LIMIT_MINUTES`, which the workflow gives the step as
 environment variables; settles the toolchain the tests compile with; writes the state token the record step carries; and
 turns a red crate into the step's status.

 Pants hands a task only the environment variables its target names, so the toolchain the job installed reaches no crate
 test through `RUSTUP_TOOLCHAIN`. This step makes it rustup's default, on a runner alone, and says which toolchain a task
 will then find.

 @example
 ```bash
 PACKAGES='package/jsonc-edit/core-rust' node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-changed.ts
 ```
 */

import {
  summaryLinesOf,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import { neededStepsMetOnce, } from './ci-push-checks-needed-steps-met-once.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  publishRedState,
  startDeadlineOf,
} from './ci-push-checks-per-package-step.ts';
import { runNeededStep, } from './ci-push-checks-package-tests-task.ts';
import {
  testCrates,
  type CrateTestOutcome,
} from './ci-push-checks-rust-tests-run.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import {
  testCrateInspections,
  withInspectionOutcomes,
} from './ci-push-checks-rust-tests-inspections.ts';
import { crateTestTaskIn, } from './ci-push-checks-rust-tests-task.ts';
import { testCrateWindows, } from './ci-push-checks-rust-tests-window.ts';
import { withWindowOutcomes, } from './ci-push-checks-rust-tests-window-outcomes.ts';
import {
  settleToolchain,
  skipGlobalZshCompletions,
} from './ci-push-checks-rust-tests-toolchain.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';
import { giveRuntimeFolder, } from './window-test-runtime-folder.ts';

/**
 Writes the commands that run the red crates' tests again, which the job's last step prints beside the check's name.

 @param outcomes - what became of each crate, with the tasks that run a red one again

 @example
 ```ts
 await publishRepeatCommands([]);
 ```
 */
async function publishRepeatCommands(outcomes: readonly PackageTestOutcome[],): Promise<void> {
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') === '') return;
  /**
   One command for each task of a red crate.
   */
  const commands = outcomes
    .flatMap(function tasksOfOutcome(outcome: PackageTestOutcome,): readonly string[] {
      return outcome.redTasks;
    },)
    .map(function commandOfTask(task: string,): string {
      return pantsCommandLineOf({ task, },);
    },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `repeat=${JSON.stringify(commands,)}\n`,
  },);
}

/**
 Writes whether this leg built a fresh nested compositor, which the save step of the workflow checks before it stores the
 binary.

 @param built - whether a fresh build of the compositor succeeded in this leg

 @example
 ```ts
 await publishCompositorBuilt(false);
 ```
 */
async function publishCompositorBuilt(built: boolean,): Promise<void> {
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') === '') return;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `compositor-built=${String(built,)}\n`,
  },);
}

/**
 Takes over what the rented machine found, when the plan sent this check there: its state for the record, and its red.

 @throws {@link StepExitError} With status 1 when the tests there were red or did not run

 @example
 ```ts
 await reportTheRentedRun();
 ```
 */
async function reportTheRentedRun(): Promise<void> {
  /**
   How the job on the rented machine ended, in GitHub's word.
   */
  const result = requiredEnvironment('RENTED_RESULT',);
  /**
   Which crates were red there, empty when no test ran.
   */
  const recordState = requiredEnvironment('RENTED_RECORD_STATE',);
  say(`The Rust tests ran on a rented machine, in the job of this run that names it; it ended with ${result}.`,);
  if (recordState !== '')
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `record-state=${recordState}\n`,
    },);
  if (result !== 'success') throw new StepExitError(1,);
}

/**
 Tests this leg's crates, writing the state its record step carries even when some crate is red.

 @throws {@link StepExitError} With status 1 when a crate is red

 @example
 ```ts
 await runRustTestsStep();
 ```
 */
async function runRustTestsStep(): Promise<void> {
  if (process.env
    .RENTED
    === 'true') {
    await reportTheRentedRun();
    return;
  }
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
   This leg's crates.
   */
  const folders = rustTestsShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The check chooser starts this job only for crates to test and never more legs than crates, so an empty leg means
  // the list was lost on the way. Passing it would record that nothing is red.
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no crate for this shard, so nothing would be tested; the plan step writes the list',
      status: 1,
    },);
  }
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  say(`Testing ${String(folders.length,)} crate(s): ${folders.join(' ',)}`,);
  await settleToolchain({
    cwd,
    parallelFrontend: true,
  },);
  await skipGlobalZshCompletions(cwd,);
  /**
   Meets a build two crates or a window test need once.
   */
  const runNeeded = neededStepsMetOnce(runNeededStep,);
  /**
   What became of each.
   */
  const tried = await testCrates({
    folders,
    cwd,
    deadline: startDeadlineOf(startedAt,),
    runNeeded,
  },);
  /**
   The same, each red crate with the task that runs it again.
   */
  const tested: readonly PackageTestOutcome[] = await Promise.all(tried.map(
    async function withTask(outcome: CrateTestOutcome,): Promise<PackageTestOutcome> {
      return {
        ...outcome,
        redTasks: outcome.verdict === 'passed'
          ? []
          : [await crateTestTaskIn({
            folder: outcome.folder,
            cwd,
          },),],
      };
    },
  ),);
  await giveRuntimeFolder();
  /**
   Whether this leg built a fresh nested compositor for its window tests.
   */
  const compositorState = { built: false, };
  /**
   The window tests of the crates that have one, after every crate's tests.
   */
  const windows = await testCrateWindows({
    folders,
    outcomes: tried,
    cwd,
    deadline: startDeadlineOf(startedAt,),
    runNeeded,
    noteCompositor: function recordCompositor(prepared,): void {
      compositorState.built = prepared.built;
    },
  },);
  /**
   Each crate with its window test in it.
   */
  const withWindows = withWindowOutcomes({
    outcomes: tested,
    windows,
  },);
  /**
   The inspections of the crates that declare one, after their tests.
   */
  const inspections = await testCrateInspections({
    folders,
    outcomes: tried,
    cwd,
    deadline: startDeadlineOf(startedAt,),
  },);
  /**
   Each crate with its inspections in it.
   */
  const outcomes = withInspectionOutcomes({
    outcomes: withWindows,
    inspections,
  },);
  for (const line of summaryLinesOf({ outcomes, },)) say(line,);
  /**
   The crates the next push must test again.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function folderOfOutcome(outcome: PackageTestOutcome,): string {
      return outcome.folder;
    },);
  await publishCompositorBuilt(compositorState.built,);
  await publishRedState({
    redPackages: red,
    shard,
    // A manual run tests what it was asked and carries nothing over, so its record names what this leg looked at, so a
    // person can read which crates the manual run covered.
    looked: process.env
      .GITHUB_EVENT_NAME
      === 'workflow_dispatch' ? folders : [],
  },);
  if (red.length === 0) return;
  await publishRepeatCommands(outcomes,);
  throw new StepExitError(1,);
}

await runStep(runRustTestsStep,);
