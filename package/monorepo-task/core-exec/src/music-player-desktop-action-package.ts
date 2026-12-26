/**
 The Linux and Windows packaging steps of `.github/actions/music-player-desktop/action.yml`.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { LINUX_INSTALL_TEXT, } from './music-player-desktop-action-install-text.ts';
import { buildAndSmokeTestWindowsSetup, } from './music-player-desktop-action-windows-setup.ts';
import { runTwoProgramPipelineOrEnd, } from './music-player-release-action-support.ts';

//region One staging operation

/**
 Runs one command and ends the step with its status when it fails.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'mkdir', args: ['-p', 'dist',], },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
  }: {
    readonly file: string;
    readonly args: readonly string[];
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd: process.cwd(),
  },);
}

/**
 Copies one staged file to its destination.

 @param source - File to copy

 @param destination - Destination path

 @throws {@link StepExitError} With `cp`'s status

 @example
 ```ts
 await copyOrEnd({ source: 'LICENSE', destination: 'dist/LICENSE', },);
 ```
 */
async function copyOrEnd(
  {
    source,
    destination,
  }: {
    readonly source: string;
    readonly destination: string;
  },
): Promise<void> {
  await programOrEnd({
    file: 'cp',
    args: [
      source,
      destination,
    ],
  },);
}

/**
 Appends `asset=...` to `GITHUB_OUTPUT`.

 @param asset - The archive or executable path to publish

 @throws {@link StepExitError} When `GITHUB_OUTPUT` is not set

 @example
 ```ts
 await publishAsset('dist/a.tar.gz',);
 ```
 */
async function publishAsset(asset: string,): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `asset=${asset}\n`,
  },);
}

/**
 Appends several assets to `GITHUB_OUTPUT` with GitHub's multiline syntax, so one upload step reads every file.

 @param assets - Paths of the files to publish

 @throws {@link StepExitError} When `GITHUB_OUTPUT` is not set

 @example
 ```ts
 await publishAssets(['dist/a.exe', 'dist/a-setup.exe',]);
 ```
 */
async function publishAssets(assets: readonly string[],): Promise<void> {
  /**
   The delimiter GitHub's multiline output syntax requires; it must not occur in the paths.
   */
  const delimiter = '__MUSIC_PLAYER_ASSETS__';
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `asset<<${delimiter}\n${assets.join('\n',)}\n${delimiter}\n`,
  },);
}

/**
 Reads the commit epoch the archive timestamps carry.

 @returns The output of `git log -1 --format=%ct` without trailing newlines

 @throws {@link StepExitError} With git's status when git failed

 @example
 ```ts
 const epoch = await commitEpoch();
 ```
 */
async function commitEpoch(): Promise<string> {
  /**
   What git printed.
   */
  const result = await runProgram({
    file: 'git',
    args: [
      'log',
      '-1',
      '--format=%ct',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (result.status !== 0)
    throw new StepExitError(result.status,);
  return withoutTrailingLineBreaks(result.stdout,);
}

//endregion One staging operation

/**
 Packages the Linux release tarball, the "Package (Linux tarball)" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await packageLinuxTarball();
 ```
 */
export async function packageLinuxTarball(): Promise<void> {
  /**
   The desktop package folder, relative to the repository root.
   */
  const app = 'package/music-player/desktop-app';
  /**
   The product version every staged name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The CPU architecture spelling of the archive name.
   */
  const arch = requiredEnvironment('ARCH',);
  /**
   The target triple whose release binary is staged.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The archive's top folder name, without `.tar.gz`.
   */
  const stageName = `music-player-${version}-linux-${arch}`;
  /**
   The staging folder, relative to the repository root.
   */
  const stage = `dist/${stageName}`;
  await programOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      `${stage}/bin`,
      `${stage}/share/applications`,
      `${stage}/share/dbus-1/services`,
      `${stage}/share/icons/hicolor/scalable/apps`,
    ],
  },);
  await copyOrEnd({
    source: `${app}/target/${target}/release/music-player`,
    destination: `${stage}/bin/`,
  },);
  await copyOrEnd({
    source: `${app}/share/applications/monochromatic.music-player.desktop`,
    destination: `${stage}/share/applications/`,
  },);
  await copyOrEnd({
    source: `${app}/share/dbus-1/services/monochromatic.music-player.service`,
    destination: `${stage}/share/dbus-1/services/`,
  },);
  await copyOrEnd({
    source: `${app}/asset/icon.svg`,
    destination: `${stage}/share/icons/hicolor/scalable/apps/music-player.svg`,
  },);
  await copyOrEnd({
    source: 'LICENSE',
    destination: `${stage}/LICENSE`,
  },);
  await copyOrEnd({
    source: `notices/music-player-${version}-desktop-third-party-licenses.txt`,
    destination: `${stage}/THIRD-PARTY-LICENSES.txt`,
  },);
  await writeFile(
    `${stage}/INSTALL.txt`,
    LINUX_INSTALL_TEXT,
    'utf8',
  );
  /**
   The archive name under `dist/`.
   */
  const asset = `${stageName}.tar.gz`;
  /**
   The commit epoch the archive timestamps carry.
   */
  const epoch = await commitEpoch();
  await runTwoProgramPipelineOrEnd({
    first: {
      file: 'tar',
      args: [
        '--sort=name',
        '--owner=0',
        '--group=0',
        '--numeric-owner',
        `--mtime=@${epoch}`,
        '--create',
        '--file',
        '-',
        '--directory',
        'dist',
        stageName,
      ],
    },
    second: {
      file: 'gzip',
      args: [
        '--no-name',
        '--best',
      ],
    },
    outputFile: `dist/${asset}`,
    cwd: process.cwd(),
  },);
  await publishAsset(`dist/${asset}`,);
  await programOrEnd({
    file: 'tar',
    args: [
      '--list',
      '--verbose',
      '--file',
      `dist/${asset}`,
    ],
  },);
}

/**
 Packages the Windows release executable and checks its subsystem and imported runtime DLLs, the "Package (Windows
 executable)" step.

 @throws {@link StepExitError} With the failing command's status or the Python check's status

 @example
 ```ts
 await packageWindowsExecutable();
 ```
 */
export async function packageWindowsExecutable(): Promise<void> {
  /**
   The product version the executable name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The CPU architecture spelling of the executable name.
   */
  const arch = requiredEnvironment('ARCH',);
  /**
   The target triple whose release executable is staged.
   */
  const target = requiredEnvironment('TARGET',);
  await programOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      'dist',
    ],
  },);
  /**
   The executable name under `dist/`.
   */
  const asset = `music-player-${version}-windows-${arch}.exe`;
  await copyOrEnd({
    source: `package/music-player/desktop-app/target/${target}/release/music-player.exe`,
    destination: `dist/${asset}`,
  },);
  await programOrEnd({
    file: 'python',
    args: [
      '-m',
      'pip',
      'install',
      '--disable-pip-version-check',
      '--quiet',
      'pefile==2024.8.26',
    ],
  },);
  await programOrEnd({
    file: 'python',
    args: [
      join(
        import.meta.dirname,
        'music-player-desktop-action-windows-pe-check.py',
      ),
      `dist/${asset}`,
      target,
    ],
  },);
  /**
   The setup file beside the plain program, built and smoke-tested here.
   */
  const setupAsset = await buildAndSmokeTestWindowsSetup({
    plainExecutable: `dist/${asset}`,
    version,
    arch,
    target,
  },);
  await publishAssets([
    `dist/${asset}`,
    setupAsset,
  ],);
  await programOrEnd({
    file: 'ls',
    args: [
      '-la',
      'dist',
    ],
  },);
}
