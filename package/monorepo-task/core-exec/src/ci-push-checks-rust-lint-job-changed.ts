#!/usr/bin/env node

/**
 The Rust lint check of `.github/workflows/push-checks.yml`: this leg's crates of the plan's selection, each with its
 rustfmt check and its Clippy targets, and Clippy again for each other system it has its own code for.

 It reads the plan's `PACKAGES` list, the matrix's `SHARD` value and `START_LIMIT_MINUTES`, writes the state token the
 record step carries even when a crate is red, and ends red when one is.

 @example
 ```bash
 PACKAGES='package/fs-id/core-rust' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-changed.ts
 ```
 */

import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  publishRedState,
  startDeadlineOf,
} from './ci-push-checks-per-package-step.ts';
import {
  lintCrates,
  summaryLinesOfLint,
  type CrateLintOutcome,
} from './ci-push-checks-rust-lint-job-run.ts';
import { rustLintShardFoldersOf, } from './ci-push-checks-rust-lint-shards.ts';
import { tookOverTheRentedRun, } from './ci-rented-run-taken-over.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

await runStep(async function runRustLintStep(): Promise<void> {
  if (await tookOverTheRentedRun('The Rust lint check',)) return;
  /**
   The moment the step started.
   */
  const startedAt = Date.now();
  /**
   The shard this matrix leg lints.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This leg's crates.
   */
  const folders = rustLintShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The check chooser starts this job only for crates to lint and never more legs than crates, so an empty leg means
  // the list was lost on the way. Passing it would record that nothing is red.
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no crate for this shard, so nothing would be linted; the plan step writes the list',
      status: 1,
    },);
  }
  say(`Linting ${String(folders.length,)} crate(s): ${folders.join(' ',)}`,);
  /**
   What became of each.
   */
  const outcomes = await lintCrates({
    folders,
    cwd: process.cwd(),
    deadline: startDeadlineOf(startedAt,),
  },);
  for (const line of summaryLinesOfLint({ outcomes, },)) say(line,);
  /**
   The crates the next push must lint again.
   */
  const red = outcomes.filter(function isRed(outcome: CrateLintOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function folderOfOutcome(outcome: CrateLintOutcome,): string {
      return outcome.folder;
    },);
  await publishRedState({
    redPackages: red,
    shard,
  },);
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') !== '') {
    // The job's last step prints these beside the check's name, one command for each task that did not pass.
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `repeat=${JSON.stringify(outcomes.flatMap(function commandsOf(outcome: CrateLintOutcome,): readonly string[] {
        return [
          ...outcome.failedTasks
            .map(function commandOfTask(task: string,): string {
              return pantsCommandLineOf({ task, },);
            },),
          ...outcome.failedCommands,
        ];
      },),)}\n`,
    },);
  }
  if (red.length > 0) throw new StepExitError(1,);
},);
