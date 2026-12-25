/**
 Runs the Windows setup smoke test: silent install, the installed program started once, silent removal, and checks that
 only the settings and cache remain.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { setTimeout as waitForMilliseconds, } from 'node:timers/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

/**
 Installed program folder under `%LOCALAPPDATA%\Programs`.
 */
const INSTALLED_PROGRAM_FOLDER = 'Music Player';

/**
 Installed executable name inside the program folder.
 */
const INSTALLED_EXECUTABLE = 'music-player.exe';

/**
 Namespace folder the player writes its settings and cache under.
 */
const PLAYER_DATA_FOLDER = join(
  'monochromatic',
  'musicplayer',
);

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
 Seconds the launched installed player is given to stay up before closing.
 */
const PLAYER_LAUNCH_WAIT_SECONDS = 5;

/**
 Tries the uninstaller's folder check gets on a slow runner.
 */
const UNINSTALL_WAIT_ATTEMPTS = 30;

/**
 Milliseconds between uninstaller checks.
 */
const UNINSTALL_POLL_MILLISECONDS = 1_000;

/**
 Whether a path exists.

 @param path - Path to test

 @returns True when the path exists

 @example
 ```ts
 const there = await pathExists('dist/a.exe');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fileConstants.F_OK,
    );
    return true;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))) {
      return false;
    }
    throw error;
  }
}

/**
 Waits one uninstaller poll interval.

 @example
 ```ts
 await waitOneSecond();
 ```
 */
async function waitOneSecond(): Promise<void> {
  await waitForMilliseconds(UNINSTALL_POLL_MILLISECONDS,);
}

/**
 Waits until the uninstaller has removed the program folder, or the poll limit passes.

 @param installDirectory - Installed program folder

 @throws {@link StepExitError} With status 1 when the folder is still there after the poll limit

 @example
 ```ts
 await waitForTheUninstallerToRemove('C:/Users/a/AppData/Local/Programs/Music Player');
 ```
 */
