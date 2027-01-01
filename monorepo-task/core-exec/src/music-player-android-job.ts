#!/usr/bin/env node

/**
 The step program for the `build-android` job of `.github/workflows/music-player-release.yml`, and for the
 `android-fresh-runner` job that repeats its steps: one subcommand per step the workflow shell rules moved out of YAML.
 It runs on the pinned Node the job's setup step installs.

 - `cache-key-parts`
 - `export-android-sdk`
 - `restore-release-key`
 - `create-throwaway-key`
 - `verify-and-package`
 - `trim-native-target`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-android-job.ts verify-and-package
 ```
 */

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import { verifyAndPackageApks, } from './music-player-android-job-apk.ts';
import {
  exportAndroidSdk,
  writeCacheKeyParts,
} from './music-player-android-job-lock.ts';
import {
  createThrowawayKey,
  restoreReleaseKey,
} from './music-player-android-job-signing.ts';
import { trimNativeTargetDirectory, } from './music-player-android-job-trim.ts';

/**
 The subcommands of this program, one per step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'cache-key-parts': writeCacheKeyParts,
  'export-android-sdk': exportAndroidSdk,
  'restore-release-key': restoreReleaseKey,
  'create-throwaway-key': createThrowawayKey,
  'verify-and-package': verifyAndPackageApks,
  'trim-native-target': trimNativeTargetDirectory,
};

await runStep(async function musicPlayerAndroidJob() {
  /**
   The step name the workflow passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined) {
    failWith({
      message: `::error::Unknown step "${name}". This program runs one of: ${Object.keys(STEPS,)
        .join(', ',)}.`,
      status: 1,
    },);
  }
  await work();
},);
