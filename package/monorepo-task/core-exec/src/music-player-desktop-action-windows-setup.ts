/**
 Builds the Inno Setup installer beside the plain Windows program and hands it to the smoke test.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { join, resolve, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import { smokeTestWindowsSetup, } from './music-player-desktop-action-windows-setup-smoke.ts';

/**
 Folder name Inno Setup used on the GitHub Windows images.
 */
const INNO_SETUP_FOLDER = 'Inno Setup 6';

/**
 Inno Setup compiler file name inside its folder.
 */
const INNO_SETUP_COMPILER = 'ISCC.exe';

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
 Finds the Inno Setup compiler installed on the runner, without pinning a release: the GitHub Windows images carry
 Inno Setup 6 for both x64 and arm64, and the official current 6.7.4 and 7.1.1 releases are not needed for this script.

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
  const override = process.env.ISCC_PATH ?? '';
  /**
   The program folders Windows can put Inno Setup under.
   */
  const programFolders = [
    process.env['ProgramFiles(x86)'] ?? '',
    process.env.ProgramFiles ?? '',
    process.env.ProgramW6432 ?? '',
    'C:\\Program Files (x86)',
    'C:\\Program Files',
  ].filter(function isText(folder: string,): boolean {
    return folder !== '';
  },);
  /**
   The explicit override first when set, then every program folder's compiler.
   */
  const candidates = [
    ...(override === '' ? [] : [override,]),
    ...programFolders.map(function compilerUnder(folder: string,): string {
      return join(
        folder,
        INNO_SETUP_FOLDER,
        INNO_SETUP_COMPILER,
      );
    },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- the folder order matters only when several copies exist, so they are checked in order. */
  for (const candidate of candidates) {
    if (await pathExists(candidate,)) {
      return candidate;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return failWith({
    message: `::error::Inno Setup's ${INNO_SETUP_COMPILER} was not found. Looked in: ${candidates.join(', ',)}. The GitHub Windows images install Inno Setup 6 under Program Files (x86); set ISCC_PATH only when running this step elsewhere.`,
    status: 1,
  },);
}

/**
 Builds the preprocessor arguments for one architecture's installer.

 @param sourceExe - The plain program to embed
 @param outputDir - Folder the setup is written to
 @param outputBaseFilename - Setup file name without `.exe`
 @param target - Rust target triple the plain program was built for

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
 Builds the Windows setup file beside the checked plain program and runs its silent install, start, removal and settings
 checks.

 @param plainExecutable - The staged plain executable to embed
 @param version - Product version
 @param arch - Architecture word in the staged file names
 @param target - Rust target triple the plain executable was built for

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
  await smokeTestWindowsSetup({
    setupAsset,
    setupBaseName,
    version,
    runnerTemp,
  },);
  return setupAsset;
}
