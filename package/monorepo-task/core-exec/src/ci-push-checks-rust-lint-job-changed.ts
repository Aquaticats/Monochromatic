#!/usr/bin/env node

/**
 The Rust lint check of `.github/workflows/push-checks.yml`: this leg's crates of the plan's selection, each with its
 rustfmt check and its Clippy targets.

 It reads the plan's `PACKAGES` list, the matrix's `SHARD` value and `START_LIMIT_MINUTES`, writes the state token the
 record step carries even when a crate is red, and ends red when one is.

 @example
 ```bash
 PACKAGES='package/fs-id/core-rust' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-changed.ts
 ```
 */

import { encodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import {
  parsePackageShard,
  shardTokenOf,
} from './ci-push-checks-per-package-shards.ts';
import {
  lintCrates,
  summaryLinesOfLint,
  type CrateLintOutcome,
} from './ci-push-checks-rust-lint-job-run.ts';
import { rustLintShardFoldersOf, } from './ci-push-checks-rust-lint-shards.ts';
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
 The moment after which this leg starts no further crate.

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

await runStep(async function runRustLintStep(): Promise<void> {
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
  // The plan starts this job only for crates to lint and never more legs than crates, so an empty leg means the list was
  // lost on the way. Passing it would record that nothing is red.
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
  }
  if (red.length > 0) throw new StepExitError(1,);
},);
