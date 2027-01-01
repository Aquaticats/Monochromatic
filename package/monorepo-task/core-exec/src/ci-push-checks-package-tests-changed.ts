#!/usr/bin/env node

/**
 The step of the package tests check of `.github/workflows/push-checks.yml`: the packages the check chooser selected,
 this matrix leg's part of them built, type checked and tested.

 The work is `ci-push-checks-package-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, the leg's
 `SHARD`, its machine `GROUP` and the time the leg may keep starting packages, `START_LIMIT_MINUTES`, which the workflow
 gives the step as environment variables; writes the state token the record step carries; and turns a red package into
 the step's status.

 @example
 ```bash
 PACKAGES='package/or-throw/core' node package/monorepo-task/core-exec/src/ci-push-checks-package-tests-changed.ts
 ```
 */

import { packageTestLegGroupOf, } from './ci-push-checks-package-tests-machines.ts';
import { packageTestsShardWorksOf, } from './ci-push-checks-package-tests-shards.ts';
import { decodeTestFileSelections, } from './ci-push-checks-package-tests-file-selection-text.ts';
import type { PackageTestWork, } from './ci-push-checks-package-test-parts-of-packages.ts';
import { settleToolchain, } from './ci-push-checks-rust-tests-toolchain.ts';
import {
  summaryLinesOf,
  testPackages,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import { packageTestsOutputLinesOf, } from './ci-push-checks-package-tests-step-outputs.ts';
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
   The machine group this leg takes, `all` when the run did not split the selection.
   */
  const group = packageTestLegGroupOf({ text: process.env
    .GROUP
    ?? '', },);
  /**
   This leg's work items: each package whole or one part of it.
   */
  const worksBeforeSelection = packageTestsShardWorksOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
    group,
  },);
  /**
   The unit test file selection the plan narrowed, empty when every test file of each selected package runs.
   */
  const testFileSelections = await decodeTestFileSelections({ text: process.env
    .PACKAGE_TEST_FILES
    ?? '', },);
  /**
   Each work item with its package's narrowed unit test files, when one was selected.
   */
  const works: readonly PackageTestWork[] = worksBeforeSelection.map(function applySelection(work: PackageTestWork,): PackageTestWork {
    /**
     The selection of this package, when the plan narrowed its files.
     */
    const selection = testFileSelections.get(work.folder,);
    if ((selection === undefined) || selection.all) return selection === undefined ? work : {
      ...work,
      selection,
    };
    /**
     The selected files of this package.
     */
    const selected = new Set(selection.files
      .map(function fileOf(entry): string {
        return entry.file;
      },),);
    /**
     The work item's unit test files.
     */
    const workFiles = work.files;
    return {
      ...work,
      files: workFiles.filter(function isSelected(file: string,): boolean {
        return selected.has(file,);
      },),
      selection,
    };
  },);
  // The check chooser starts this job only for packages to test and never more legs than packages, so an empty leg
  // means the list was lost on the way. Passing it would record that nothing is red.
  if (works.length === 0) {
    failWith({
      message: '::error::PACKAGES names no package for this shard, so nothing would be checked; the plan step writes the list',
      status: 1,
    },);
  }
  /**
   The packages this leg touches, each once.
   */
  const folders = [...new Set(works.map(function folderOfWork(work,) {
    return work.folder;
  },),),];
  say(`Type checking and testing ${String(folders.length,)} package(s) in ${String(works.length,)} work item(s): ${
    works.map(function keyOfWork(work,) {
      return `${work.folder}#${String(work.partIndex,)}/${String(work.partCount,)}`;
    },)
      .join(' ',)
  }`,);
  // Pants hands a task no RUSTUP_TOOLCHAIN, so the locked toolchain a leg installed is made rustup's default, for the
  // crates its packages' tasks build. Cargo's build folder stays in the checkout, where those tasks look for programs.
  if ((process.env
    .RUSTUP_TOOLCHAIN
    ?? '') !== '') await settleToolchain({
      cwd: process.cwd(),
      buildsOutsideCheckout: false,
    },);
  /**
   What became of each.
   */
  const outcomes = await testPackages({
    folders,
    works,
    cwd: process.cwd(),
    deadline: startDeadlineOf(startedAt,),
  },);
  for (const line of summaryLinesOf({ outcomes, },)) say(line,);
  /**
   The packages that are red, which end the step red.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') !== '') await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `${packageTestsOutputLinesOf({
      outcomes,
      shardToken: shardTokenOf({ shard, },),
    },)
        .join('\n',)}\n`,
    },);
  if (red.length > 0) throw new StepExitError(1,);
}

await runStep(runPackageTestsStep,);
