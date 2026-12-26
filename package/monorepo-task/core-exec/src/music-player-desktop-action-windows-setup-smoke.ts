/**
 Runs the Windows setup smoke test: silent install, the installed program started once, silent removal, and checks that
 only the settings and cache remain.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as waitForMilliseconds, } from 'node:timers/promises';
import {
  join,
  resolve,
} from 'node:path';

import { pathExists, } from './chromapm-lock-fetch.ts';
import {
  CAPABILITIES_KEY,
  DROP_TARGET_CLSID_KEY,
  DROP_TARGET_KEY,
  OPEN_WITH_PROGIDS_KEY,
  PROGID_KEY,
  REGISTERED_APPLICATION_NAME,
  REGISTERED_APPLICATIONS_KEY,
  registryHas,
  SONG_PROGID,
  waitForTheUninstallerToRemove,
} from './music-player-desktop-action-windows-setup-checks.ts';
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
 Seconds the launched installed player is given to stay up before closing.
 */
const PLAYER_LAUNCH_WAIT_SECONDS = 5;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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
    key: OPEN_WITH_PROGIDS_KEY,
    valueName: SONG_PROGID,
  },);
  /**
   Whether the COM drop target class was registered.
   */
  const dropTargetClassPresent = await registryHas({
    key: DROP_TARGET_CLSID_KEY,
  },);
  /**
   Whether the open verb names the drop target class.
   */
  const dropTargetVerbPresent = await registryHas({
    key: DROP_TARGET_KEY,
    valueName: 'CLSID',
  },);
  if (!(progIdPresent && capabilitiesPresent
    && registeredPresent
    && flacPresent
    && dropTargetClassPresent
    && dropTargetVerbPresent)) {
    failWith({
      message: `::error::The setup left the Windows registration incomplete: ProgID=${String(progIdPresent,)}, Capabilities=${String(capabilitiesPresent,)}, RegisteredApplications=${String(registeredPresent,)}, .flac OpenWithProgids=${String(flacPresent,)}, drop target class=${String(dropTargetClassPresent,)}, drop target verb=${String(dropTargetVerbPresent,)}.`,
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
  await waitForMilliseconds(PLAYER_LAUNCH_WAIT_SECONDS * MILLISECONDS_PER_SECOND,);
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
  await waitForMilliseconds(MILLISECONDS_PER_SECOND,);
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
    key: OPEN_WITH_PROGIDS_KEY,
    valueName: SONG_PROGID,
  },)) {
    failWith({
      message: '::error::The uninstaller left the .flac OpenWithProgids value.',
      status: 1,
    },);
  }
  if (await registryHas({ key: DROP_TARGET_CLSID_KEY, })) {
    failWith({
      message: '::error::The uninstaller left the drop target class registry key.',
      status: 1,
    },);
  }
  if (await registryHas({
    key: DROP_TARGET_KEY,
    valueName: 'CLSID',
  },)) {
    failWith({
      message: '::error::The uninstaller left the drop target verb CLSID value.',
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
