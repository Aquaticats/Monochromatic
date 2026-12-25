#!/usr/bin/env node

/**
 The last step of a release's proof job, run however the job ended: removes the branch the job made to start the push
 checks on, when it made one, and ends that run first when the release was cancelled. It never stops a release: a branch
 it cannot remove is said, and holds no later release back, whose branch has another run and attempt in its name.

 Reads `RUNNER_TEMP`, where the proof step wrote down the branch, `RELEASE_COMMIT`, `GITHUB_REPOSITORY` and
 `JOB_STATUS`.

 @example
 ```bash
 RUNNER_TEMP=/tmp/runner RELEASE_COMMIT="$(git rev-parse HEAD)" GITHUB_REPOSITORY=owner/name JOB_STATUS=success \
   node package/monorepo-task/core-exec/src/product-release-proof-cleanup.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import { SelectionError, } from './ci-push-checks-error.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  madeBranchFileOf,
  removeProofRef,
} from './product-release-proof-start.ts';

/**
 The branch the proof step wrote down.

 @param path - the file it writes

 @returns the branch, or an empty string when the step wrote none

 @example
 ```ts
 await madeBranchAt('/runner/temp/release-proof-branch');
 ```
 */
async function madeBranchAt(path: string,): Promise<string> {
  try {
    /**
     The file's text.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return text.trim();
  }
  catch (error) {
    /**
     Whether the file is not there, which is a step that wrote no branch.
     */
    const unwritten = Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT');
    if (!unwritten)
      throw error;
    return '';
  }
}

await runStep(async function removeBranch(): Promise<void> {
  /**
   Where the proof step writes down a branch.
   */
  const madeBranchFile = madeBranchFileOf(requiredEnvironment('RUNNER_TEMP',),);
  /**
   The branch this attempt may have made.
   */
  const ref = await madeBranchAt(madeBranchFile,);
  if (ref === '') {
    say('This attempt made no branch.',);
    return;
  }
  try {
    await removeProofRef({
      runner: runProgram,
      repository: requiredEnvironment('GITHUB_REPOSITORY',),
      ref,
      commit: requiredEnvironment('RELEASE_COMMIT',),
      cancel: process.env
        .JOB_STATUS
        === 'cancelled',
      attempts: READ_ATTEMPTS,
    },);
  }
  catch (error) {
    if (!(error instanceof SelectionError))
      throw error;
    say(`::warning::The branch ${ref} stays: ${error.message}. It holds no later release back; remove it with git push origin --delete ${ref}.`,);
    return;
  }
  say(`The branch ${ref} is gone.`,);
},);
