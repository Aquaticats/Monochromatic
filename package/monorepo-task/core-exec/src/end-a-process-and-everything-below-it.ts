/**
 Ends a process with everything below it: its whole process group and every process below it that left that group.

 The group is stopped before the processes are listed, so that none of it starts another between the listing and the
 end.

 Imports only `node:` modules, because the runner starts from its source where nothing is installed.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { promisify, } from 'node:util';

/**
 Whether processes are grouped here, which Windows does not do.
 */
export const HAS_GROUPS: boolean = process.platform !== 'win32';

/**
 How long a program's output may stay open after the program and its group are gone. Nothing is left to write then, so it
 ends at once unless a process outside the group holds it, and this wait is what keeps that process from holding the run.
 */
export const HELD_OUTPUT_MILLISECONDS = 10_000;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Tells whether a signal was refused because its process has already ended.
 It asks for this one code itself: the shared guards on error codes are a package,
 and nothing is installed where the runner starts.

 @param error - value a catch received

 @returns true when the value carries the code for a process that does not exist
 */
function saysTheProcessHasEnded(error: unknown,): boolean {
  return ((typeof error) === 'object') && (error !== null)
    && ('code' in error)
    && (error.code === 'ESRCH');
}

/**
 Tells what a failed process listing left to say why it failed.

 @param error - what the listing rejected with

 @returns the listing's standard error when it wrote one, else the caught value as text
 */
function listingFailureText(error: unknown,): string {
  if (
    ((typeof error) === 'object') && (error !== null)
      && ('stderr' in error)
      && ((typeof error.stderr) === 'string')
      && (error.stderr !== '')
  ) return error.stderr;
  return String(error,);
}

/**
 Sends a signal to one process, or to a whole group when the number is negative.

 A refusal is told and passed over, never thrown: a group whose processes have all ended can still be answered with one
 (macOS answers `EPERM`), and ending a test file must not end the run.

 @param target - process number, or the negated number of a group

 @param signal - what is sent

 @returns false when nothing took the signal

 @example
 ```ts
 signalIfThere({ target: -child.pid, signal: 'SIGKILL', });
 ```
 */
export function signalIfThere({
  target,
  signal,
}: {
  readonly target: number;
  readonly signal: NodeJS.Signals;
},): boolean {
  try {
    process.kill(
      target,
      signal,
    );
    return true;
  }
  catch (error) {
    // Already gone is the ordinary answer, so it says nothing.
    if (!saysTheProcessHasEnded(error,)) {
      console.error(`cannot send ${signal} to process ${String(target,)}: ${String(error,)}`,);
    }
    return false;
  }
}

/**
 Numbers of every process below one, whatever group it moved to, while its parents live.

 @param root - process number the descent starts at

 @returns the numbers, none when `ps` cannot be asked, which the caller's group kill still covers

 @example
 ```ts
 const below = await descendantsOf(child.pid);
 ```
 */
async function descendantsOf(root: number,): Promise<readonly number[]> {
  try {
    /**
     Every process and its parent. These two columns print no arguments and no environment.
     */
    const listing = await execFileAsync(
      'ps',
      [
        '-A',
        '-o',
        'pid=,ppid=',
      ],
      { encoding: 'utf8', },
    );
    /**
     Children by parent.
     */
    const children = new Map<number, number[]>();
    for (const line of listing.stdout
      .split('\n',)) {
      /**
       The process and its parent on this line, whose columns are padded with spaces.
       */
      const [pid, parent,] = line.split(' ',)
        .filter(function isNumber(word,) {
          return word !== '';
        },)
        .map(Number,);
      if ((pid === undefined) || (parent === undefined)) continue;
      /**
       The parent's other children.
       */
      const siblings = children.get(parent,);
      if (siblings === undefined) {
        children.set(
          parent,
          [pid,],
        );
      }
      else {
        siblings.push(pid,);
      }
    }
    /**
     Numbers found, read while it grows.
     */
    const found = [root,];
    for (const parent of found) found.push(...(children.get(parent,) ?? []),);
    return found.slice(1,);
  }
  catch (error) {
    console.error(`cannot list processes, so only the group of ${String(root,)} is ended: ${listingFailureText(error,)}`,);
    return [];
  }
}

/**
 Ends a program's process and everything it started, such as a test file's or a task's.

 The group is stopped before the processes are listed, so that none of it starts another between the listing and the
 end.

 @param pid - the program's process number, which is also its group's

 @example
 ```ts
 await endEverythingOf(child.pid);
 ```
 */
export async function endEverythingOf(pid: number,): Promise<void> {
  if (!HAS_GROUPS) {
    /**
     The tree kill, which Windows needs instead of a signal to a group.
     */
    const child = spawn(
      'taskkill',
      [
        '/t',
        '/f',
        '/pid',
        String(pid,),
      ],
      { stdio: 'inherit', },
    );
    try {
      await once(
        child,
        'close',
      );
    }
    catch (error) {
      console.error(`cannot end process ${String(pid,)} with its tree: ${String(error,)}`,);
    }
    return;
  }
  signalIfThere({
    target: -pid,
    signal: 'SIGSTOP',
  },);
  /**
   Processes that left the group, found while their parents still stand.
   */
  const below = await descendantsOf(pid,);
  signalIfThere({
    target: -pid,
    signal: 'SIGKILL',
  },);
  for (const descendant of below) {
    signalIfThere({
      target: descendant,
      signal: 'SIGKILL',
    },);
  }
}
