#!/usr/bin/env node

/**
 The build step of `.github/workflows/npm-publish.yml`'s pack job: builds the chosen package through its `build` target, or says
 that it declares none, whose files then pack as they are.

 Reads `NPM_PACKAGE` (the package's folder under `package/`, such as `logger/core`). Run from the repository root.

 @example
 ```bash
 NPM_PACKAGE=logger/core node package/monorepo-task/core-exec/src/npm-publish-build.ts
 ```
 */

import {
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  chosenPackageFolderOf,
  declaresBuild,
  listedTargetsOf,
} from './npm-publish-chosen-package.ts';
import { PANTS_PROGRAM, } from './pants-task-invocation.ts';

/**
 Builds the chosen package when it declares how.

 @throws {@link StepExitError} With Pants' status when it cannot list the targets or the build fails

 @example
 ```ts
 await buildChosenPackage();
 ```
 */
async function buildChosenPackage(): Promise<void> {
  /**
   The package's folder.
   */
  const folder = await chosenPackageFolderOf(requiredEnvironment('NPM_PACKAGE',),);
  if (!declaresBuild({
    folder,
    targets: await listedTargetsOf([folder,],),
  },)) {
    say(`${folder} declares no build target, so its files are packed as they are.`,);
    return;
  }
  await runProgramOrEnd({
    file: PANTS_PROGRAM,
    args: [
      '--no-pantsd',
      'export-codegen',
      `//${folder}:build`,
    ],
    cwd: process.cwd(),
  },);
}

await runStep(buildChosenPackage,);
