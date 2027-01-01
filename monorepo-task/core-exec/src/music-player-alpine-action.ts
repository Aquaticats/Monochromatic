#!/usr/bin/env node

/**
 The step program for `.github/actions/music-player-alpine/action.yml`: one subcommand per shell step that the workflow
 shell rules moved out of YAML. It runs on the runner's own Node with no workspace dependency installed.

 Each subcommand reproduces the step's commands, arguments, order and failure status. The step passes its name as the first
 argument:

 - `build-images`
 - `check-toolchain`
 - `read-toolchain`
 - `show-cache`
 - `unit-tests`
 - `build-app`
 - `build-nested`
 - `stage-binaries`
 - `trim-caches`
 - `smoke-test`
 - `build-release`
 - `smoke-runtime`
 - `package`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-alpine-action.ts build-images
 ```
 */

import {
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  buildAlpineApp,
  buildAlpineNestedCompositor,
  runAlpineUnitTests,
  stageAlpineSmokeBinaries,
  trimAlpineCaches,
} from './music-player-alpine-action-build.ts';
import {
  buildAlpineImages,
  checkAlpineToolchainHost,
  readAlpineToolchainKey,
  showAlpineCacheRestored,
} from './music-player-alpine-action-images.ts';
import { packageAlpineTarball, } from './music-player-alpine-action-package.ts';
import {
  buildAlpineReleaseBinary,
  runAlpineSmokeTest,
  smokeTestAlpineRuntimeBinary,
} from './music-player-alpine-action-smoke.ts';

/**
 The subcommands of this program, one per converted step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'build-images': buildAlpineImages,
  'check-toolchain': checkAlpineToolchainHost,
  'read-toolchain': readAlpineToolchainKey,
  'show-cache': showAlpineCacheRestored,
  'unit-tests': runAlpineUnitTests,
  'build-app': buildAlpineApp,
  'build-nested': buildAlpineNestedCompositor,
  'stage-binaries': stageAlpineSmokeBinaries,
  'trim-caches': trimAlpineCaches,
  'smoke-test': runAlpineSmokeTest,
  'build-release': buildAlpineReleaseBinary,
  'smoke-runtime': smokeTestAlpineRuntimeBinary,
  'package': packageAlpineTarball,
};

await runStep(async function musicPlayerAlpineAction() {
  /**
   The step name the action passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined)
    throw new StepExitError(1,);
  await work();
},);
