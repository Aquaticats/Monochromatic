/**
 One JSON state file shared by the parallel invocations of a stand-in: each
 change reads the current file, applies itself, and writes the whole file under
 one lock, so no invocation overwrites a change another made meanwhile.

 The lock is a hard link placed atomically from a file that already holds the
 holding process's number, so a stand-in a test ended with a signal leaves no
 empty lock that blocks the next one.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  link,
  lstat,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

import { LAST_RESORT_MS, } from './fixture.test-limits-values.ts';

/**
 Milliseconds between two tries of the lock file.
 */
const LOCK_RETRY_MS = 2;

/**
 Path of the lock file beside a state file.

 @param path - path of the state file

 @returns path of its lock
 */
function lockPathOf(path: string,): string {
  return `${path}.lock`;
}

/**
 Whether the process named in a lock file still stands.

 @param pid - process number the lock names

 @returns whether the process answers a signal check
 */
function processStands(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    return !(Error.isError(error,) && ('code' in error)
      && (error.code === 'ESRCH'));
  }
}

/**
 Removes a lock whose holding process is gone or whose contents were cut off
 before a process number was written.

 @param lockPath - path of the lock file
 */
async function removeStaleLock(lockPath: string,): Promise<void> {
  try {
    /**
     The lock file read, whose identity the removal checks again.
     */
    const before = await lstat(lockPath,);
    /**
     Contents of the lock file.
     */
    const text = await readFile(
      lockPath,
      'utf8',
    );
    /**
     Process number the lock names, or not a whole positive number when the
     file was cut off.
     */
    const pid = Number(text.trim(),);
    if (Number.isSafeInteger(pid,)
      && (pid > 0)
      && processStands(pid,))
      return;
    /**
     The lock file as it stands just before its removal.
     */
    const after = await lstat(lockPath,);
    if ((after.ino !== before.ino) || (after.dev !== before.dev))
      return;
    await rm(
      lockPath,
      { force: true, },
    );
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
}

/**
 One held state file lock, released when its scope ends.
 */
type StateFileLock = {
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Acquires one state file's lock.

 @param giveUpMs - longest to wait for the lock, defaulting to the last resort

 @param path - path of the state file

 @returns the held lock

 @throws Error when the lock is still held at the last-resort bound
 */
async function acquireStateFileLock({
  giveUpMs = LAST_RESORT_MS,
  path,
}: {
  readonly giveUpMs?: number;
  readonly path: string;
},): Promise<StateFileLock> {
  /**
   Lock file this holder creates and removes.
   */
  const lockPath = lockPathOf(path,);
  /**
   Complete owner file linked into place, so a holder killed while it is made
   leaves either no lock or a lock that names it.
   */
  const claimPath = `${lockPath}.${randomUUID()}.claim`;
  await writeFile(
    claimPath,
    String(process.pid,),
    {
      mode: 0o600,
    },
  );
  /**
   Claim file removed when this acquisition ends, leaving only the lock link.
   */
  await using _claim = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        claimPath,
        { force: true, },
      );
    },
  };
  /**
   When waiting for the lock gives up.
   */
  const deadline = Date.now() + giveUpMs;
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one try of the lock per turn
      await link(
        claimPath,
        lockPath,
      );
      return {
        async [Symbol.asyncDispose](): Promise<void> {
          await rm(lockPath,);
        },
      };
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'EEXIST')))
        throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- a lock whose holder is gone is cleared before the next try
    await removeStaleLock(lockPath,);
    if (Date.now() >= deadline)
      throw new Error(`the state file lock stayed held to its deadline: ${lockPath}`,);
    // oxlint-disable-next-line no-await-in-loop -- the pause between tries
    await delay(LOCK_RETRY_MS,);
  }
}

/**
 Writes one whole JSON state file in one atomic rename.

 @param path - path of the state file

 @param value - value the file holds
 */
async function writeJsonAtomic({
  path,
  value,
}: {
  readonly path: string;
  readonly value: unknown;
},): Promise<void> {
  /**
   Temporary path beside the state file.
   */
  const temporaryPath = `${path}.${randomUUID()}.tmp`;
  await writeFile(
    temporaryPath,
    JSON.stringify(value,),
  );
  await rename(
    temporaryPath,
    path,
  );
}

/**
 Reads one JSON state file under its lock, applies a change, and writes the
 result back before releasing the lock.

 @param giveUpMs - longest to wait for the lock, defaulting to the last resort

 @param path - path of the state file

 @param read - reads the current state file, answering the empty state when absent

 @param change - applies this invocation's change to the current state and answers the state to write and what to return

 @returns what `change` answered

 @example
 ```ts
 const hangs = await changeJsonStateFile({ change, path, read });
 ```
 */
export async function changeJsonStateFile<State, Result>({
  giveUpMs,
  path,
  read,
  change,
}: {
  readonly giveUpMs?: number;
  readonly path: string;
  readonly read: () => Promise<State>;
  readonly change: (current: State,) => readonly [
    State,
    Result,
  ];
},): Promise<Result> {
  /**
   Held lock that keeps this change whole.
   */
  await using _lock = await acquireStateFileLock({
    ...(giveUpMs === undefined ? {} : { giveUpMs, }),
    path,
  },);
  /**
   State as it stands now, under the lock.
   */
  const current = await read();
  /**
   State to write and what to return.
   */
  const [next, result,] = change(current,);
  if (next !== current)
    await writeJsonAtomic({
      path,
      value: next,
    },);
  return result;
}

/**
 Replaces one JSON state file under its lock.

 @param path - path of the state file

 @param value - value the file holds

 @example
 ```ts
 await writeJsonStateFile({ path, value: { disks: [] } });
 ```
 */
export async function writeJsonStateFile({
  path,
  value,
}: {
  readonly path: string;
  readonly value: unknown;
},): Promise<void> {
  /**
   Held lock that keeps this replacement whole.
   */
  await using _lock = await acquireStateFileLock({ path, },);
  await writeJsonAtomic({
    path,
    value,
  },);
}
