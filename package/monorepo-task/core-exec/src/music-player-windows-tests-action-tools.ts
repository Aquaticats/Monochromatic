/**
 The nextest installation and cache-report steps of `.github/actions/music-player-windows-tests/action.yml`.

 @module
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

/**
 Installs cargo-nextest and verifies its archive's SHA-256 before unpacking it, the "Install cargo-nextest" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await installWindowsNextest();
 ```
 */
export async function installWindowsNextest(): Promise<void> {
  /**
   The CPU and OS part of the nextest archive name.
   */
  const nextestTarget = requiredEnvironment('NEXTEST_TARGET',);
  /**
   The SHA-256 the platform table records for that archive.
   */
  const nextestSha256 = requiredEnvironment('NEXTEST_SHA256',);
  /**
   The nextest version the desktop action passes in.
   */
  const nextestVersion = requiredEnvironment('NEXTEST_VERSION',);
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The archive file name.
   */
  const archive = `cargo-nextest-${nextestVersion}-${nextestTarget}.tar.gz`;
  /**
   Where nextest is unpacked and put on PATH.
   */
  const dest = `${runnerTemp}/nextest`;
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      dest,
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
      `${dest}/${archive}`,
      `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${nextestVersion}/${archive}`,
    ],
    cwd: process.cwd(),
  },);
  /**
   Status of the checksum check; the archive is not unpacked when it fails.
   */
  const checksum = await runProgram({
    file: 'sha256sum',
    args: ['--check',],
    input: `${nextestSha256}  ${dest}/${archive}\n`,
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
    cwd: dest,
  },);
  /**
   What `cygpath --windows` prints for the unpacked directory.
   */
  const windowsPathRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      dest,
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
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `PLAYER_NEXTEST_READY=${nextestSha256}\n`,
  },);
}

/**
 Reports the cached dependency state and sizes, the "Report the cache restore" step.

 @throws {@link StepExitError} When a required runner variable is absent

 @example
 ```ts
 await reportWindowsCacheRestore();
 ```
 */
export async function reportWindowsCacheRestore(): Promise<void> {
  /**
   The exact-hit value the cache restore step wrote.
   */
  const exact = requiredEnvironment('EXACT',);
  /**
   The matched key the cache restore step wrote.
   */
  const matched = requiredEnvironment('MATCHED',);
  /**
   The job's flavor, `gnu` for the MinGW target.
   */
  const flavor = requiredEnvironment('FLAVOR',);
  /**
   The job name the summary heading carries.
   */
  const jobName = requiredEnvironment('JOB_NAME',);
  /**
   The home folder the cargo caches sit under.
   */
  const home = requiredEnvironment('HOME',);
  /**
   The summary text for this cache, in the shell's three branches.
   */
  const result = exact === 'true'
    ? 'exact hit'
    : matched !== ''
      ? `restored from restore-key ${matched}`
      : 'miss';
  say(`cargo and target cache: ${result}`,);
  if (flavor === 'gnu') {
    /**
     The MSYS2 exact-hit value, `false` when empty or absent.
     */
    const msys2Exact = process.env
      .MSYS2_EXACT;
    say(`msys2 package cache exact hit: ${(msys2Exact === undefined) || (msys2Exact === '') ? 'false' : msys2Exact}`,);
  }
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `### ${jobName}\n- cargo and target cache: ${result}\n`,
  },);
  await runProgram({
    file: 'du',
    args: [
      '-sh',
      `${home}/.cargo/registry`,
      `${home}/.cargo/git`,
      'package/music-player/desktop-app/target',
    ],
    discardStderr: true,
    cwd: process.cwd(),
  },);
}
