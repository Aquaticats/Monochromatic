#!/usr/bin/env node

/**
 The step program that updates only Ubuntu's own package lists before a workflow step installs Ubuntu packages.

 Every workflow step that installs Ubuntu packages runs this program in the place of `sudo apt-get update`, so the
 options that stop APT from reading the runner image's other vendors' lists live in one place,
 `apt-get-update-arguments-for-ubuntu-package-lists.ts`. Imports only `node:` modules and sibling files that do, because
 a job runs it on the runner's Node before any dependency is installed. It changes the runner, so it is for a hosted
 runner, which is thrown away after the job.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts
 ```
 */

import {
  aptGetUpdateArgumentsForUbuntuPackageLists,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  runProgramOrEnd,
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs `sudo apt-get update` with the options that ask only Ubuntu's own package lists.

 @throws {@link StepExitError} With `sudo`'s status when `apt-get update` fails
 */
async function updateUbuntuPackageLists(): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      ...aptGetUpdateArgumentsForUbuntuPackageLists(),
    ],
    cwd: process.cwd(),
  },);
}

await runStep(updateUbuntuPackageLists,);
