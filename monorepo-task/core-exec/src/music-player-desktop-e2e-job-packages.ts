/**
 The Ubuntu packages the desktop end-to-end release step installs, and the `magick` shim Ubuntu's ImageMagick
 package needs.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  aptGetUpdateArgumentsForUbuntuPackageLists,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  runProgram,
  say,
} from './github-actions-step-support.ts';
import {
  SetupFailedError,
  setupLineOf,
} from './music-player-desktop-e2e-job-archive.ts';

/**
 Permission bits of the `magick` wrapper script.
 */
const SHIM_MODE = 0o755;

/**
 Ubuntu packages the suite reads on a runner, beyond the build libraries the build job already installed.

 `magick` and `tesseract` read the screenshots, `wl-paste` the nested clipboard, `pgrep` finds the app in its unit,
 and the PipeWire programs hold the null sink the app plays into. The rest are the session the suite starts its
 compositor and app inside: a D-Bus session bus and the user-session pieces a compositor expects.
 */
const SUITE_PACKAGES: readonly string[] = [
  'libpipewire-0.3-0t64',
  'libspa-0.2-modules',
  'libasound2t64',
  'libfontconfig1',
  'libfreetype6',
  'libwayland-client0',
  'libwayland-egl1',
  'libwayland-server0',
  'libxkbcommon0',
  'libegl1',
  'libegl-mesa0',
  'libgles2',
  'libgl1-mesa-dri',
  'libgbm1',
  'libdrm2',
  'fonts-dejavu-core',
  'pipewire',
  'pipewire-pulse',
  'wireplumber',
  'pulseaudio-utils',
  'dbus',
  'dbus-user-session',
  'fonts-noto-cjk',
  'imagemagick',
  'tesseract-ocr',
  'wl-clipboard',
  'procps',
  'ffmpeg',
  'zenity',
  'xdg-user-dirs',
];

/**
 Runs one `apt-get` command as root with no interactive prompt.

 @param args - `apt-get` arguments after the program name

 @returns What the command left

 @example
 ```ts
 await aptGet(['install', '--yes', 'curl',],);
 ```
 */
async function aptGet(args: readonly string[],): Promise<{ readonly status: number; }> {
  return await runProgram({
    file: 'sudo',
    args: [
      'env',
      'DEBIAN_FRONTEND=noninteractive',
      'apt-get',
      ...args,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Installs the Ubuntu runtime packages the program and the suite read.

 @throws {@link SetupFailedError} When the package lists or the install end red

 @example
 ```ts
 await installSuitePackages();
 ```
 */
export async function installSuitePackages(): Promise<void> {
  /**
   What updating the package lists left.
   */
  const updated = await aptGet(aptGetUpdateArgumentsForUbuntuPackageLists(),);
  if (updated.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the Ubuntu packages the suite needs',
      reason: `apt-get update ended with status ${String(updated.status,)}. Its output above names the failing mirror or list.`,
    },),);
  }
  /**
   What installing the packages left.
   */
  const installed = await aptGet([
    'install',
    '--yes',
    '--no-install-recommends',
    ...SUITE_PACKAGES,
  ],);
  if (installed.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the Ubuntu packages the suite needs',
      reason: `apt-get install ended with status ${String(installed.status,)} for: ${SUITE_PACKAGES.join(', ',)}. Its output above names the failing package or download.`,
    },),);
  }
}

/**
 A folder holding a `magick` command, because Ubuntu's ImageMagick package installs `convert` and `identify` alone.

 @param runnerTemp - The runner's temporary folder

 @returns A folder to put first on the suite's `PATH`, or the empty string when `magick` already runs

 @example
 ```ts
 const shim = await magickShimFolder({ runnerTemp: '/tmp', },);
 ```
 */
export async function magickShimFolder({ runnerTemp, }: { readonly runnerTemp: string; },): Promise<string> {
  /**
   Whether the runner already has `magick`.
   */
  const probe = await runProgram({
    file: 'magick',
    args: ['--version',],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    reportStartFailure: false,
  },);
  if (probe.status === 0)
    return '';
  /**
   The shim's folder.
   */
  const folder = join(
    runnerTemp,
    'desktop-e2e-bin',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The shim program.
   */
  const shim = join(
    folder,
    'magick',
  );
  await writeFile(
    shim,
    '#!/bin/sh\nif [ "$1" = identify ]; then shift; exec /usr/bin/identify "$@"; fi\nexec /usr/bin/convert "$@"\n',
    'utf8',
  );
  await chmod(
    shim,
    SHIM_MODE,
  );
  say('created a magick command beside Ubuntu\'s ImageMagick convert and identify');
  return folder;
}
