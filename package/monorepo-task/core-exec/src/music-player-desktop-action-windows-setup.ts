/**
 Builds the Inno Setup installer beside the plain Windows program, smoke-tests installing, starting and removing it,
 and leaves the setup file in `dist/`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdtemp,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { join, resolve, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

//region Constants

/**
 Folder name Inno Setup used on the GitHub Windows images.
 */
const INNO_SETUP_FOLDER = 'Inno Setup 6';

/**
 Inno Setup compiler file name inside its folder.
 */
const INNO_SETUP_COMPILER = 'ISCC.exe';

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
const PLAYER_DATA_FOLDER = join('monochromatic', 'musicplayer',);

/**
 Registry key the open command and file types register under.
 */
const PROGID_KEY = 'HKCU\\Software\\Classes\\Monochromatic.MusicPlayer.Song';

/**
 Registry key the Default apps page reads.
 */
const CAPABILITIES_KEY = 'HKCU\\Software\\Monochromatic\\MusicPlayer\\Capabilities';

/**
 Registry key that lists registered applications.
 */
const REGISTERED_APPLICATIONS_KEY = 'HKCU\\Software\\RegisteredApplications';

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
 Seconds the uninstaller is given to disappear and remove the program folder before the step fails.
 */
const UNINSTALL_WAIT_ATTEMPTS = 30;

/**
 Milliseconds between uninstaller checks.
 */
const UNINSTALL_POLL_MILLISECONDS = 1000;

//endregion Constants

//region Helpers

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
    await access(path, fileConstants.F_OK,);
    return true;
  }
  catch (error) {
    if ((typeof error) === 'object') {
      if (error !== null) {
        if ('code' in error) {
          if ((error.code === 'ENOENT') || (error.code === 'ENOTDIR')) {
            return false;
          }
        }
      }
    }
    throw error;
  }
}

/**
 Waits one second.

 @returns Nothing after the wait

 @example
 ```ts
 await waitOneSecond();
 ```
 */
async function waitOneSecond(): Promise<void> {
  await new Promise(function wait(resolveWait: (value: undefined,) => void,) {
    setTimeout(resolveWait, UNINSTALL_POLL_MILLISECONDS, undefined,);
  },);
}

/**
 Finds the Inno Setup compiler installed on the runner.

 @returns The compiler path

 @throws {@link StepExitError} With status 1 when no candidate exists

 @example
 ```ts
 const iscc = await findInnoSetupCompiler();
 ```
 */
