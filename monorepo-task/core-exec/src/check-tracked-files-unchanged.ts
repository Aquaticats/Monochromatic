#!/usr/bin/env node

/**
 The "Check that the build left the tracked files unchanged" step of a release build: a dependency change the build made
 on its own would be a program nobody reviewed, so the lock files must be exactly the committed ones and no tracked file
 may differ.

 The arguments are the files whose difference is printed when they changed, lock files first of all. Imports only
 `node:` modules and sibling files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/check-tracked-files-unchanged.ts package/ide/app/Cargo.lock
 ```
 */

import {
  failWith,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

await runStep(async function checkTrackedFilesUnchanged(): Promise<void> {
  /**
   The files whose difference is shown.
   */
  const files = process.argv
    .slice(2,);
  if (files.length === 0) {
    failWith({
      message: '::error::No file was named. Pass the lock files the build must leave as committed as arguments of this step.',
      status: 1,
    },);
  }
  await runProgramOrEnd({
    file: 'git',
    args: [
      'diff',
      '--exit-code',
      '--',
      ...files,
    ],
    cwd: process.cwd(),
  },);
  /**
   Every tracked file that differs from the commit, the index included.
   */
  const listed = await runProgram({
    file: 'git',
    args: [
      'status',
      '--porcelain',
      '--untracked-files=no',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (listed.status !== 0)
    throw new StepExitError(listed.status,);
  /**
   The listing without its last line break.
   */
  const changed = withoutTrailingLineBreaks(listed.stdout,);
  if (changed !== '') {
    say('::error::The build changed tracked files:',);
    say(changed,);
    throw new StepExitError(1,);
  }
},);
