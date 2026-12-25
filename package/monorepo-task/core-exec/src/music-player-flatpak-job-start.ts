/**
 The "Start the built bundle" step of the Flatpak job: the single file is installed into an installation of its own, as a
 person installs it, with its runtime from Flathub, and the program in it is started inside its sandbox.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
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
import { checkDesktopNoticeCrates, } from './music-player-desktop-notice-crates.ts';
import {
  BUILT_BUNDLE,
  noticesPathOf,
} from './music-player-flatpak-job-manifest.ts';
import { startWindow, } from './music-player-flatpak-job-window.ts';
import { FLATPAK_APPLICATION_ID, } from './music-player-release-platforms.ts';

/**
 Mode of a folder only its owner may read, which Wayland and Flatpak require of a runtime folder.
 */
const PRIVATE_FOLDER_MODE = 0o700;

/**
 What the program in the installed sandbox prints for one argument.

 @param argument - `--version` or `--licenses`

 @param env - Environment of the throwaway installation

 @returns its standard output

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 const version = await insideSandbox({ argument: '--version', env, },);
 ```
 */
async function insideSandbox(
  {
    argument,
    env,
  }: {
    readonly argument: string;
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<string> {
  /**
   The run inside the sandbox.
   */
  const run = await runProgram({
    file: 'flatpak',
    args: [
      'run',
      '--user',
      FLATPAK_APPLICATION_ID,
      argument,
    ],
    captureStdout: true,
    cwd: process.cwd(),
    env,
  },);
  if (run.status !== 0)
    throw new StepExitError(run.status,);
  return run.stdout;
}

/**
 Installs the built single file into a throwaway installation and starts the program in it: its version, its license
 notices, then its window.

 The installation, the home folder and the runtime folder are all new, under `RUNNER_TEMP`. The logs and the picture go
 into `RUNNER_TEMP/flatpak-start-out`.

 @throws {@link StepExitError} With the failing command's status, or 1 when a check failed

 @example
 ```ts
 await startBuiltBundle();
 ```
 */
export async function startBuiltBundle(): Promise<void> {
  /**
   Product version the program must print.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The runner's temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   Everything of the throwaway installation.
   */
  const throwaway = join(
    runnerTemp,
    'flatpak-start',
  );
  /**
   Folder the logs and the picture are kept in.
   */
  const out = join(
    runnerTemp,
    'flatpak-start-out',
  );
  /**
   The home folder of the throwaway person.
   */
  const home = join(
    throwaway,
    'home',
  );
  /**
   Their `XDG_RUNTIME_DIR`.
   */
  const runtime = join(
    throwaway,
    'runtime',
  );
  await rm(
    throwaway,
    {
      recursive: true,
      force: true,
    },
  );
  await Promise.all([
    home,
    runtime,
    out,
  ].map(async function make(folder: string,): Promise<void> {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  await chmod(
    runtime,
    PRIVATE_FOLDER_MODE,
  );
  /**
   Nothing of the runner's own installation, folders or settings.
   */
  const env = {
    HOME: home,
    XDG_CONFIG_HOME: join(
      home,
      '.config',
    ),
    XDG_DATA_HOME: join(
      home,
      '.local',
      'share',
    ),
    XDG_CACHE_HOME: join(
      home,
      '.cache',
    ),
    XDG_RUNTIME_DIR: runtime,
    FLATPAK_USER_DIR: join(
      throwaway,
      'installation',
    ),
  };
  // The command the release notes give, with no question asked: the runtime's repository comes from the file itself.
  await runProgramOrEnd({
    file: 'flatpak',
    args: [
      'install',
      '--user',
      '--noninteractive',
      resolve(BUILT_BUNDLE,),
    ],
    cwd: process.cwd(),
    env,
  },);
  await runProgramOrEnd({
    file: 'flatpak',
    args: [
      'info',
      '--user',
      FLATPAK_APPLICATION_ID,
    ],
    cwd: process.cwd(),
    env,
  },);
  /**
   What `--version` printed inside the sandbox.
   */
  const printed = withoutTrailingLineBreaks(await insideSandbox({
    argument: '--version',
    env,
  },),);
  say(printed,);
  if (printed !== `music-player ${version}`) {
    failWith({
      message: `::error::Expected 'music-player ${version}' from --version inside the Flatpak, got '${printed}'.`,
      status: 1,
    },);
  }
  /**
   Where what `--licenses` printed is kept.
   */
  const licensesPath = join(
    out,
    'licenses.txt',
  );
  await writeFile(
    licensesPath,
    await insideSandbox({
      argument: '--licenses',
      env,
    },),
    'utf8',
  );
  /**
   The status of the byte-for-byte comparison with the notices job's file.
   */
  const comparison = await runProgram({
    file: 'cmp',
    args: [
      noticesPathOf(version,),
      licensesPath,
    ],
    cwd: process.cwd(),
  },);
  if (comparison.status !== 0) {
    failWith({
      message: '::error::music-player --licenses inside the Flatpak does not print the notices the notices job wrote.',
      status: 1,
    },);
  }
  /**
   The crates the printed notices name.
   */
  const crates = checkDesktopNoticeCrates({
    text: await readFile(
      licensesPath,
      'utf8',
    ),
    additionalCrates: [],
  },);
  say(`--licenses printed the notices file, naming: ${crates}`,);
  await startWindow({
    home,
    runtime,
    out,
    env,
  },);
}
