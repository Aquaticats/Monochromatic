/**
 Finding the file a program word names, the way a shell's exec lookup finds it.

 @module
 */

import { constants, } from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { isErrnoException, } from './errors.ts';

/**
 One outcome value together with whether it succeeded.
 */
export type Outcome<T> =
  | {
    readonly ok: true;
    readonly value: T
  }
    | {
      readonly ok: false;
      readonly failure: string
    };


/**
 Reports why a file path cannot be used as a program,
 or success when it can.

 @param candidate - Absolute candidate path.

 @param word - Word the caller gave, for the diagnostic.

 @returns Success, or why the path is not a runnable regular file.

 @example
 ```ts
 await checkProgramFile({ candidate: '/usr/bin/curl', word: 'curl' });
 ```
 */
export async function checkProgramFile(
  {
    candidate,
    word,
  }: {
    readonly candidate: string;
    readonly word: string;
  },
): Promise<Outcome<undefined>> {
  try {
    if (!(await stat(candidate,)).isFile())
      return {
        ok: false,
        failure: `${word} is not a regular file`,
      };
  }
  catch (error) {
    if (isErrnoException(error,) && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR')))
      return {
        ok: false,
        failure: `no such file: ${word}`,
      };
    return {
      ok: false,
      failure: `could not read ${word}: ${String(error,)}`,
    };
  }
  try {
    await access(
      candidate,
      constants.X_OK,
    );
  }
  catch (error) {
    return {
      ok: false,
      failure: `${word} is not executable: ${String(error,)}`,
    };
  }
  return {
    ok: true,
    value: undefined,
  };
}

/**
 Finds the file a word names the way a shell's exec lookup does.

 @param word - Program word to resolve.

 @param searchPath - `PATH` value searched for a bare word.

 @param cwd - Working directory relative paths resolve against.

 @returns Candidate path, or why no candidate exists.

 @example
 ```ts
 await findProgramCandidate({ word: 'curl', searchPath: '/usr/bin', cwd: '/' });
 ```
 */
export async function findProgramCandidate(
  {
    word,
    searchPath,
    cwd,
  }: {
    readonly word: string;
    readonly searchPath: string;
    readonly cwd: string;
  },
): Promise<Outcome<string>> {
  if (word.includes('/',)) {
    /**
     Absolute path of an explicit path or relative word.
     */
    const candidate = resolve(
      cwd,
      word,
    );
    /**
     Whether the explicit path is a runnable regular file.
     */
    const usable = await checkProgramFile({
      candidate,
      word,
    },);
    if (!usable.ok)
      return usable;
    return {
      ok: true,
      value: candidate,
    };
  }
  /**
   Directories the shell would search,
   with an empty entry naming the working directory.
   */
  const directories = searchPath.split(':',);
  /**
   Candidate file and usability outcome of every directory,
   kept in search order.
   */
  const checked = await Promise.all(directories.map(async function checkDirectory(directory,): Promise<{
    readonly candidate: string;
    readonly outcome: Outcome<undefined>;
  }> {
    /**
     Directory spelling with an empty entry read as the working directory.
     */
    const directoryPath = directory === '' ? cwd : resolve(
      cwd,
      directory,
    );
    /**
     Candidate file in this directory.
     */
    const candidate = join(
      directoryPath,
      word,
    );
    return {
      candidate,
      outcome: await checkProgramFile({
        candidate,
        word,
      },),
    };
  },),);
  /**
   First candidate that can run.
   */
  const winner = checked.find(function usable({ outcome, },): boolean {
    return outcome.ok;
  },);
  if ((winner !== undefined)
    && winner.outcome
      .ok)
    return {
      ok: true,
      value: winner.candidate,
    };
  /**
   First candidate that exists but failed for a reason worth reporting.
   */
  const failed = checked.find(function failedForReason({ outcome, },): boolean {
    return (!outcome.ok) && (!outcome.failure
      .startsWith('no such file',));
  },);
  if ((failed !== undefined) && (!failed.outcome
    .ok))
    return {
      ok: false,
      failure: failed.outcome
        .failure,
    };
  return {
    ok: false,
    failure: `${word} not found in PATH`,
  };
}