async function findInnoSetupCompiler(): Promise<string> {
  /**
   The explicit override a test or a nonstandard runner can set.
   */
  const override = process.env.ISCC_PATH;
  /**
   The program folders Windows can put Inno Setup under.
   */
  const programFolders = [
    process.env['ProgramFiles(x86)'],
    process.env.ProgramFiles,
    process.env.ProgramW6432,
    'C:\\Program Files (x86)',
    'C:\\Program Files',
  ].filter(function isText(folder: string | undefined,): folder is string {
    return (folder !== undefined) && (folder !== '');
  },);
  /**
   Every candidate path in lookup order.
   */
  const candidates = [
    ...(override === undefined || override === '' ? [] : [override,]),
    ...programFolders.map(function compilerUnder(folder: string,): string {
      return join(folder, INNO_SETUP_FOLDER, INNO_SETUP_COMPILER,);
    },),
  ];
  /**
   The first candidate that exists.
   */
  /* oxlint-disable eslint/no-await-in-loop -- the folder order matters only when several copies exist, so they are checked in order. */
  for (const candidate of candidates) {
    if (await pathExists(candidate,)) {
      return candidate;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  failWith({
    message: `::error::Inno Setup's ${INNO_SETUP_COMPILER} was not found. Looked in: ${candidates.join(', ',)}. The GitHub Windows images install Inno Setup 6 under Program Files (x86); set ISCC_PATH only when running this step elsewhere.`,
    status: 1,
  },);
}

/**
 Builds the preprocessor arguments for one architecture's installer.

 @param options - Paths and the target triple to compile for

 @returns The `/D` arguments passed to ISCC

 @example
 ```ts
 const args = innoSetupArguments({ sourceExe: 'dist/a.exe', outputDir: 'dist', outputBaseFilename: 'setup', target: 'x86_64-pc-windows-msvc' });
 ```
 */
function innoSetupArguments(
  {
    sourceExe,
    outputDir,
    outputBaseFilename,
    target,
  }: {
    readonly sourceExe: string;
    readonly outputDir: string;
    readonly outputBaseFilename: string;
    readonly target: string;
  },
): readonly string[] {
  /**
   The path values the script reads from the command line.
   */
  const argumentsList = [
    `/DSourceExe=${resolve(sourceExe,)}`,
    `/DOutputDir=${resolve(outputDir,)}`,
    `/DOutputBaseFilename=${outputBaseFilename}`,
  ];
  if (target === 'aarch64-pc-windows-msvc') {
    return [
      ...argumentsList,
      '/DArm64Build=1',
    ];
  }
  return argumentsList;
}

/**
 Queries one registry key or value.

 @param key - Registry key under `HKCU`

 @param valueName - Value to look for, or undefined for the key's default value

 @returns True when `reg query` succeeded

 @example
 ```ts
 const registered = await registryHas({ key: PROGID_KEY, valueName: undefined });
 ```
 */
async function registryHas(
  {
    key,
    valueName,
  }: {
    readonly key: string;
    readonly valueName: string | undefined;
  },
): Promise<boolean> {
  /**
   The words `reg query` takes for a key or one named value.
   */
  const args = valueName === undefined
    ? ['query', key, '/ve',]
    : ['query', key, '/v', valueName,];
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

//endregion Helpers

//region Build and smoke test

/**
 Builds the Windows setup file beside the checked plain program and runs its silent install, start, removal and settings
 checks.

 @param options - The staged plain executable, product version, architecture word and target triple

 @returns The staged setup file path relative to the repository root

 @throws {@link StepExitError} With the failing command's status or 1 when a check fails

 @example
 ```ts
 const setup = await buildAndSmokeTestWindowsSetup({ plainExecutable: 'dist/music-player-1.2.3-windows-x64.exe', version: '1.2.3', arch: 'x64', target: 'x86_64-pc-windows-msvc' });
 ```
 */
export async function buildAndSmokeTestWindowsSetup(
  {
    plainExecutable,
    version,
    arch,
    target,
  }: {
    readonly plainExecutable: string;
    readonly version: string;
    readonly arch: string;
    readonly target: string;
  },
): Promise<string> {
  /**
   The runner temporary folder for logs and the temporary music folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The user's roaming application data folder, where Windows keeps the player's settings.
   */
  const appData = requiredEnvironment('APPDATA',);
  /**
   The user's local application data folder, where Windows installs per-user programs and the player keeps its cache.
   */
  const localAppData = requiredEnvironment('LOCALAPPDATA',);
  /**
   The setup file name beside the plain program.
   */
  const setupBaseName = `music-player-${version}-windows-${arch}-setup`;
  /**
   The setup file path relative to the repository root.
   */
  const setupAsset = `dist/${setupBaseName}.exe`;
  /**
   The compiler found on the runner.
   */
  const iscc = await findInnoSetupCompiler();
  /**
   The script beside the player.
   */
  const script = join(
    process.cwd(),
    'package/music-player/desktop-app/windows/music-player.iss',
  );
  /**
   The defines and script path passed to ISCC.
   */
  const isccArguments = [
    ...innoSetupArguments({
      sourceExe: plainExecutable,
      outputDir: 'dist',
      outputBaseFilename: setupBaseName,
      target,
    }),
    script,
  ];
  say(`building ${setupAsset} with ${iscc}`,);
  await runProgramOrEnd({
    file: iscc,
    args: isccArguments,
    cwd: process.cwd(),
  },);
  if (!(await pathExists(setupAsset,))) {
    failWith({
      message: `::error::ISCC ended successfully but ${setupAsset} was not written. Check the /DOutputDir and /DOutputBaseFilename arguments and the script's OutputDir/OutputBaseFilename directives.`,
      status: 1,
    },);
  }
  /**
   Where the setup installs the program under the current user.
   */
  const installDirectory = join(localAppData, 'Programs', INSTALLED_PROGRAM_FOLDER,);
  /**
   The installed executable.
   */
  const installedExecutable = join(installDirectory, INSTALLED_EXECUTABLE,);
  /**
   The per-user Start menu shortcut.
   */
  const shortcut = join(appData, 'Microsoft', 'Windows', 'Start Menu', 'Programs', 'Music Player.lnk',);
  /**
   The settings folder the player keeps across removal.
   */
  const settingsFolder = join(appData, PLAYER_DATA_FOLDER, 'config',);
  /**
   The cache folder the player keeps across removal.
   */
  const cacheFolder = join(localAppData, PLAYER_DATA_FOLDER, 'cache',);
  /**
   The settings file the smoke test leaves behind.
   */
  const settingsFile = join(settingsFolder, 'session.json',);
  /**
   The cache file the smoke test leaves behind.
   */
  const cacheFile = join(cacheFolder, 'smoke-test-cache',);
  const log = join(runnerTemp, `${setupBaseName}-install.log`,);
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
    valueName: undefined,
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
  if (!(progIdPresent && capabilitiesPresent && registeredPresent && flacPresent)) {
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
  const musicFolder = await mkdtemp(join(runnerTemp, 'setup-music-',),);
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
  const playerClosed = once(launched, 'close',);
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
    args: ['/PID', String(launched.pid ?? (-1),),],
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
  await rm(musicFolder, { recursive: true, force: true, },);
  await mkdir(settingsFolder, { recursive: true, },);
  await writeFile(settingsFile, '{}\n', 'utf8',);
  await mkdir(cacheFolder, { recursive: true, },);
  await writeFile(cacheFile, 'keep\n', 'utf8',);
  /**
   The uninstaller beside the installed program.
   */
  const uninstaller = join(installDirectory, 'unins000.exe',);
  await runProgramOrEnd({
    file: uninstaller,
    args: [
      '/VERYSILENT',
      '/SUPPRESSMSGBOXES',
      '/NORESTART',
    ],
    cwd: process.cwd(),
  },);
  let attempts = 0;
  // Inno's uninstaller may hand off to a temporary copy, so wait for the folder to go before asserting it is gone.
  /* oxlint-disable eslint/no-await-in-loop -- each poll depends on the folder still existing. */
  while ((await pathExists(installDirectory,)) && (attempts < UNINSTALL_WAIT_ATTEMPTS)) {
    attempts += 1;
    await waitOneSecond();
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (await pathExists(installDirectory,)) {
    failWith({
      message: `::error::The uninstaller left ${installDirectory} after ${String(UNINSTALL_WAIT_ATTEMPTS,)} seconds.`,
      status: 1,
    },);
  }
  if (await pathExists(shortcut,)) {
    failWith({
      message: `::error::The uninstaller left the Start menu shortcut ${shortcut}.`,
      status: 1,
    },);
  }
  if (await registryHas({ key: PROGID_KEY, valueName: undefined, })) {
    failWith({ message: '::error::The uninstaller left the program id registry key.', status: 1, },);
  }
  if (await registryHas({ key: CAPABILITIES_KEY, valueName: 'ApplicationName', })) {
    failWith({ message: '::error::The uninstaller left the Default apps capabilities key.', status: 1, },);
  }
  if (await registryHas({ key: REGISTERED_APPLICATIONS_KEY, valueName: REGISTERED_APPLICATION_NAME, })) {
    failWith({ message: '::error::The uninstaller left the RegisteredApplications value.', status: 1, },);
  }
  if (await registryHas({
    key: `HKCU\\Software\\Classes\\${SMOKE_EXTENSION}\\OpenWithProgids`,
    valueName: SONG_PROGID,
  },)) {
    failWith({ message: '::error::The uninstaller left the .flac OpenWithProgids value.', status: 1, },);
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
  const keptSettings = await readFile(settingsFile, 'utf8',);
  if (keptSettings !== '{}\n') {
    failWith({ message: '::error::The settings file changed during removal.', status: 1, },);
  }
  say(`setup smoke test passed: installed ${installedExecutable}, started it once, removed it and kept ${settingsFolder} and ${cacheFolder}`,);
  return setupAsset;
}

//endregion Build and smoke test
