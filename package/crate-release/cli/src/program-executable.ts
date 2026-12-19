import { constants, } from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import {
  homedir,
  } from 'node:os';
import {
  dirname,
  isAbsolute,
  join,
  resolve,
} from 'node:path';

import { CrateReleaseError, } from './error.ts';

//region Executable lookup

/**
 Whether one candidate is a regular executable file.

 @param path - candidate path

 @returns true when the file exists and can be executed
 */
async function isExecutableFile(path: string,): Promise<boolean> {
  try {
    /**
     Metadata of the candidate path.
     */
    const metadata = await stat(path,);
    if (!metadata.isFile()) {
      return false;
    }
    await access(
      path,
      constants.X_OK,
    );
    return true;
  }
  catch {
    return false;
  }
}

/**
 Directories where the platform installs system programs without a runner's PATH.

 @returns absolute candidate directories
 */
function systemProgramDirectories(): string[] {
  const directories = [
    '/usr/local/bin',
    '/usr/bin',
    '/bin',
  ];
  if (process.platform === 'darwin') {
    directories.push('/opt/homebrew/bin', '/opt/local/bin',);
  }
  return directories;
}

/**
 Find one program in the checkout's own exposure links before the system directories,
 never through the runner's PATH.

 @param program - program name or path

 @param cwd - working directory of the call

 @returns absolute executable path

 @throws CrateReleaseError when no candidate is executable
 */
export async function resolveProgramExecutable({
  program,
  cwd,
}: {
  readonly program: string;
  readonly cwd: string;
},): Promise<string> {
  if (isAbsolute(program,) || program.includes('/',)
    || program.includes('\\',)) {
    return program;
  }
  if (program === 'node') {
    return process.execPath;
  }
  const candidates: string[] = [];
  /**
   Current directory while walking to the checkout root.
   */
  let directory = resolve(cwd,);
  for (;;) {
    candidates.push(join(
      directory,
      '.cache',
      'chromapm-bin',
      program,
    ),);
    /**
     Parent directory of the current one.
     */
    const parent = dirname(directory,);
    if (parent === directory) {
      break;
    }
    directory = parent;
  }
  if (program === 'cargo') {
    /**
     Cargo home the toolchain declares.
     */
    const cargoHome = process.env.CARGO_HOME ?? join(
      homedir(),
      '.cargo',
    );
    candidates.push(join(
      cargoHome,
      'bin',
      'cargo',
    ),);
  }
  for (const systemDirectory of systemProgramDirectories()) {
    candidates.push(join(
      systemDirectory,
      program,
    ),);
  }
  for (const candidate of candidates) {
    if (await isExecutableFile(candidate,)) {
      return candidate;
    }
  }
  throw new CrateReleaseError(
    `Could not find ${program} for ${cwd}: it is not in the checkout's .cache/chromapm-bin exposure directory or the system program directories.`,
  );
}

//endregion Executable lookup
