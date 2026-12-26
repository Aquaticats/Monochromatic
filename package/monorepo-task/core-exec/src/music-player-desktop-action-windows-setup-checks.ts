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
const PROGID_KEY = String.raw`HKCU\Software\Classes\Monochromatic.MusicPlayer.Song`;

/**
 Registry key the Default apps page reads.
 */
const CAPABILITIES_KEY = String.raw`HKCU\Software\Monochromatic\MusicPlayer\Capabilities`;

/**
 Registry key that lists registered applications.
 */
const REGISTERED_APPLICATIONS_KEY = String.raw`HKCU\Software\RegisteredApplications`;

/**
 Registry value name the player registers in the capabilities list.
 */
const REGISTERED_APPLICATION_NAME = 'Music Player';

/**
 One file extension the smoke test checks under `OpenWithProgids`.
 */
const SMOKE_EXTENSION = '.flac';

/**
 Program id registered under each extension.
 */
const SONG_PROGID = 'Monochromatic.MusicPlayer.Song';

/**
 Registry key that offers the player under Open with for the smoke extension.
 */
const OPEN_WITH_PROGIDS_KEY = `HKCU\\Software\\Classes\\${SMOKE_EXTENSION}\\OpenWithProgids`;

/**
 Registry key of the COM drop target class the open verb names.
 */
const DROP_TARGET_CLSID_KEY = String.raw`HKCU\Software\Classes\CLSID\{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}`;

/**
 Registry key of the toast body click scheme.
 */
const TOAST_CLICK_SCHEME_KEY = String.raw`HKCU\Software\Classes\monochromatic-music-player`;

/**
 Registry key whose default value is the toast body click command.
 */
const TOAST_CLICK_COMMAND_KEY = String.raw`HKCU\Software\Classes\monochromatic-music-player\shell\open\command`;

/**
 Registry key under the open verb that names the drop target class.
 */
const DROP_TARGET_KEY = String.raw`HKCU\Software\Classes\Monochromatic.MusicPlayer.Song\shell\open\DropTarget`;

/**
 What the setup registers and the uninstaller takes away again, each with the words a failed check names it by.
 */
const REGISTRATION_ENTRIES: readonly {
  readonly name: string;
  readonly key: string;
  readonly valueName?: string;
}[] = [
  {
    name: 'the program id',
    key: PROGID_KEY,
  },
  {
    name: 'the capabilities for Default apps',
    key: CAPABILITIES_KEY,
    valueName: 'ApplicationName',
  },
  {
    name: 'the entry in RegisteredApplications',
    key: REGISTERED_APPLICATIONS_KEY,
    valueName: REGISTERED_APPLICATION_NAME,
  },
  {
    name: `the ${SMOKE_EXTENSION} entry in OpenWithProgids`,
    key: OPEN_WITH_PROGIDS_KEY,
    valueName: SONG_PROGID,
  },
  {
    name: 'the drop target class',
    key: DROP_TARGET_CLSID_KEY,
  },
  {
    name: 'the drop target of the open command',
    key: DROP_TARGET_KEY,
    valueName: 'CLSID',
  },
  {
    name: 'the toast click scheme',
    key: TOAST_CLICK_SCHEME_KEY,
    valueName: 'URL Protocol',
  },
  {
    name: 'the toast click command',
    key: TOAST_CLICK_COMMAND_KEY,
  },
];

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
 */
async function registryHas(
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

/**
 Looks up which entries of the Windows registration are there, or which are not.

 @param arePresent - True for the names of the entries that are there, false for the missing ones

 @returns Names of these entries

 @example
 ```ts
 const missing = await registrationEntriesThat({ arePresent: false });
 ```
 */
export async function registrationEntriesThat({ arePresent, }: { readonly arePresent: boolean; },): Promise<readonly string[]> {
  /**
   One list for each entry, holding its name when it is wanted.
   */
  const names = await Promise.all(REGISTRATION_ENTRIES.map(async function nameWhenWanted(entry,) {
    return (await registryHas(entry,)) === arePresent
      ? [entry.name,]
      : [];
  },),);
  return names.flat();
}
