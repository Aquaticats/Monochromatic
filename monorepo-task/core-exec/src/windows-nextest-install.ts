/**
 Installing cargo-nextest on a Windows runner at the version `chromapm.lock.json` records, from its release archive, whose
 SHA-256 is checked against the checksum file the release publishes beside it before it is unpacked.

 The repository's own tool setup publishes programs for Linux runners alone, because `chromapm.lock.json` records no
 Windows archive, so a Windows job downloads nextest through `nextest-release-from-lock.ts`. The programs it starts
 (`mkdir`, `curl`, `sha256sum`, `tar` and `cygpath`) are the ones of Git for Windows, so the step that calls it runs under
 `shell: bash`.

 Imports only `node:` modules and sibling files that do, because a job runs it with the runner's own Node.

 @module
 */

import {
  appendToRunnerFile,
  failWith,
  runProgram,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  downloadLockedNextestArchive,
  lockedNextestVersion,
} from './nextest-release-from-lock.ts';

//region The runner's target

/**
 The CPU part of a release archive's name, by what Node calls the runner's processor.
 */
const TARGET_OF_ARCHITECTURE: ReadonlyMap<string, string> = new Map([
  [
    'x64',
    'x86_64-pc-windows-msvc',
  ],
  [
    'arm64',
    'aarch64-pc-windows-msvc',
  ],
],);

//endregion The runner's target

//region Installing

/**
 Installs the locked cargo-nextest on a Windows runner, verifies its archive's SHA-256 against the release's checksum
 file before unpacking it, and puts the unpacked folder on `PATH` for the later steps of the job.

 @param runnerTemp - The runner's temporary folder

 @returns the version and target whose archive was installed

 @throws {@link StepExitError} With status 1 when the lock records no version or the runner's processor has no archive,
 or with the failing download's or check's status

 @example
 ```ts
 await installLockedNextestOnWindows({ runnerTemp: requiredEnvironment('RUNNER_TEMP') });
 ```
 */
export async function installLockedNextestOnWindows({
  runnerTemp,
}: {
  readonly runnerTemp: string;
},): Promise<{
  readonly version: string;
  readonly target: string;
}> {
  /**
   The version the lock records.
   */
  const version = await lockedNextestVersion();
  /**
   The release archive's CPU part for this runner.
   */
  const target = TARGET_OF_ARCHITECTURE.get(process.arch,);
  if (target === undefined) {
    failWith({
      message: `::error::This step installs cargo-nextest on x64 and arm64 Windows runners, and this one is ${process.arch}.`,
      status: 1,
    },);
  }
  /**
   Where nextest is unpacked and put on PATH.
   */
  const destination = `${runnerTemp}/nextest`;
  await downloadLockedNextestArchive({
    version,
    target,
    destination,
    checksumProgram: 'sha256sum',
    checksumArguments: ['--check',],
  },);
  /**
   What `cygpath --windows` prints for the unpacked directory.
   */
  const windowsPathRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      destination,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (windowsPathRun.status !== 0)
    throw new StepExitError(windowsPathRun.status,);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${withoutTrailingLineBreaks(windowsPathRun.stdout,)}\n`,
  },);
  return {
    version,
    target,
  };
}

//endregion Installing
