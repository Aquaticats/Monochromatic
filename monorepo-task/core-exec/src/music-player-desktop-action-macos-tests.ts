/**
 The step of `.github/actions/music-player-desktop/action.yml` that puts cargo-nextest on a macOS runner, so the test
 suite of the desktop app runs there before the release build.

 @module
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
} from './github-actions-step-support.ts';
import {
  downloadLockedNextestArchive,
  lockedNextestVersion,
} from './nextest-release-from-lock.ts';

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
   The nextest version the lock records.
   */
  const version = await lockedNextestVersion();
  /**
   Where nextest is unpacked, under the runner's temporary folder.
   */
  const destination = `${requiredEnvironment('RUNNER_TEMP',)}/nextest`;
  await downloadLockedNextestArchive({
    version,
    // One archive serves both Apple processors.
    target: 'universal-apple-darwin',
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
