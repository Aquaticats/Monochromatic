#!/usr/bin/env node

/**
 The "Free disk space on the runner" step of a release build: removes preinstalled software the job does not use, as
 root, and prints the disk use before and after, which shows how much room the build had. A folder the runner does not
 have is named and left out, so a machine without GitHub's preinstalled folders removes nothing for them.

 Each argument is one folder to remove; the workflow spells them literally. Imports only `node:` modules and sibling
 files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/free-runner-disk-space.ts /usr/local/lib/android /usr/share/dotnet
 ```
 */

import { stat, } from 'node:fs/promises';

import {
  failWith,
  runProgramOrEnd,
  runStep,
  say,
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
  /**
   What looking each named folder up left, so a folder this machine lacks is left out.
   */
  const presence = await Promise.allSettled(folders.map(function lookUp(folder: string,) {
    return stat(folder,);
  },),);
  /**
   The named folders this machine has, which are the ones it can remove.
   */
  const present = folders.filter(function presentOnThisMachine(
    _folder,
    at,
  ): boolean {
    /**
     What looking this folder up left.
     */
    const outcome = presence[at];
    return (outcome !== undefined) && (outcome.status === 'fulfilled');
  },);
  for (const folder of folders) {
    if (!present.includes(folder,)) say(`free-runner-disk-space: ${folder} is not on this machine, so it is left alone.`,);
  }
  if (present.length === 0) {
    say('free-runner-disk-space: none of the named folders is on this machine, so nothing is removed.',);
  }
  else {
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'rm',
        '--recursive',
        '--force',
        ...present,
      ],
      cwd: process.cwd(),
    },);
  }
  await printDiskUse();
},);
