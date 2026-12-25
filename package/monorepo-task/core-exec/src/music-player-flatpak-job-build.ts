/**
 The "Build the Flatpak" and "Package (Flatpak)" steps of the Flatpak job.

 @module
 */

import {
  copyFile,
  mkdir,
  stat,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import {
  BUILD_INSTALLATION,
  BUILD_SCRIPT,
  BUILT_BUNDLE,
  noticesPathOf,
  WORK_FOLDER,
} from './music-player-flatpak-job-manifest.ts';
import { FLATPAK_RELEASE_FILE, } from './music-player-release-platforms.ts';

/**
 Builds the Flatpak of the checked-out commit with the shared desktop notices, keeping the module's build folder for the
 tests, then says what it took of the runner's disk.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildFlatpak();
 ```
 */
export async function buildFlatpak(): Promise<void> {
  await runProgramOrEnd({
    file: process.execPath,
    args: [
      BUILD_SCRIPT,
      '--notices',
      noticesPathOf(requiredEnvironment('VERSION',),),
      '--keep-build-dirs',
    ],
    cwd: process.cwd(),
  },);
  // What the job downloaded and what is left of the disk, for the job's time and size record.
  await runProgramOrEnd({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      BUILD_INSTALLATION,
      `${WORK_FOLDER}/state/downloads`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'df',
    args: [
      '--human-readable',
      '.',
    ],
    cwd: process.cwd(),
  },);
}

/**
 Puts the single file where the upload and the attestation read it, and names it as the step's `asset` output.

 @throws {@link Error} When the build left no such file

 @example
 ```ts
 await packageFlatpak();
 ```
 */
export async function packageFlatpak(): Promise<void> {
  /**
   Where the release jobs collect files from, as every build job's `dist/`.
   */
  const asset = `dist/${FLATPAK_RELEASE_FILE}`;
  await mkdir(
    dirname(asset,),
    { recursive: true, },
  );
  await copyFile(
    BUILT_BUNDLE,
    asset,
  );
  say(`${asset}: ${String((await stat(asset,)).size,)} bytes`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `asset=${asset}\n`,
  },);
}
