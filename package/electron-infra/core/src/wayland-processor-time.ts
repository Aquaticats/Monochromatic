/**
 Reads the processor time of every process in one process group from Linux's scheduler counts.

 Electron's window runs as several processes: the main process, a renderer, the GPU process and helpers. Summing the
 first field of every live thread's `schedstat` answers processor time those processes spent on a processor, not time
 they spent waiting to be scheduled, so a loaded machine stretches it far less than the clock. The group is the app's
 main process number, which `spawn(..., { detached: true })` makes its process group id.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';

//region Constants

/**
 Nanoseconds in a millisecond, since the scheduler counts in nanoseconds.
 */
const NANOSECONDS_PER_MILLISECOND = 1_000_000;

/**
 Linux's process filesystem, where process groups and scheduler counts are read.
 */
const PROC_FOLDER = '/proc';

/**
 Absence of a process group in a malformed `/proc/<pid>/stat` line.
 */
const NOT_A_PROCESS_GROUP: unique symbol = Symbol('malformed proc stat line lacked its group id',);

/**
 Absence of a process number from the process group asked for.
 */
const NOT_IN_THE_PROCESS_GROUP: unique symbol = Symbol('proc entry belongs to a different group id',);

//endregion Constants

//region Errors

/**
 Thrown when the processor time of a process group cannot be read from `/proc`.
 */
export class NoProcessGroupProcessorTimeError extends Error {
  /**
   Builds the error naming the process group whose processor time was unreadable.

   @param pgid - process group whose processor time was asked for
   */
  constructor({ pgid, }: { readonly pgid: number; },) {
    super(`No processor time could be read for process group ${String(pgid,)} from ${PROC_FOLDER}`,);
    this.name = 'NoProcessGroupProcessorTimeError';
  }
}

//endregion Errors

//region Reading the group's processor time

/**
 Whether a read failed because the process or thread it named ended first, an absence `/proc` reports as `ENOENT`
 or `ESRCH`.

 @param error - caught value of a `/proc` read

 @returns whether the named process or thread is gone

 @example
 ```ts
 isProcessDisappearedError({ error: Object.assign(new Error('gone'), { code: 'ESRCH' }) }); // true
 ```
 */
function isProcessDisappearedError({ error, }: { readonly error: unknown; },): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ESRCH'));
}

/**
 Parses the process group id out of one process's `/proc/<pid>/stat` text.

 The command name sits in parentheses and may hold spaces or parentheses, so the fields after the last closing
 parenthesis are the ones read.

 @param stat - text of `/proc/<pid>/stat`

 @returns the process group id, or nothing when the text has too few fields

 @example
 ```ts
 processGroupOfStat({ stat: '123 (a b) S 1 123 123 0' }); // 123
 ```
 */
function processGroupOfStat({ stat, }: { readonly stat: string; },): number | typeof NOT_A_PROCESS_GROUP {
  /**
   Where the command name ends.
   */
  const commandEnd = stat.lastIndexOf(')',);
  if (commandEnd === (-1)) return NOT_A_PROCESS_GROUP;
  /**
   Fields after the command name, starting with the process state; the kernel separates them with single spaces.
   */
  const fields = stat.slice(commandEnd + 2,)
    .trim()
    .split(' ',);
  /**
   The process group id, the third field after the command name.
   */
  const group = Number(fields[2],);
  return Number.isSafeInteger(group,) ? group : NOT_A_PROCESS_GROUP;
}

/**
 Lists the live processes of one process group.

 @param pgid - process group id

 @returns process numbers whose group is `pgid`

 @example
 ```ts
 await processNumbersOfGroup({ pgid: 123 });
 ```
 */
