/**
 Checks the Windows registration a setup writes and waits for its uninstaller to remove the program folder.

 @module
 */

import { setTimeout as waitForMilliseconds, } from 'node:timers/promises';

import { pathExists, } from './chromapm-lock-fetch.ts';
import {
  failWith,
  runProgram,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Registry key the open command and file types register under.
 */
export const PROGID_KEY: string = String.raw`HKCU\Software\Classes\Monochromatic.MusicPlayer.Song`;

/**
 Registry key the Default apps page reads.
 */
export const CAPABILITIES_KEY: string = String.raw`HKCU\Software\Monochromatic\MusicPlayer\Capabilities`;

/**
 Registry key that lists registered applications.
 */
export const REGISTERED_APPLICATIONS_KEY: string = String.raw`HKCU\Software\RegisteredApplications`;

/**
 Registry value name the player registers in the capabilities list.
 */
export const REGISTERED_APPLICATION_NAME: string = 'Music Player';

/**
 One file extension the smoke test checks under `OpenWithProgids`.
 */
export const SMOKE_EXTENSION: string = '.flac';

/**
 Program id registered under each extension.
 */
export const SONG_PROGID: string = 'Monochromatic.MusicPlayer.Song';

/**
 Registry key that offers the player under Open with for the smoke extension.
 */
export const OPEN_WITH_PROGIDS_KEY: string = `HKCU\\Software\\Classes\\${SMOKE_EXTENSION}\\OpenWithProgids`;

/**
 Registry key of the COM drop target class the open verb names.
 */
export const DROP_TARGET_CLSID_KEY: string = String.raw`HKCU\Software\Classes\CLSID\{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}`;

/**
 Registry key under the open verb that names the drop target class.
 */
export const DROP_TARGET_KEY: string = String.raw`HKCU\Software\Classes\Monochromatic.MusicPlayer.Song\shell\open\DropTarget`;

/**
 Tries the uninstaller's folder check gets on a slow runner.
 */
export const UNINSTALL_WAIT_ATTEMPTS: number = 30;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds between uninstaller checks.
 */
const UNINSTALL_POLL_MILLISECONDS = MILLISECONDS_PER_SECOND;

/**
 Waits until the uninstaller has removed the program folder, or the poll limit passes.

 @param installDirectory - Installed program folder

 @throws {@link StepExitError} With status 1 when the folder is still there after the poll limit

 @example
 ```ts
 await waitForTheUninstallerToRemove('C:/Users/a/AppData/Local/Programs/Music Player');
 ```
 */
export async function waitForTheUninstallerToRemove(installDirectory: string,): Promise<void> {
  // Inno's uninstaller may hand off to a temporary copy, so wait for the folder to go before asserting it is gone.
  /* oxlint-disable eslint/no-await-in-loop -- each poll depends on the folder still existing. */
  for (let attempt = 0; attempt < UNINSTALL_WAIT_ATTEMPTS; attempt += 1) {
    if (!(await pathExists(installDirectory,))) {
      return;
    }
    await waitForMilliseconds(UNINSTALL_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  failWith({
    message: `::error::The uninstaller left ${installDirectory} after ${String(UNINSTALL_WAIT_ATTEMPTS,)} seconds.`,
    status: 1,
  },);
}

/**
 Queries one registry key or value.

 @param key - Registry key under `HKCU`

 @param valueName - Value to look for, omitted for the key's default value

 @returns True when `reg query` succeeded

 @example
 ```ts
 const registered = await registryHas({ key: PROGID_KEY });
 ```
 */
export async function registryHas(
  {
    key,
    valueName,
  }: {
    readonly key: string;
    readonly valueName?: string;
  },
): Promise<boolean> {
  /**
   The words `reg query` takes for a key or one named value.
   */
  const args = valueName === undefined
    ? [
      'query',
      key,
      '/ve',
    ]
    : [
      'query',
      key,
      '/v',
      valueName,
    ];
  /**
   What the registry query answered.
   */
  const result = await runProgram({
    file: 'reg',
    args,
    cwd: process.cwd(),
    captureStdout: true,
    discardStderr: true,
  },);
  return result.status === 0;
}