async function waitForTheUninstallerToRemove(installDirectory: string,): Promise<void> {
  // Inno's uninstaller may hand off to a temporary copy, so wait for the folder to go before asserting it is gone.
  /* oxlint-disable eslint/no-await-in-loop -- each poll depends on the folder still existing. */
  for (let attempt = 0; attempt < UNINSTALL_WAIT_ATTEMPTS; attempt += 1) {
    if (!(await pathExists(installDirectory,))) {
      return;
    }
    await waitOneSecond();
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
 Smoke-tests one built setup file and leaves its settings and cache checks behind.

 @param setupAsset - Built setup file to run

 @param setupBaseName - Setup file name without `.exe`, used for the log name

 @param version - Product version the installed program must print

 @param runnerTemp - Runner temporary folder for logs and the disposable music folder

 @throws {@link StepExitError} With the failing command's status or 1 when a check fails

 @example
 ```ts
 await smokeTestWindowsSetup({ setupAsset: 'dist/music-player-1.2.3-windows-x64-setup.exe', setupBaseName: 'music-player-1.2.3-windows-x64-setup', version: '1.2.3', runnerTemp: '/tmp' });
 ```
 */
export async function smokeTestWindowsSetup(
  {
    setupAsset,
    setupBaseName,
    version,
    runnerTemp,
  }: {
    readonly setupAsset: string;
    readonly setupBaseName: string;
    readonly version: string;
    readonly runnerTemp: string;
  },
): Promise<void> {
  /**
   The user's roaming application data folder, where Windows keeps the player's settings.
   */
  const appData = requiredEnvironment('APPDATA',);
  /**
   The user's local application data folder, where Windows installs per-user programs and the player keeps its cache.
   */
  const localAppData = requiredEnvironment('LOCALAPPDATA',);
  /**
   Where the setup installs the program under the current user.
   */
  const installDirectory = join(
    localAppData,
    'Programs',
    INSTALLED_PROGRAM_FOLDER,
  );
  /**
   The installed executable.
   */
  const installedExecutable = join(
    installDirectory,
    INSTALLED_EXECUTABLE,
  );
  /**
   The per-user Start menu shortcut.
   */
  const shortcut = join(
    appData,
    'Microsoft',
    'Windows',
    'Start Menu',
    'Programs',
    'Music Player.lnk',
  );
  /**
   The settings folder the player keeps across removal.
   */
  const settingsFolder = join(
    appData,
    PLAYER_DATA_FOLDER,
    'config',
  );
  /**
   The cache folder the player keeps across removal.
   */
  const cacheFolder = join(
    localAppData,
    PLAYER_DATA_FOLDER,
    'cache',
  );
  /**
   The settings file the smoke test leaves behind.
   */
  const settingsFile = join(
    settingsFolder,
    'session.json',
  );
  /**
   The cache file the smoke test leaves behind.
   */
  const cacheFile = join(
    cacheFolder,
    'smoke-test-cache',
  );
  /**
   The setup installer log path for a failed check to name.
   */
  const log = join(
    runnerTemp,
    `${setupBaseName}-install.log`,
  );
  await runProgramOrEnd({
    file: resolve(setupAsset,),
    args: [
      '/VERYSILENT',
      '/SUPPRESSMSGBOXES',
      '/NORESTART',
      '/SP-',
      `/LOG=${log}`,
    ],
    cwd: process.cwd(),
  },);
  if (!(await pathExists(installedExecutable,))) {
    failWith({
      message: `::error::The setup did not install ${installedExecutable}. The setup log is at ${log}.`,
      status: 1,
    },);
  }
  if (!(await pathExists(shortcut,))) {
    failWith({
      message: `::error::The setup did not create the Start menu shortcut ${shortcut}. The setup log is at ${log}.`,
      status: 1,
    },);
  }
  /**
   Whether the program id key was registered.
   */
  const progIdPresent = await registryHas({
    key: PROGID_KEY,
  },);
  /**
   Whether the Default apps capabilities key was registered.
   */
  const capabilitiesPresent = await registryHas({
    key: CAPABILITIES_KEY,
    valueName: 'ApplicationName',
  },);
  /**
   Whether the application appears in RegisteredApplications.
   */
  const registeredPresent = await registryHas({
    key: REGISTERED_APPLICATIONS_KEY,
    valueName: REGISTERED_APPLICATION_NAME,
  },);
  /**
   Whether the FLAC file type offers the player under Open with.
   */
  const flacPresent = await registryHas({
    key: `HKCU\\Software\\Classes\\${SMOKE_EXTENSION}\\OpenWithProgids`,
    valueName: SONG_PROGID,
  },);
  if (!(progIdPresent && capabilitiesPresent
    && registeredPresent
    && flacPresent)) {
    failWith({
      message: `::error::The setup left the Windows registration incomplete: ProgID=${String(progIdPresent,)}, Capabilities=${String(capabilitiesPresent,)}, RegisteredApplications=${String(registeredPresent,)}, .flac OpenWithProgids=${String(flacPresent,)}.`,
      status: 1,
    },);
  }
  /**
   What the installed program prints for `--version`.
   */
  const versionRun = await runProgram({
    file: installedExecutable,
    args: ['--version',],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (versionRun.status !== 0) {
    throw new StepExitError(versionRun.status,);
  }
  /**
   The printed version without trailing line breaks.
   */
  const printedVersion = withoutTrailingLineBreaks(versionRun.stdout,);
  if (printedVersion !== `music-player ${version}`) {
    failWith({
      message: `::error::The installed program answered '${printedVersion}' to --version; expected 'music-player ${version}'.`,
      status: 1,
    },);
  }
  /**
   A disposable folder to start the installed player on.
   */
  const musicFolder = await mkdtemp(join(
    runnerTemp,
    'setup-music-',
  ),);
  /**
   The started installed player.
   */
  const launched = spawn(
    installedExecutable,
    [musicFolder,],
    {
      cwd: process.cwd(),
      stdio: 'ignore',
    },
  );
  /**
   The promise that settles when the launched player has gone.
   */
  const playerClosed = once(
    launched,
    'close',
  );
  await runProgramOrEnd({
    file: 'sleep',
    args: [String(PLAYER_LAUNCH_WAIT_SECONDS,),],
    cwd: process.cwd(),
  },);
  if ((launched.exitCode !== null) || (launched.signalCode !== null)) {
    failWith({
      message: `::error::The installed player exited within ${String(PLAYER_LAUNCH_WAIT_SECONDS,)} seconds of starting on ${musicFolder}.`,
      status: 1,
    },);
  }
  await runProgram({
    file: 'taskkill',
    args: [
      '/PID',
      String(launched.pid ?? (-1),),
    ],
    cwd: process.cwd(),
    discardStderr: true,
  },);
  await runProgramOrEnd({
    file: 'sleep',
    args: ['1',],
    cwd: process.cwd(),
  },);
  if (launched.exitCode === null) {
    launched.kill('SIGKILL',);
  }
  await playerClosed;
  await rm(
    musicFolder,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    settingsFolder,
    { recursive: true, },
  );
  await writeFile(
    settingsFile,
    '{}\n',
    'utf8',
  );
  await mkdir(
    cacheFolder,
    { recursive: true, },
  );
  await writeFile(
    cacheFile,
    'keep\n',
    'utf8',
  );
  /**
   The uninstaller beside the installed program.
   */
  const uninstaller = join(
    installDirectory,
    'unins000.exe',
  );
  await runProgramOrEnd({
    file: uninstaller,
    args: [
      '/VERYSILENT',
      '/SUPPRESSMSGBOXES',
      '/NORESTART',
    ],
    cwd: process.cwd(),
  },);
  await waitForTheUninstallerToRemove(installDirectory,);
  if (await pathExists(shortcut,)) {
    failWith({
      message: `::error::The uninstaller left the Start menu shortcut ${shortcut}.`,
      status: 1,
    },);
  }
  if (await registryHas({ key: PROGID_KEY, })) {
    failWith({
      message: '::error::The uninstaller left the program id registry key.',
      status: 1,
    },);
  }
  if (await registryHas({
    key: CAPABILITIES_KEY,
    valueName: 'ApplicationName',
  })) {
    failWith({
      message: '::error::The uninstaller left the Default apps capabilities key.',
      status: 1,
    },);
  }
  if (await registryHas({
    key: REGISTERED_APPLICATIONS_KEY,
    valueName: REGISTERED_APPLICATION_NAME,
  })) {
    failWith({
      message: '::error::The uninstaller left the RegisteredApplications value.',
      status: 1,
    },);
  }
  if (await registryHas({
    key: `HKCU\\Software\\Classes\\${SMOKE_EXTENSION}\\OpenWithProgids`,
    valueName: SONG_PROGID,
  },)) {
    failWith({
      message: '::error::The uninstaller left the .flac OpenWithProgids value.',
      status: 1,
    },);
  }
  if (!(await pathExists(settingsFile,))) {
    failWith({
      message: `::error::The uninstaller removed the settings file ${settingsFile}; settings must stay after removal.`,
      status: 1,
    },);
  }
  if (!(await pathExists(cacheFile,))) {
    failWith({
      message: `::error::The uninstaller removed the cache file ${cacheFile}; the cache must stay after removal.`,
      status: 1,
    },);
  }
  /**
   The settings text after removal.
   */
  const keptSettings = await readFile(
    settingsFile,
    'utf8',
  );
  if (keptSettings !== '{}\n') {
    failWith({
      message: '::error::The settings file changed during removal.',
      status: 1,
    },);
  }
  say(`setup smoke test passed: installed ${installedExecutable}, started it once, removed it and kept ${settingsFolder} and ${cacheFolder}`,);
}
