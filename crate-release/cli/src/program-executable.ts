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
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    return false;
  }
}

/**
 Directories where the platform installs system programs without a runner's PATH.

 @returns absolute candidate directories
 */
function systemProgramDirectories(): string[] {
  /**
   Directories searched on every platform.
   */
  const directories = [
    '/usr/local/bin',
    '/usr/bin',
    '/bin',
  ];
  if (process.platform === 'darwin') {
    directories.push(
      '/opt/homebrew/bin',
      '/opt/local/bin',
    );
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

 @example
 ```ts
 await resolveProgramExecutable({ program: 'cargo', cwd: '/repo/package/a' });
 ```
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
  /**
   Candidate executable paths in lookup order.
   */
  const candidates: string[] = (function checkoutCandidates(): string[] {
    /**
     Paths walked from the working directory to the checkout root.
     */
    const directories: string[] = [];
    /**
     Current directory while walking to the checkout root.
     */
    let directory = resolve(cwd,);
    for (;;) {
      directories.push(directory,);
      /**
       Parent directory of the current one.
       */
      const parent = dirname(directory,);
      if (parent === directory) {
        break;
      }
      directory = parent;
    }
    return directories.map(function candidate(folder: string,): string {
      return join(
        folder,
        '.cache',
        'chromapm-bin',
        program,
      );
    },);
  })();
  if (program === 'cargo') {
    /**
     Environment that names the Cargo home folder.
     */
    const { CARGO_HOME, } = process.env;
    if (CARGO_HOME === undefined) {
      candidates.push(join(
        homedir(),
        '.cargo',
        'bin',
        'cargo',
      ),);
    }
    else {
      candidates.push(join(
        CARGO_HOME,
        'bin',
        'cargo',
      ),);
    }
  }
  for (const systemDirectory of systemProgramDirectories()) {
    candidates.push(join(
      systemDirectory,
      program,
    ),);
  }
  /**
   Whether each candidate is executable, in candidate order.
   */
  const answers = await Promise.all(candidates.map(async function checkCandidate(candidate: string,) {
    return await isExecutableFile(candidate,);
  },),);
  /**
   Index of the first executable candidate.
   */
  const foundIndex = answers.indexOf(true,);
  if (foundIndex !== (-1)) {
    /**
     Executable path found among the candidates.
     */
    const executable = candidates[foundIndex];
    if (executable !== undefined) {
      return executable;
    }
  }
  throw new CrateReleaseError(
    `Could not find ${program} for ${cwd}: it is not in the checkout's .cache/chromapm-bin exposure directory or the system program directories.`,
  );
}

//endregion Executable lookup
