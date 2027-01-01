#!/usr/bin/env node

/**
 The step of `.github/actions/release-rust-tests/action.yml` that runs every speed task of the released product's crates,
 one crate after another and one task after another through `speedTasksRedReasonOf`, the same function the crate
 publish workflow's speed step calls.

 Reads `PACKAGES` as the selection step writes it: space-separated crate folders. A red speed task ends the step red, so
 the tests job fails and nothing of the release is attested, tagged or published. A release none of whose crates has a
 speed task is not held back; the step says that nothing was timed.

 @example
 ```bash
 PACKAGES='package/a/cli package/b/core-rust' node package/monorepo-task/core-exec/src/product-release-speed-tasks.ts
 ```
 */

import {
  speedTasksOf,
  speedTasksRedReasonOf,
} from './crate-publish-speed-tasks.ts';
import {
  failWith,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

await runStep(async function productReleaseSpeedTasks(): Promise<void> {
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   The crates the released product is built from.
   */
  const folders = requiredEnvironment('PACKAGES',)
    .split(' ',)
    .filter(function isFolder(folder: string,): boolean {
      return folder !== '';
    },);
  if (folders.length === 0) {
    failWith({
      message: '::error::PACKAGES names no crate of the release, so no speed task would run; the selection step writes the list.',
      status: 1,
    },);
  }
  /**
   The speed tasks of all the release's crates.
   */
  const tasks = (await Promise.all(folders.map(async function tasksOf(folder: string,) {
    return await speedTasksOf({
      folder,
      cwd,
    },);
  },),)).flat();
  if (tasks.length === 0) {
    say(`::warning::None of the release's crates has a speed task, so nothing of this release was timed: ${folders.join(' ',)}`,);
    return;
  }
  /* oxlint-disable eslint/no-await-in-loop -- the crates' speed tasks run one after another so no two heavy steps share the machine. */
  for (const folder of folders) {
    /**
     The red speed task and why, or an empty text.
     */
    const reason = await speedTasksRedReasonOf({
      folder,
      cwd,
    },);
    if (reason !== '') {
      sayOnStandardError(`::error::${reason}, so the release is not published.`,);
      throw new StepExitError(1,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  say('Every speed task of the release\'s crates passed.',);
},);
