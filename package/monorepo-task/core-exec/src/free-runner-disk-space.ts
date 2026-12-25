#!/usr/bin/env node

/**
 The "Free disk space on the runner" step of a release build: removes preinstalled software the job does not use, as
 root, and prints the disk use before and after, which shows how much room the build had.

 Each argument is one folder to remove; the workflow spells them literally. Imports only `node:` modules and sibling
 files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/free-runner-disk-space.ts /usr/local/lib/android /usr/share/dotnet
 ```
 */

import {
  failWith,
  runProgramOrEnd,
  runStep,
} from './github-actions-step-support.ts';

/**
 Prints the use of the root filesystem.

 @throws {@link StepExitError} With `df`'s status when it fails

 @example
 ```ts
 await printDiskUse();
 ```
 */
async function printDiskUse(): Promise<void> {
  await runProgramOrEnd({
    file: 'df',
    args: [
      '--human-readable',
      '/',
    ],
    cwd: process.cwd(),
  },);
}

await runStep(async function freeRunnerDiskSpace(): Promise<void> {
  /**
   The folders the workflow names.
   */
  const folders = process.argv
    .slice(2,);
  if (folders.length === 0) {
    failWith({
      message: '::error::No folder to remove was named. Pass each folder the job does not need as an argument of this step.',
      status: 1,
    },);
  }
  await printDiskUse();
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'rm',
      '--recursive',
      '--force',
      ...folders,
    ],
    cwd: process.cwd(),
  },);
  await printDiskUse();
},);
