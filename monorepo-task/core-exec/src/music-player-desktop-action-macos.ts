/**
 The macOS disk-image step of `.github/actions/music-player-desktop/action.yml`: assembles the app, signs it ad hoc,
 makes the disk image with the hdiutil retry, verifies it and starts the app inside it.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Command helpers

/**
 How many attempts the `hdiutil` retry makes, as the shell counter allowed.
 */
const RETRY_ATTEMPTS = 5;

/**
 Seconds the retry waits between failed attempts.
 */
const RETRY_SLEEP_SECONDS = 10;

/**
 Runs one command and ends the step with its status when it fails.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @param env - Optional environment variables added to this process's own

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'tar', args: ['--list', '--file', 'a.tar',], },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
    env,
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd: process.cwd(),
    ...(env === undefined ? {} : { env, }),
  },);
}

/**
 Retries a command up to five times with a ten-second wait, printing the warning and final error the old shell
 `retry` function printed.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @throws {@link StepExitError} With status 1 after the fifth failure

 @example
 ```ts
 await retryOrEnd({ file: 'hdiutil', args: ['verify', 'a.dmg',], },);
 ```
 */
async function retryOrEnd(
  {
    file,
    args,
  }: {
    readonly file: string;
    readonly args: readonly string[];
  },
): Promise<void> {
  /**
   The command line as `$*` prints it in the warning and error lines.
   */
  const words = [
    file,
    ...args,
  ].join(' ',);
  await attemptRetry({
    file,
    args,
    words,
    attempt: 1,
  },);
}

/**
 Makes one retry attempt, then waits and retries until the command succeeds or the attempt limit is reached.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @param words - Command line the warning lines print

 @param attempt - Attempt number, starting at one

 @throws {@link StepExitError} With status 1 after the fifth failure

 @example
 ```ts
 await attemptRetry({ file: 'hdiutil', args: ['verify', 'a.dmg',], words: 'hdiutil verify a.dmg', attempt: 1, },);
 ```
 */
async function attemptRetry(
  {
    file,
    args,
    words,
    attempt,
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly words: string;
    readonly attempt: number;
  },
): Promise<void> {
  /**
   The failed attempt's status.
   */
  const { status, } = await runProgram({
    file,
    args,
    cwd: process.cwd(),
  },);
  if (status === 0)
    return;
  if (attempt === RETRY_ATTEMPTS) {
    say(`::error::'${words}' failed ${attempt} times.`,);
    throw new StepExitError(1,);
  }
  say(`::warning::'${words}' failed (attempt ${attempt}); retrying.`,);
  await programOrEnd({
    file: 'sleep',
    args: [String(RETRY_SLEEP_SECONDS,),],
  },);
  await attemptRetry({
    file,
    args,
    words,
    attempt: attempt + 1,
  },);
}

//endregion Command helpers

/**
 Packages the macOS application disk image, the "Package (macOS disk image)" step.

 @throws {@link StepExitError} With the failing command's status or 1 after retries fail

 @example
 ```ts
 await packageMacOsDiskImage();
 ```
 */
export async function packageMacOsDiskImage(): Promise<void> {
  /**
   The desktop package folder, relative to the repository root.
   */
  const app = 'package/music-player/desktop-app';
  /**
   The product version the disk image name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The CPU architecture spelling of the disk image name.
   */
  const arch = requiredEnvironment('ARCH',);
  /**
   The target triple whose release binary is bundled.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder that holds the staging and mount folders.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The notices path relative to the repository root.
   */
  const notices = `notices/music-player-${version}-desktop-third-party-licenses.txt`;
  /**
   The app bundle path relative to the repository root.
   */
  const bundle = `${app}/dist/Music Player.app`;
  await programOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      `${app}/dist`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      `${app}/target/${target}/release/music-player`,
      `${app}/dist/music-player`,
    ],
  },);
  await programOrEnd({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: '//package/music-player/desktop-app:bundle:macos', },),
    env: { MP_MACOS_BINARY: 'dist/music-player', },
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      notices,
      `${bundle}/Contents/Resources/THIRD-PARTY-LICENSES.txt`,
    ],
  },);
  await programOrEnd({
    file: 'codesign',
    args: [
      '--force',
      '--deep',
      '--sign',
      '-',
      bundle,
    ],
  },);
  await programOrEnd({
    file: 'codesign',
    args: [
      '--verify',
      '--deep',
      '--strict',
      '--verbose=2',
      bundle,
    ],
  },);
  await programOrEnd({
    file: 'plutil',
    args: [
      '-p',
      `${bundle}/Contents/Info.plist`,
    ],
  },);
  /**
   The staging folder the old `mktemp -d` created under the runner temporary folder.
   */
  const stage = await mkdtemp(join(
    runnerTemp,
    'tmp.',
  ),);
  await programOrEnd({
    file: 'cp',
    args: [
      '-R',
      bundle,
      `${stage}/`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      notices,
      `${stage}/THIRD-PARTY-LICENSES.txt`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      'LICENSE',
      `${stage}/LICENSE.txt`,
    ],
  },);
  await programOrEnd({
    file: 'ln',
    args: [
      '-s',
      '/Applications',
      `${stage}/Applications`,
    ],
  },);
  await programOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      'dist',
    ],
  },);
  /**
   The disk image name under `dist/`.
   */
  const asset = `music-player-${version}-macos-${arch}.dmg`;
  await retryOrEnd({
    file: 'hdiutil',
    args: [
      'create',
      '-volname',
      'Music Player',
      '-srcfolder',
      stage,
      '-fs',
      'HFS+',
      '-format',
      'UDZO',
      '-ov',
      `dist/${asset}`,
    ],
  },);
  await programOrEnd({
    file: 'hdiutil',
    args: [
      'verify',
      `dist/${asset}`,
    ],
  },);
  /**
   The folder the disk image is mounted on.
   */
  const mountPoint = await mkdtemp(join(
    runnerTemp,
    'tmp.',
  ),);
  await programOrEnd({
    file: 'hdiutil',
    args: [
      'attach',
      `dist/${asset}`,
      '-mountpoint',
      mountPoint,
      '-nobrowse',
      '-readonly',
    ],
  },);
  await programOrEnd({
    file: `${mountPoint}/Music Player.app/Contents/MacOS/music-player`,
    args: ['--version',],
  },);
  await programOrEnd({
    file: 'cmp',
    args: [
      notices,
      `${mountPoint}/THIRD-PARTY-LICENSES.txt`,
    ],
  },);
  await programOrEnd({
    file: 'cmp',
    args: [
      notices,
      `${mountPoint}/Music Player.app/Contents/Resources/THIRD-PARTY-LICENSES.txt`,
    ],
  },);
  await retryOrEnd({
    file: 'hdiutil',
    args: [
      'detach',
      mountPoint,
    ],
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `asset=dist/${asset}\n`,
  },);
  await programOrEnd({
    file: 'ls',
    args: [
      '-la',
      'dist',
    ],
  },);
}
