/**
 The Windows runtime-check steps of `.github/actions/music-player-windows-tests/action.yml`: the PE file inspection,
 the PowerShell version checks, the missing-standard-handle checks and the console-colour and startup-failure checks.

 @module
 */

import {
  cp,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { cargoManifestVersion, } from './music-player-release-action-support.ts';
import { POWERSHELL_VERSION_SCRIPT, } from './music-player-windows-tests-powershell-version-script.ts';

/**
 The desktop crate folder the window steps ran in.
 */
const APP_FOLDER = join(
  process.cwd(),
  'package/music-player/desktop-app',
);

/**
 The source folder that holds the Python and PowerShell scripts beside this program.
 */
const SCRIPTS_FOLDER = import.meta.dirname;

//region Shared helpers

/**
 Runs one command and ends the step with its status when it fails.

 @param file - Program name, path or script path

 @param args - Arguments passed without a shell

 @param cwd - Folder the program runs in

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'python', args: ['--version',], cwd: APP_FOLDER, },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
    cwd = process.cwd(),
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd?: string;
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd,
  },);
}

/**
 Converts a path to a Windows path with `cygpath --windows`.

 @param path - The path to convert

 @returns `cygpath`'s output without trailing newlines

 @throws {@link StepExitError} With `cygpath`'s status when it failed

 @example
 ```ts
 const win = await windowsPath(path,);
 ```
 */
async function windowsPath(path: string,): Promise<string> {
  /**
   What `cygpath --windows` printed.
   */
  const result = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      path,
    ],
    captureStdout: true,
    cwd: APP_FOLDER,
  },);
  if (result.status !== 0)
    throw new StepExitError(result.status,);
  return withoutTrailingLineBreaks(result.stdout,);
}

/**
 Reads the debug executable path as a Windows path.

 @param target - The target triple whose debug executable is checked

 @returns The Windows path of the debug executable

 @throws {@link StepExitError} With `cygpath`'s status when it failed

 @example
 ```ts
 const exe = await debugExecutableWindowsPath('x86_64-pc-windows-msvc',);
 ```
 */
async function debugExecutableWindowsPath(target: string,): Promise<string> {
  return await windowsPath(join(
    APP_FOLDER,
    `target/${target}/debug/music-player.exe`,
  ),);
}

/**
 Reads the expected `--version` line from the desktop crate's `Cargo.toml`.

 @returns `music-player` and the manifest version

 @throws {@link Error} When `Cargo.toml` cannot be read

 @example
 ```ts
 const expected = await expectedVersionLine();
 ```
 */
async function expectedVersionLine(): Promise<string> {
  /**
   The manifest text.
   */
  const manifest = await readFile(
    join(
      APP_FOLDER,
      'Cargo.toml',
    ),
    'utf8',
  );
  return `music-player ${cargoManifestVersion(manifest,)}`;
}

//endregion Shared helpers

/**
 Installs pefile, lists the debug executable and inspects its PE subsystem and runtime imports, the "Inspect the PE file"
 step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await inspectWindowsPeFile();
 ```
 */
export async function inspectWindowsPeFile(): Promise<void> {
  /**
   The target triple whose debug executable is checked.
   */
  const target = requiredEnvironment('TARGET',);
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
    cwd: APP_FOLDER,
  },);
  /**
   The debug executable path relative to the desktop crate folder.
   */
  const exe = `target/${target}/debug/music-player.exe`;
  await programOrEnd({
    file: 'ls',
    args: [
      '-la',
      exe,
    ],
    cwd: APP_FOLDER,
  },);
  await programOrEnd({
    file: 'python',
    args: [
      join(
        SCRIPTS_FOLDER,
        'music-player-windows-tests-inspect-pe.py',
      ),
      exe,
    ],
    cwd: APP_FOLDER,
  },);
}

/**
 Runs the PowerShell and cmd.exe GUI-program version checks, the "Run the binary (--version, PowerShell and cmd.exe)"
 step.

 @throws {@link StepExitError} With the script's status

 @example
 ```ts
 await runPowerShellVersionChecks();
 ```
 */
export async function runPowerShellVersionChecks(): Promise<void> {
  /**
   The script encoded as UTF-16 little-endian base64, the form PowerShell’s `-EncodedCommand` option reads.
   */
  const encoded = Buffer.from(
    POWERSHELL_VERSION_SCRIPT,
    'utf16le',
  )
    .toString('base64',);
  await programOrEnd({
    file: 'pwsh',
    args: [
      '-NoProfile',
      '-EncodedCommand',
      encoded,
    ],
    cwd: APP_FOLDER,
  },);
}

/**
 Runs the missing-standard-handle checks against a real Windows console, the "Run the binary with missing standard
 handles against a real console" step.

 The player opens a folder of music there and leaves its cache folder in it, so it gets a copy: the checkout's own
 `fixture` folder is what the tests after this step read.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await runMissingStandardHandlesChecks();
 ```
 */
export async function runMissingStandardHandlesChecks(): Promise<void> {
  /**
   The target triple whose debug executable is checked.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The copy of the fixture folder the player opens.
   */
  const music = join(
    runnerTemp,
    'music-player-fixture-copy',
  );
  await cp(
    join(
      APP_FOLDER,
      'fixture',
    ),
    music,
    { recursive: true, },
  );
  await programOrEnd({
    file: 'python',
    args: [
      join(
        SCRIPTS_FOLDER,
        'music-player-windows-tests-missing-standard-handles.py',
      ),
      await debugExecutableWindowsPath(target,),
      await expectedVersionLine(),
      await windowsPath(runnerTemp,),
      await windowsPath(music,),
    ],
    cwd: APP_FOLDER,
  },);
}

/**
 Runs the console-colour and startup-failure message checks against real Windows consoles, the "Check console colors and
 the startup failure message" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await runConsoleColorChecks();
 ```
 */
export async function runConsoleColorChecks(): Promise<void> {
  /**
   The target triple whose debug executable is checked.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  await programOrEnd({
    file: 'python',
    args: [
      join(
        SCRIPTS_FOLDER,
        'music-player-windows-tests-console-colors-startup-failure.py',
      ),
      await debugExecutableWindowsPath(target,),
      await windowsPath(runnerTemp,),
    ],
    cwd: APP_FOLDER,
  },);
}
