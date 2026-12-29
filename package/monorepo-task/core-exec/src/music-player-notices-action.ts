#!/usr/bin/env node

/**
 The step program for `.github/actions/music-player-notices/action.yml`: one subcommand per shell step that the workflow
 shell rules moved out of YAML. It runs on the pinned Node the action's setup step installs.

 - `install-toolchain`: installs the Rust toolchain, verifies and unpacks the locked cargo-binstall archive, then installs
   the locked cargo-about.
 - `write-notices`: runs the desktop notices task and stages the notices file under `dist/`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-notices-action.ts install-toolchain
 ```
 */

import { delimiter, } from 'node:path';

import { runCargoBinstall, } from './cargo-binstall-run.ts';
import {
  appendToRunnerFile,
  jsonAt,
  rawJsonText,
  readJsonFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  validCargoBinstallUrl,
  validRustVersionPin,
} from './music-player-release-action-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { requireNoticesToNameTheCompiler, } from './require-notices-to-name-the-compiler.ts';
import { makeToolchainTheDefaultOfARunner, } from './rustup-default-toolchain-of-a-runner.ts';

//region The two converted steps

/**
 Installs the locked Rust toolchain and cargo-about, checking the binstall archive's SHA-256 before unpacking it and
 running the installer through the shared `cargo-binstall` retry runner.

 @throws {@link StepExitError} With the failing command's status or 1 for a lock value the step refuses

 @example
 ```ts
 await installLockedRustTools();
 ```
 */
async function installLockedRustTools(): Promise<void> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   The parsed lock file.
   */
  const lock = await readJsonFile('chromapm.lock.json',);
  /**
   The Rust version row the lock records.
   */
  const toolchain = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'rust',
      'version',
    ],
  },),);
  if (!validRustVersionPin(toolchain,)) {
    say(`::error::Unexpected Rust version in chromapm.lock.json: '${toolchain}'`,);
    throw new StepExitError(1,);
  }
  /**
   The cargo-binstall archive URL the lock records.
   */
  const binstallUrl = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'cargo-binstall',
      'artifacts',
      'linux-x64',
      'url',
    ],
  },),);
  /**
   The SHA-256 the lock records for that archive.
   */
  const binstallSha256 = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'cargo-binstall',
      'artifacts',
      'linux-x64',
      'sha256',
    ],
  },),);
  /**
   The cargo-about version the lock records.
   */
  const about = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'cargo:cargo-about',
      'version',
    ],
  },),);
  if (!validCargoBinstallUrl(binstallUrl,)) {
    say(`::error::Unexpected cargo-binstall archive in chromapm.lock.json: '${binstallUrl}'`,);
    throw new StepExitError(1,);
  }
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  await runProgramOrEnd({
    file: 'rustup',
    args: [
      'toolchain',
      'install',
      toolchain,
      '--profile',
      'minimal',
      '--no-self-update',
    ],
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `RUSTUP_TOOLCHAIN=${toolchain}\n`,
  },);
  await makeToolchainTheDefaultOfARunner({
    toolchain,
    cwd: process.cwd(),
  },);
  /**
   Where cargo-binstall is unpacked.
   */
  const binstallDir = `${runnerTemp}/binstall`;
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      binstallDir,
    ],
    cwd: process.cwd(),
  },);
  /**
   The downloaded archive whose SHA-256 is checked before unpacking.
   */
  const archive = `${runnerTemp}/binstall.tgz`;
  await runProgramOrEnd({
    file: 'curl',
    args: [
      '--silent',
      '--show-error',
      '--fail',
      '--location',
      ...curlDownloadRetryFlags(),
      '--output',
      archive,
      binstallUrl,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sha256sum',
    args: [
      '--check',
      '--strict',
    ],
    input: `${binstallSha256}  ${archive}\n`,
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      binstallDir,
    ],
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${binstallDir}\n`,
  },);
  /**
   The step's PATH with the unpacked binstall directory first, as the `export PATH` does.
   */
  const path = `${binstallDir}${delimiter}${process.env
    .PATH
    ?? ''}`;
  await runCargoBinstall({
    file: 'cargo',
    args: [
      'binstall',
      '--no-confirm',
      '--version',
      about,
      'cargo-about',
    ],
    cwd: process.cwd(),
    env: { PATH: path, },
  },);
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      'about',
      '--version',
    ],
    cwd: process.cwd(),
    env: { PATH: path, },
  },);
}

/**
 Runs the desktop notices task and copies its file into `dist/` under the release name, the "Write the desktop license
 notices" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await writeDesktopNotices();
 ```
 */
async function writeDesktopNotices(): Promise<void> {
  await runProgramOrEnd({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: '//package/music-player/desktop-app:notices', },),
    cwd: process.cwd(),
  },);
  await requireNoticesToNameTheCompiler({
    notices: 'package/music-player/desktop-app/target/THIRD-PARTY-LICENSES.txt',
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      'dist',
    ],
    cwd: process.cwd(),
  },);
  /**
   The product version the staged file name carries.
   */
  const version = requiredEnvironment('VERSION',);
  await runProgramOrEnd({
    file: 'cp',
    args: [
      'package/music-player/desktop-app/target/THIRD-PARTY-LICENSES.txt',
      `dist/music-player-${version}-desktop-third-party-licenses.txt`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-la',
      'dist',
    ],
    cwd: process.cwd(),
  },);
}

//endregion The two converted steps

/**
 The subcommands of this program, one per converted step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'install-toolchain': installLockedRustTools,
  'write-notices': writeDesktopNotices,
};

await runStep(async function musicPlayerNoticesAction() {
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
