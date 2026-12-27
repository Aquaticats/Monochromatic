/**
 The step of `.github/actions/music-player-desktop/action.yml` that puts cargo-nextest on a macOS runner, so the test
 suite of the desktop app runs there before the release build.

 @module
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
} from './github-actions-step-support.ts';
import { testAppPathPackages, } from './music-player-app-packages-tests.ts';
import { downloadNextestArchive, } from './music-player-nextest-download.ts';

/**
 Downloads the cargo-nextest archive for macOS, checks its SHA-256, unpacks it and puts it on the job's PATH.
 The archive is not unpacked when the check fails.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await installMacOsNextest();
 ```
 */
export async function installMacOsNextest(): Promise<void> {
  /**
   The nextest version the desktop action passes in.
   */
  const version = requiredEnvironment('NEXTEST_VERSION',);
  /**
   The SHA-256 the desktop action records for the archive.
   */
  const sha256 = requiredEnvironment('NEXTEST_SHA256',);
  /**
   Where nextest is unpacked, under the runner's temporary folder.
   */
  const destination = `${requiredEnvironment('RUNNER_TEMP',)}/nextest`;
  await downloadNextestArchive({
    version,
    // One archive serves both Apple processors.
    archive: `cargo-nextest-${version}-universal-apple-darwin.tar.gz`,
    sha256,
    destination,
    // macOS ships `shasum`.
    checksumProgram: 'shasum',
    checksumArguments: [
      '--algorithm',
      '256',
      '--check',
    ],
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${destination}\n`,
  },);
}

/**
 Runs cargo-nextest for every package the desktop app is built from on macOS, one after another in the app's target
 directory, and fails at the end naming every package that failed.

 @throws {@link StepExitError} With status 1 when any package failed

 @example
 ```ts
 await testMacOsAppPackages();
 ```
 */
export async function testMacOsAppPackages(): Promise<void> {
  await testAppPathPackages();
}
