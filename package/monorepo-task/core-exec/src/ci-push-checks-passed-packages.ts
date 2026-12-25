#!/usr/bin/env node

/**
 A step of `.github/workflows/pnpr-publish.yml`: says what the push checks passed of every package in the checked-out
 commit, the one published.

 Reads `GITHUB_REPOSITORY`, `CHECKS_RUN_ID`, `REBUILD_CHECK` and `RESULTS_FILE`, the file the results are written to. It
 reads the run through the Actions API and the files from the checkout, and fetches nothing.

 @example
 ```bash
 GITHUB_REPOSITORY=owner/name CHECKS_RUN_ID=1 RESULTS_FILE=/tmp/results.json node package/monorepo-task/core-exec/src/ci-push-checks-passed-packages.ts
 ```
 */

import { writeFile, } from 'node:fs/promises';

import { commitOf, } from './ci-push-checks-git.ts';
import {
  packagePushResultsOf,
  pushRunFor,
} from './ci-push-checks-passed-packages-read.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  failWith,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Writes what the push checks passed of the checked-out commit.

 @example
 ```ts
 await writePassedPackages();
 ```
 */
async function writePassedPackages(): Promise<void> {
  /**
   The run whose records decide.
   */
  const run = await pushRunFor({
    runner: runProgram,
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    runId: requiredEnvironment('CHECKS_RUN_ID',),
    commit: '',
    attempts: READ_ATTEMPTS,
  },);
  /**
   The commit checked out.
   */
  const head = await commitOf({
    runner: runProgram,
    revision: 'HEAD',
  },);
  /**
   Its name, or an empty string for a folder that holds no commit.
   */
  const tree = head.present ? head.value : '';
  if ((tree === '') || ((tree !== run.headSha) && (process.env
    .REBUILD_CHECK
    !== 'true'))) {
    failWith({
      message: `::error::This checkout stands at ${tree === '' ? 'no commit' : tree} and run ${String(run.id,)} tested ${run.headSha}. Check out the commit the run tested before this step.`,
      status: 1,
    },);
  }
  /**
   What the run says of every package.
   */
  const results = await packagePushResultsOf({
    runner: runProgram,
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    run,
    tree,
    attempts: READ_ATTEMPTS,
  },);
  await writeFile(
    requiredEnvironment('RESULTS_FILE',),
    `${JSON.stringify(results,)}\n`,
  );
  say(`Push checks run ${String(run.id,)}: ${String(results.filter(function passed(result,) {
    return result.verdict === 'passed';
  },)
    .length,)} of ${String(results.length,)} package folders of commit ${tree} passed.`,);
  for (const result of results) {
    if (result.verdict !== 'passed')
      say(`${result.verdict} ${result.folder}: ${result.reason}`,);
  }
}

await runStep(writePassedPackages,);
