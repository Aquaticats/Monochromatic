#!/usr/bin/env node

/**
 The step program for the `build-flatpak` job of `.github/workflows/music-player-release.yml`: one subcommand per step.
 It runs on the pinned Node the job's setup step installs.

 - `build`
 - `test`
 - `start-bundle`
 - `package`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-flatpak-job.ts start-bundle
 ```
 */

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import {
  buildFlatpak,
  packageFlatpak,
} from './music-player-flatpak-job-build.ts';
import { startBuiltBundle, } from './music-player-flatpak-job-start.ts';
import { testInsideRuntime, } from './music-player-flatpak-job-tests.ts';

/**
 The subcommands of this program, one per step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  build: buildFlatpak,
  test: testInsideRuntime,
  'start-bundle': startBuiltBundle,
  package: packageFlatpak,
};

await runStep(async function musicPlayerFlatpakJob() {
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
