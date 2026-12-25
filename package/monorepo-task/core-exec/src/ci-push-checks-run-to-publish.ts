#!/usr/bin/env node

/**
 The first step of `.github/workflows/pnpr-publish.yml`: says which push checks run decides a publish and which commit is
 published, so the job can check that commit out. It reads the Actions API only; nothing is fetched.

 Reads `GITHUB_REPOSITORY`, `CHECKS_RUN_ID` and `PUBLISH_COMMIT` (both may be empty) and `REBUILD_CHECK`. A publish takes
 the commit the run ran at; a rebuild check, which uploads nothing, may name another to pack. Writes the step's `run` and
 `commit` outputs.

 @example
 ```bash
 GITHUB_REPOSITORY=owner/name node package/monorepo-task/core-exec/src/ci-push-checks-run-to-publish.ts
 ```
 */

import { pushRunFor, } from './ci-push-checks-passed-packages-read.ts';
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
 Writes which run decides the publish and which commit it publishes.

 @example
 ```ts
 await writeRunToPublish();
 ```
 */
async function writeRunToPublish(): Promise<void> {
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
  if ((named !== '') && (named !== run.headSha)
    && (process.env
      .REBUILD_CHECK
      !== 'true')) {
    failWith({
      message: `::error::PUBLISH_COMMIT is ${named} and run ${String(run.id,)} tested ${run.headSha}. Only the commit a run tested is published; give the run of the commit, or leave one of the two empty.`,
      status: 1,
    },);
  }
  /**
   The commit the later steps check out.
   */
  const commit = named === '' ? run.headSha : named;
  say(`Push checks run ${String(run.id,)}, which tested ${run.headSha}, decides what commit ${commit} publishes.`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `run=${String(run.id,)}\ncommit=${commit}\n`,
  },);
}

await runStep(writeRunToPublish,);
