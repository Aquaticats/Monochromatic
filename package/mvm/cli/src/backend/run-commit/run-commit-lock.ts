/**
 The per-machine lock that keeps two local `run-commit` calls from writing one
 standing machine's checkout at the same time.

 Holding the lock is an open file description with a kernel `flock` exclusive
 lock on `<name>.lock`. The kernel releases it when the process closes the file
 or dies, so a killed taker leaves no claim behind and the next caller starts
 at once. The lock file itself stays in place, and lock holders never unlink it:
 replacing the file would let two callers lock different inodes. The Rust lock
 in `package/mvm/cli-rust/src/gcloud/run_commit_lock.rs` uses the same file and
 the same kernel lock. The guest script also locks its checkout with `flock`,
 so callers on different hosts are kept apart there.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  constants,
  type FileHandle,
} from 'node:fs';
import {
  mkdir,
  open,
  unlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DATA_DIR, } from '../../config.ts';

//region Constants

/**
 Folder under mvm's data directory holding one lock file per machine.
 */
const LOCK_DIRECTORY_NAME = 'run-commit-locks';

/**
 Exit status `flock` reports when another open file description holds the lock.
 */
const FLOCK_CONFLICT_STATUS = 200;

//endregion Constants

//region Errors and type

/**
 A refusal raised when another live `run-commit` holds one machine's lock.
 */
export class RunCommitMachineBusyError extends Error {
  /**
   Creates the refusal naming the machine and what the caller can do.

   @param name - machine name without mvm's prefix
   */
  constructor(name: string,) {
    super(
      `mvm run-commit: machine ${name} is already running another command in this account; wait for that command to finish, or run this command with another \`--name\` (or another worktree); a caller that was killed leaves no lock that blocks the next call`,
    );
    this.name = 'RunCommitMachineBusyError';
  }
}

/**
 Step at which `beforeTakingTheLock` pauses a caller.
 */
export type RunCommitLockStep = 'beforeLock' | 'afterLock';

/**
 One held machine lock, disposed on scope exit.
 */
export type RunCommitMachineLock = AsyncDisposable & {
  /**
   Path of the lock file.
   */
  readonly path: string;
};

//endregion Errors and type

//region Kernel lock

/**
 Takes a non-blocking exclusive `flock` on an open file through util-linux
 `flock`, which inherits the open file description as standard input. The lock
 belongs to the inherited description, so it stays held on `handle` after the
 helper exits and the kernel drops it when `handle` closes or the process dies.

 @param handle - open file whose lifetime bounds the lock

 @returns whether the lock was taken; false means another description holds it

 @throws Error when `flock` cannot run or ends without taking or refusing the lock
 */
async function tryExclusiveLock(handle: FileHandle,): Promise<boolean> {
  /**
   The helper holding the lock on the shared open file description.
   */
  const child = spawn(
    'flock',
    [
      '--exclusive',
      '--nonblock',
      `--conflict-exit-code=${String(FLOCK_CONFLICT_STATUS,)}`,
      '0',
    ],
    {
      env: {},
      stdio: [
        handle.fd,
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   What the helper wrote on standard error.
   */
  const stderr: string[] = [];
  child.stderr.setEncoding('utf8',)
    .on(
    'data',
    function collect(chunk: string,) { stderr.push(chunk,); },
    );
  /**
   The helper's status and signal once it closed.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  const [status, signal,] = closed;
  if (status === FLOCK_CONFLICT_STATUS)
    return false;
  if (status === 0)
    return true;
  throw new Error(`flock could not lock the run-commit lock (status ${String(status,)}, signal ${String(signal,)}): ${stderr.join('',)}`,);
}

/**
 Opens the lock file for one name, replacing a symbolic link left by an older
 mvm whose owner record lived in its target.

 @param path - lock file path

 @returns the open file handle

 @throws Error when the file cannot be opened for a reason other than the old link
 */
async function openLockFile(path: string,): Promise<FileHandle> {
  for (let attempt = 0; attempt < 2; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one retry after replacing an old symbolic link
      return await open(
        path,
        constants.O_CREAT | constants.O_RDWR | constants.O_NOFOLLOW,
        0o600,
      );
    }
    catch (error: unknown) {
      if (
        (attempt === 0)
        && Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ELOOP')
      ) {
        // oxlint-disable-next-line no-await-in-loop -- remove the old link before retrying the open
        await unlink(path,);
        continue;
      }
      throw error;
    }
  }
  throw new Error(`run-commit lock file '${path}' could not be opened`,);
}

//endregion Kernel lock

//region Lock

/**
 Acquires the local lock for one machine, or refuses when a live caller holds it.

 @param name - machine name without mvm's prefix

 @param lockDirectory - folder holding lock files, defaulting to mvm's data folder

 @param beforeTakingTheLock - pause at each lock step, named in the module comment; a test holds a caller at one step while other callers try

 @returns the held lock, whose disposal closes the file and releases the lock

 @throws {@link RunCommitMachineBusyError} when a live caller holds the lock

 @example
 ```ts
 await using lock = await acquireRunCommitLock({ name: 'dev-01' });
 ```
 */
export async function acquireRunCommitLock({
  beforeTakingTheLock,
  name,
  lockDirectory = join(
    DATA_DIR,
    LOCK_DIRECTORY_NAME,
  ),
}: {
  readonly beforeTakingTheLock?: (step: RunCommitLockStep,) => Promise<void>;
  readonly name: string;
  readonly lockDirectory?: string;
},): Promise<RunCommitMachineLock> {
  await mkdir(
    lockDirectory,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Path of this machine's lock file.
   */
  const path = join(
    lockDirectory,
    `${name}.lock`,
  );
  /**
   Open description of the lock file; closing it releases the lock.
   */
  const handle = await openLockFile(path,);
  try {
    if (beforeTakingTheLock !== undefined)
      await beforeTakingTheLock('beforeLock',);
    if (!(await tryExclusiveLock(handle,)))
      throw new RunCommitMachineBusyError(name,);
    if (beforeTakingTheLock !== undefined)
      await beforeTakingTheLock('afterLock',);
  }
  catch (error: unknown) {
    await handle.close();
    throw error;
  }
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await handle.close();
    },
  };
}

/**
 Whether a live process holds the local lock for one machine or template. A
 lock that cannot be read is treated as held, so a disk it may name is left
 alone.

 @param name - machine or template name without mvm's prefix

 @param lockDirectory - folder holding lock files, defaulting to mvm's data folder

 @returns whether a live owner holds the lock

 @example
 ```ts
 const held = isRunCommitLockHeld({ name: 'wt-0123456789ab' });
 ```
 */
export async function isRunCommitLockHeld({
  name,
  lockDirectory = join(
    DATA_DIR,
    LOCK_DIRECTORY_NAME,
  ),
}: {
  readonly name: string;
  readonly lockDirectory?: string;
},): Promise<boolean> {
  /**
   Open description used once to ask the kernel whether the lock is free.
   */
  let handle: FileHandle;
  try {
    handle = await open(
      join(
        lockDirectory,
        `${name}.lock`,
      ),
      constants.O_RDWR | constants.O_NOFOLLOW,
    );
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    return true;
  }
  try {
    return !(await tryExclusiveLock(handle,));
  }
  catch {
    return true;
  }
  finally {
    await handle.close();
  }
}

//endregion Lock
