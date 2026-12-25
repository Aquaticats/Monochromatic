#!/usr/bin/env node

/**
 The step of the Rust tests check of `.github/workflows/push-checks.yml`: the crates the plan selected, this matrix leg's
 part of them tested, and then the window tests of those that have one (`ci-push-checks-rust-tests-window.ts`).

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
  appendCargoSettings,
  cargoHomeOf,
} from './ci-push-checks-fetch-locked-crates.ts';
import {
  summaryLinesOf,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  publishRedState,
  startDeadlineOf,
} from './ci-push-checks-per-package-step.ts';
import {
  testCrates,
  type CrateTestOutcome,
} from './ci-push-checks-rust-tests-run.ts';
import { rustTestsShardFoldersOf, } from './ci-push-checks-rust-tests-shards.ts';
import { crateTestTaskIn, } from './ci-push-checks-rust-tests-task.ts';
import { testCrateWindows, } from './ci-push-checks-rust-tests-window.ts';
import { withWindowOutcomes, } from './ci-push-checks-rust-tests-window-outcomes.ts';
import {
  appendToRunnerFile,
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';

/**
 Where Cargo puts what it builds on the way: a folder of each workspace's own under Cargo's home, outside the checkout, as
 the developers' machine has it. A test's temporary folder then lies in no repository and under no folder that names its
 package, which tests that search upwards or compare printed paths need.
 */
const BUILD_FOLDER_LINE = 'build-dir = "{cargo-cache-home}/build/{workspace-path-hash}"';

/**
 Makes the toolchain the job installed the one every task finds, and writes the Cargo settings a runner's compile needs.

 @param cwd - the checkout root

 @example
 ```ts
 await settleToolchain(process.cwd());
 ```
 */
async function settleToolchain(cwd: string,): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'default',
      requiredEnvironment('RUSTUP_TOOLCHAIN',),
    ],
    cwd,
  },);
  // What a task finds: the same question with the job's own variable taken away.
  await runProgramOrEnd({
    file: 'env',
    args: [
      '--unset=RUSTUP_TOOLCHAIN',
      'rustc',
      '--version',
    ],
    cwd,
  },);
  await appendCargoSettings({
    buildLines: [BUILD_FOLDER_LINE,],
    cargoHome: cargoHomeOf({
      cargoHome: process.env
        .CARGO_HOME
        ?? '',
      home: process.env
        .HOME
        ?? '',
    },),
  },);
}

/**
 The file every zsh on the runner reads first.
 */
const GLOBAL_ZSH_ENVIRONMENT_FILE = '/etc/zsh/zshenv';

/**
 Keeps Ubuntu's global zshrc from loading completions, which it does before a test's own. On the hosted image that stops
 a shell with a question about folders it holds to be insecure, and the developers' machine has no such global step. The
 variable is the one the comment in Ubuntu's zshrc names.

 @param cwd - the checkout root

 @example
 ```ts
 await skipGlobalZshCompletions(process.cwd());
 ```
 */
async function skipGlobalZshCompletions(cwd: string,): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  /**
   Whether zsh's global folder is there, which the install step makes when a crate of this leg needs zsh.
   */
  const facts = await pathFacts(GLOBAL_ZSH_ENVIRONMENT_FILE,);
  if (!facts.exists) return;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'sh',
      '-c',
      `echo skip_global_compinit=1 >> ${GLOBAL_ZSH_ENVIRONMENT_FILE}`,
    ],
    cwd,
  },);
}

/**
 Gives the window tests a folder for their sockets on a runner, which has no login session to make one. Some of the
 window tests take `XDG_RUNTIME_DIR` as they find it, and the compositor cannot open its socket without it.

 @example
 ```ts
 await giveRuntimeFolder();
 ```
 */
async function giveRuntimeFolder(): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  if ((process.env
    .XDG_RUNTIME_DIR
    ?? '') !== '') return;
  /**
   The folder, which only this account can open, as the specification of the variable asks.
   */
  const folder = join(
    requiredEnvironment('RUNNER_TEMP',),
    'window-test-runtime',
  );
  await mkdir(
    folder,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  process.env
    .XDG_RUNTIME_DIR = folder;
}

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
 Tests this leg's crates, writing the state its record step carries even when some crate is red.

 @throws {@link StepExitError} With status 1 when a crate is red

 @example
 ```ts
 await runRustTestsStep();
 ```
 */
async function runRustTestsStep(): Promise<void> {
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
  // The plan starts this job only for crates to test and never more legs than crates, so an empty leg means the list was
  // lost on the way. Passing it would record that nothing is red.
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
  await settleToolchain(cwd,);
  await skipGlobalZshCompletions(cwd,);
  /**
   What became of each.
   */
  const tried = await testCrates({
    folders,
    cwd,
    deadline: startDeadlineOf(startedAt,),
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
   The window tests of the crates that have one, after every crate's tests.
   */
  const windows = await testCrateWindows({
    folders,
    outcomes: tried,
    cwd,
    deadline: startDeadlineOf(startedAt,),
  },);
  /**
   Each crate with its window test in it.
   */
  const outcomes = withWindowOutcomes({
    outcomes: tested,
    windows,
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
  await publishRedState({
    redPackages: red,
    shard,
  },);
  if (red.length === 0) return;
  await publishRepeatCommands(outcomes,);
  throw new StepExitError(1,);
}

await runStep(runRustTestsStep,);
