/**
 The step of `.github/actions/music-player-desktop/action.yml` that puts cargo-nextest on a macOS runner, so the test
 suite of the desktop app runs there before the release build.

 @module
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  StepExitError,
} from './github-actions-step-support.ts';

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
  /**
   One archive serves both Apple processors.
   */
  const archive = `cargo-nextest-${version}-universal-apple-darwin.tar.gz`;
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      destination,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'curl',
    args: [
      '--proto',
      '=https',
      '--tlsv1.2',
      '--location',
      '--silent',
      '--show-error',
      '--fail',
      '--output',
      `${destination}/${archive}`,
      `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/${archive}`,
    ],
    cwd: process.cwd(),
  },);
  /**
   Status of the checksum check; macOS ships `shasum`.
   */
  const checksum = await runProgram({
    file: 'shasum',
    args: [
      '--algorithm',
      '256',
      '--check',
    ],
    input: `${sha256}  ${destination}/${archive}\n`,
    cwd: process.cwd(),
  },);
  if (checksum.status !== 0)
    throw new StepExitError(checksum.status,);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
    ],
    cwd: destination,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${destination}\n`,
  },);
}
