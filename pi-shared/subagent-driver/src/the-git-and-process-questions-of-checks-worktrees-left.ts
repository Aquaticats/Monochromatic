/**
 The small questions a landing asks about a checks worktree an earlier landing left: whether its folder is there, whether the
 landing process the folder's name or record names is alive, the folders a records folder holds, and a Git refusal trimmed to
 one line.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import { basename, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { withoutTerminalColors, } from './landing-report.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The prefix of the worktree one landing's checks run in.
 */
const CHECKS_WORKTREE_PREFIX = 'landing-checks-';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How many trailing characters of a refused removal's reason line are kept.
 */
const REMOVAL_REASON_CHARACTERS = 260;

/**
 Says whether a process number names a process that is still there.

 @param pid - the process number

 @returns whether the process exists

 @example
 ```ts
 const alive = processIsAlive(1,);
 ```
 */
export function processIsAlive(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error) {
    // ESRCH says no process has that number; any other failure leaves the question open, which is read as alive rather than
    // taken as permission to remove another landing's worktree.
    return errorCodeOf(error,) !== 'ESRCH';
  }
}

/**
 Says whether a path is a folder that is still there.

 @param folder - the path to look at

 @returns whether it is a folder

 @example
 ```ts
 const there = await folderIsThere('/repo/.claude/worktrees/landing-checks-1-a',);
 ```
 */
export async function folderIsThere(folder: string,): Promise<boolean> {
  try {
    return (await stat(folder,)).isDirectory();
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Reads the landing process number a checks worktree folder's name carries.

 @param worktree - the checks worktree folder

 @returns the process number, when the name carries one

 @example
 ```ts
 const pid = landingPidOf({ worktree: '/repo/.claude/worktrees/landing-checks-123-a', });
 ```
 */
export function landingPidOf({ worktree, }: { readonly worktree: string },): { readonly pid?: number } {
  /**
   The worktree folder's name.
   */
  const name = basename(worktree,);
  if (!name.startsWith(CHECKS_WORKTREE_PREFIX,)) {
    return {};
  }
  /**
   The name after the checks worktree prefix.
   */
  const rest = name.slice(CHECKS_WORKTREE_PREFIX.length,);
  /**
   Where the process number ends.
   */
  const dash = rest.indexOf('-',);
  if (dash === (-1)) {
    return {};
  }
  /**
   The process number as written.
   */
  const written = rest.slice(
    0,
    dash,
  );
  if (!isDigitsOnly(written,)) {
    return {};
  }
  /**
   The process number.
   */
  const pid = Number(written,);
  return (Number.isSafeInteger(pid,) && (pid > 0)) ? { pid, } : {};
}

/**
 Trims a Git refusal to one line for a report.

 @param answered - what the command printed

 @returns the trimmed last part, without terminal colour codes

 @example
 ```ts
 const reason = refusalTextOf({ answered: { status: 1, stdout: '', stderr: 'refused\n', }, });
 ```
 */
export function refusalTextOf({ answered, }: {
  readonly answered: {
    readonly stdout: string;
    readonly stderr: string;
  };
},): string {
  return withoutTerminalColors(`${answered.stdout}${answered.stderr}`,)
    .trim()
    .split('\n',)
    .join(' | ')
    .slice(-REMOVAL_REASON_CHARACTERS,);
}

/**
 Lists a folder's entries, answering no entries when the folder is not there.

 @param folder - the folder to list

 @returns its entry names

 @example
 ```ts
 const entries = await entriesOrNothingIn('/repo/.git/landing-checks-worktrees-left',);
 ```
 */
export async function entriesOrNothingIn(folder: string,): Promise<string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}
