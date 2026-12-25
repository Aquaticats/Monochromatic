#!/usr/bin/env node

/**
 The first step of `.github/workflows/pnpr-publish.yml`: says which commit of `main` is published and what its push checks
 passed there.

 Reads `GITHUB_REPOSITORY`, `CHECKS_RUN_ID` and `PUBLISH_COMMIT` (both may be empty), `REBUILD_CHECK` and `RESULTS_FILE`,
 the file the results are written to. A publish takes the commit the run ran at; a rebuild check, which uploads nothing,
 may name another to pack. The step's `commit` output is the commit the later steps check out.

 @example
 ```bash
 GITHUB_REPOSITORY=owner/name RESULTS_FILE=/tmp/results.json node package/monorepo-task/core-exec/src/ci-push-checks-passed-packages.ts
 ```
 */

import { writeFile, } from 'node:fs/promises';

import {
  packagePushResultsOf,
  pushRunFor,
} from './ci-push-checks-passed-packages-read.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Writes what the push checks passed at the commit to be published.

 @example
 ```ts
 await writePassedPackages();
 ```
 */
async function writePassedPackages(): Promise<void> {
  /**
   The commit named, or an empty string.
   */
  const named = process.env
    .PUBLISH_COMMIT
    ?? '';
  /**
   The run whose records decide.
   */
  const run = await pushRunFor({
    runner: runProgram,
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    runId: process.env
      .CHECKS_RUN_ID
      ?? '',
    commit: named,
    attempts: READ_ATTEMPTS,
  },);
  /**
   Whether nothing is uploaded, so another commit than the run's may be packed.
   */
  const rebuildCheck = process.env
    .REBUILD_CHECK
    === 'true';
  if ((named !== '') && (named !== run.headSha) && (!rebuildCheck)) {
    failWith({
      message: `::error::PUBLISH_COMMIT is ${named} and run ${String(run.id,)} tested ${run.headSha}. Only the commit a run tested is published; give the run of the commit, or leave one of the two empty.`,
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
    attempts: READ_ATTEMPTS,
  },);
  /**
   The commit the later steps check out.
   */
  const commit = named === '' ? run.headSha : named;
  await writeFile(
    requiredEnvironment('RESULTS_FILE',),
    `${JSON.stringify(results,)}\n`,
  );
  say(`Push checks run ${String(run.id,)} at ${run.headSha}: ${String(results.filter(function passed(result,) {
    return result.verdict === 'passed';
  },)
    .length,)} of ${String(results.length,)} package folders passed. Publishing commit ${commit}.`,);
  for (const result of results) {
    if (result.verdict !== 'passed')
      say(`${result.verdict} ${result.folder}: ${result.reason}`,);
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `commit=${commit}\n`,
  },);
}

await runStep(writePassedPackages,);
