#!/usr/bin/env node

/**
 The step of the browser tests check of `.github/workflows/push-checks.yml`: the packages the check chooser selected,
 this matrix leg's part of them built and their browser tests run.

 The work is `ci-push-checks-browser-tests-run.ts` beside this file. This entry reads the plan's `PACKAGES` list, the leg's
 `SHARD` and the time the leg may keep starting packages, `START_LIMIT_MINUTES`, which the workflow gives the step as
 environment variables; writes the state token the record step carries; and turns a red package into the step's status.

 @example
 ```bash
 PACKAGES='package/wc/app' node package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-changed.ts
 ```
 */

import { testBrowserSuites, } from './ci-push-checks-browser-tests-run.ts';
import { browserTestsShardFoldersOf, } from './ci-push-checks-browser-tests-shards.ts';
import { summaryLinesOf, } from './ci-push-checks-package-tests-run.ts';
import { packageTestsOutputLinesOf, } from './ci-push-checks-package-tests-step-outputs.ts';
import {
  parsePackageShard,
  shardTokenOf,
} from './ci-push-checks-per-package-shards.ts';
import { startDeadlineOf, } from './ci-push-checks-per-package-step.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs this leg's browser suites, writing the state its record step carries even when some package is red.

 @throws {@link StepExitError} With status 1 when a package is red

 @example
 ```ts
 await runBrowserTestsStep();
 ```
 */
async function runBrowserTestsStep(): Promise<void> {
  /**
   The moment the step started.
   */
  const startedAt = Date.now();
  /**
   The shard this matrix leg runs.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This leg's packages.
   */
  const folders = browserTestsShardFoldersOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  // The check chooser starts this job only for packages to run and never more legs than packages, so an empty leg means
  // the list was lost on the way. Passing it would record that nothing is red.
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no package for this shard, so no browser test would run; the plan step writes the list',
      status: 1,
    },);
  }
  say(`Building and running the browser tests of ${String(folders.length,)} package(s): ${folders.join(' ',)}`,);
  /**
   What became of each.
   */
  const outcomes = await testBrowserSuites({
    folders,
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

await runStep(runBrowserTestsStep,);