async function processNumbersOfGroup({ pgid, }: { readonly pgid: number; },): Promise<readonly number[]> {
  /**
   Every entry of the process filesystem.
   */
  const entries = await readdir(
    PROC_FOLDER,
    { withFileTypes: true, },
  );
  /**
   Candidate process numbers, since only numeric entries are processes.
   */
  const candidates = entries
    .flatMap(function processNumber(entry,): readonly number[] {
      if (!entry.isDirectory()) return [];
      /**
       Entry name read as a positive whole number, `NaN` or another non-number for entries such as `self`.
       */
      const number = Number(entry.name,);
      return (Number.isSafeInteger(number,) && (number > 0)) ? [number,] : [];
    },);
  /**
   Each candidate that still lives and belongs to the group.
   */
  const members = await Promise.all(candidates.map(async function groupOf(pid,): Promise<number | typeof NOT_IN_THE_PROCESS_GROUP> {
    try {
      /**
       The process's stat text.
       */
      const stat = await readFile(
        `${PROC_FOLDER}/${String(pid,)}/stat`,
        'utf8',
      );
      return (processGroupOfStat({ stat, },) === pgid) ? pid : NOT_IN_THE_PROCESS_GROUP;
    }
    catch (error: unknown) {
      // A process can end between the folder listing and this read.
      if (!isProcessDisappearedError({ error, },)) throw error;
      return NOT_IN_THE_PROCESS_GROUP;
    }
  },),);
  return members.filter(function isMember(pid,): pid is number {
    return pid !== NOT_IN_THE_PROCESS_GROUP;
  },);
}

/**
 Reads the processor time one process's live threads have used, in nanoseconds.

 @param pid - process number

 @returns nanoseconds over every live thread, or zero when none could be read

 @example
 ```ts
 await nanosecondsOfProcess({ pid: 123 });
 ```
 */
async function nanosecondsOfProcess({ pid, }: { readonly pid: number; },): Promise<number> {
  /**
   Folder holding one folder per live thread.
   */
  const threadsFolder = `${PROC_FOLDER}/${String(pid,)}/task`;
  try {
    /**
     The live thread numbers.
     */
    const threads = await readdir(threadsFolder,);
    /**
     Each thread's first `schedstat` field, the nanoseconds it spent on a processor.
     */
    const perThread = await Promise.all(threads.map(async function nanosecondsOfThread(thread,): Promise<number> {
      try {
        /**
         The three counts of one thread.
         */
        const counts = await readFile(
          `${threadsFolder}/${thread}/schedstat`,
          'utf8',
        );
        /**
         Nanoseconds on a processor, the first number of the line.
         */
        const nanoseconds = Number(counts.slice(
          0,
          counts.indexOf(' ',),
        ),);
        return Number.isFinite(nanoseconds,) ? nanoseconds : 0;
      }
      catch (error: unknown) {
        // A thread can end between the folder listing and this read.
        if (!isProcessDisappearedError({ error, },)) throw error;
        return 0;
      }
    },),);
    return perThread.reduce(
      function add(
        total: number,
        one: number,
      ): number {
        return total + one;
      },
      0,
    );
  }
  catch (error: unknown) {
    // The process can end between the group listing and this read.
    if (!isProcessDisappearedError({ error, },)) throw error;
    return 0;
  }
}

/**
 Reads the processor time spent so far by every live thread of every live process in one process group.

 @param pgid - process group id, the main process number of a detached spawn

 @returns milliseconds of processor time over the group's live processes and threads

 @throws NoProcessGroupProcessorTimeError when no live process or scheduler count of the group could be read

 @example
 ```ts
 const ms = await processorMsOfProcessGroup({ pgid: child.pid });
 ```
 */
export async function processorMsOfProcessGroup({ pgid, }: { readonly pgid: number; },): Promise<number> {
  /**
   Live processes of the group.
   */
  const pids = await processNumbersOfGroup({ pgid, },);
  /**
   Each process's live threads' processor time, in nanoseconds.
   */
  const perProcess = await Promise.all(pids.map(async function nanosecondsOfProcessGroupMember(pid,): Promise<number> {
    return await nanosecondsOfProcess({ pid, },);
  },),);
  /**
   Sum over the group's live processes and threads.
   */
  const totalNanoseconds = perProcess.reduce(
    function add(
      total: number,
      one: number,
    ): number {
      return total + one;
    },
    0,
  );
  if (totalNanoseconds <= 0) throw new NoProcessGroupProcessorTimeError({ pgid, },);
  return totalNanoseconds / NANOSECONDS_PER_MILLISECOND;
}

//endregion Reading the group's processor time
