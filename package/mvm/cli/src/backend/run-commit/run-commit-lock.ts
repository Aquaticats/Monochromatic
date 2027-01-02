/**
 The per-machine lock that keeps two local `run-commit` calls from writing one
 standing machine's checkout at the same time.

 Holding the lock is an open file description with a kernel `flock` exclusive
 lock on `<name>.held`. The kernel releases it when the process closes the file
 or dies, so a killed taker leaves no claim behind and the next caller starts
 at once. The lock file itself stays in place, and lock holders never unlink it:
 replacing the file would let two callers lock different inodes. The Rust lock
 in `package/mvm/cli-rust/src/gcloud/run_commit_lock.rs` uses the same file and
 the same kernel lock. The guest script also locks its checkout with `flock`,
 so callers on different hosts are kept apart there.

 Today's program never writes `<name>.lock`. Before it takes a name it reads a
 `<name>.lock` symbolic link an older mvm left there and refuses while that
 link's owner lives, so an older and today's program rent side by side. That
 look at `<name>.lock` can go when no worktree older than today is left.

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
} from 'node:fs';
import {
  lstat,
  mkdir,
  open,
  readdir,
  readlink,
  type FileHandle,
  unlink,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import { DATA_DIR, } from '../../config.ts';
import {
  oldLockLinkMayBeTakenOver,
  oldLockOwnerIsAlive,
  parseOldLockOwner,
} from './run-commit-lock-old-link.ts';

//region Constants

/**
 Folder under mvm's data directory holding one lock file per machine.
 */
const LOCK_DIRECTORY_NAME = 'run-commit-locks';

/**
 Ending of the lock file today's program holds one name with.
 */
const HELD_LOCK_SUFFIX = '.held';

/**
 Ending of the symbolic-link lock an older mvm wrote for one name.
 */
const OLD_LOCK_SUFFIX = '.lock';

/**
 Exit status `flock` reports when another open file description holds the lock.
 */
const FLOCK_CONFLICT_STATUS = 200;

/**
 Attempts to open and lock one name's lock file: a sweep may unlink the file
 between the open and the lock, so the taker opens the fresh file again.
 */
const LOCK_OPEN_ATTEMPTS = 3;

/**
 Error code of an operation whose target is gone.
 */
const NOT_FOUND_CODE = 'ENOENT';

/**
 Error code of a path that is not a symbolic link.
 */
const NOT_A_SYMLINK_CODE = 'EINVAL';

/**
 Permission bits of a newly created lock file, readable and writable by its owner alone.
 */
const LOCK_FILE_MODE = 0o600;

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
  child.stderr
    ?.setEncoding('utf8',)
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
  /**
   The helper's exit status and termination signal.
   */
  const [status, signal,] = closed;
  if (status === FLOCK_CONFLICT_STATUS)
    return false;
  if (status === 0)
    return true;
  throw new Error(`flock could not lock the run-commit lock (status ${String(status,)}, signal ${String(signal,)}): ${stderr.join('',)}`,);
}

/**
 Error code carried by a failed filesystem call.

 @param error - caught value

 @returns the code, or empty text when the value carries none
 */
function errorCode(error: unknown,): string {
  if (!(Error.isError(error,)))
    return '';
  if (!('code' in error))
    return '';
  /**
   The error's code value, if it carries one.
   */
  const { code, } = error;
  if (!((typeof code) === 'string'))
    return '';
  return code;
}

/**
 Whether the named path is still the open file the handle holds.

 @param handle - open description of the lock file

 @param path - named path of the lock file

 @returns whether the path names the same file; false when the path is gone

 @throws Error when the path cannot be read for another reason
 */
async function pathIsSameFile({
  handle,
  path,
}: {
  readonly handle: FileHandle;
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     Metadata of the open handle and of the path standing now.
     */
    const [opened, named,] = await Promise.all([
      handle.stat({ bigint: true, },),
      lstat(path, { bigint: true, },),
    ],);
    return (opened.dev === named.dev) && (opened.ino === named.ino);
  }
  catch (error: unknown) {
    if (errorCode(error,) === NOT_FOUND_CODE)
      return false;
    throw error;
  }
}

/**
 Whether an older mvm's symbolic-link lock at one path holds the name, judged
 by `refuseWhen` on its target text. A plain file or an absent path holds no
 name, so it holds nobody up.

 @param path - `<name>.lock` path

 @param refuseWhen - judge of the link target text, answering whether it holds the name

 @returns whether the link holds the name, or the path could not be read plainly
 */
async function oldLockLinkHoldsName({
  path,
  refuseWhen,
}: {
  readonly path: string;
  readonly refuseWhen: (target: string,) => Promise<boolean>;
},): Promise<boolean> {
  try {
    return await refuseWhen(await readlink(path,),);
  }
  catch (error: unknown) {
    /**
     Error code of the failed read.
     */
    const code = errorCode(error,);
    return (code !== NOT_FOUND_CODE) && (code !== NOT_A_SYMLINK_CODE);
  }
}

/**
 Whether an older mvm's symbolic-link lock counts as held for one name.

 @param path - `<name>.lock` path

 @returns whether the link's owner lives, or the path could not be read plainly
 */
async function oldLockLinkIsHeld(path: string,): Promise<boolean> {
  return await oldLockLinkHoldsName({
    path,
    refuseWhen: async function ownerLives(target,): Promise<boolean> {
      /**
       Owner record the old link target names, or the unknown kind.
       */
      const owner = parseOldLockOwner(target,);
      return (owner.kind === 'unknown') || (await oldLockOwnerIsAlive(owner,));
    },
  },);
}

/**
 Whether an older mvm's symbolic-link lock refuses a new taker of one name.

 @param path - `<name>.lock` path

 @returns whether the link holds the name, or the path could not be read plainly
 */
async function oldLockLinkRefusesNewTaker(path: string,): Promise<boolean> {
  return await oldLockLinkHoldsName({
    path,
    refuseWhen: async function mayNotBeTakenOver(target,): Promise<boolean> {
      return !(await oldLockLinkMayBeTakenOver({
        path,
        target,
      },));
    },
  },);
}

/**
 Opens and locks the held lock file of one name, retrying when a sweep unlinked
 the file after this taker opened it.

 @param beforeTakingTheLock - pause hook of a test

 @param name - machine name without mvm's prefix

 @param path - `<name>.held` path

 @returns the locked open handle

 @throws {@link RunCommitMachineBusyError} when another live caller holds the lock
 */
async function lockHeldFile({
  beforeTakingTheLock,
  name,
  path,
}: {
  readonly beforeTakingTheLock?: (step: RunCommitLockStep,) => Promise<void>;
  readonly name: string;
  readonly path: string;
},): Promise<FileHandle> {
  for (let attempt = 0; attempt < LOCK_OPEN_ATTEMPTS; attempt += 1) {
    /**
     Open description of the lock file; closing it releases the lock.
     */
    const handle = await open(
      path,
      constants.O_CREAT
        | constants.O_RDWR
        | constants.O_NOFOLLOW,
      LOCK_FILE_MODE,
    );
    try {
      if ((attempt === 0) && (beforeTakingTheLock !== undefined))
        await beforeTakingTheLock('beforeLock',);
      if (!(await tryExclusiveLock(handle,)))
        throw new RunCommitMachineBusyError(name,);
      if (!(await pathIsSameFile({
        handle,
        path,
      },))) {
        await handle.close();
        continue;
      }
      if (beforeTakingTheLock !== undefined)
        await beforeTakingTheLock('afterLock',);
      return handle;
    }
    catch (error: unknown) {
      await handle.close();
      throw error;
    }
  }
  throw new Error(`run-commit lock file '${path}' could not be locked`,);
}

//endregion Kernel lock

//region Sweep

/**
 Frees `<name>.held` lock files older than a day that no caller holds. A file a
 caller holds, or one younger than a day, stays.

 @param lockDirectory - folder holding lock files, defaulting to mvm's data folder

 @param nowMs - current time in milliseconds since the Unix epoch, defaulting to now

 @example
 ```ts
 await sweepStaleRunCommitLocks({ nowMs: Date.now() });
 ```
 */
export async function sweepStaleRunCommitLocks({
  lockDirectory = join(
    DATA_DIR,
    LOCK_DIRECTORY_NAME,
  ),
  nowMs = Date.now(),
}: {
  readonly lockDirectory?: string;
  readonly nowMs?: number;
} = {},): Promise<void> {
  /**
   Names of the entries standing in the lock folder.
   */
  const entries = await readdir(lockDirectory,)
    .catch(function absent(error: unknown,): readonly string[] {
      if (errorCode(error,) === NOT_FOUND_CODE)
        return [];
      throw error;
    },);
  for (const entry of entries) {
    if (!entry.endsWith(HELD_LOCK_SUFFIX,))
      continue;
    /**
     Path of one held lock file.
     */
    const path = join(
      lockDirectory,
      entry,
    );
    try {
      // oxlint-disable-next-line no-await-in-loop -- one stale lock file is locked and removed before the next
      await using handle = await open(
        path,
        constants.O_RDWR | constants.O_NOFOLLOW,
      );
      // oxlint-disable-next-line no-await-in-loop -- the stale lock file is locked before it is removed
      if (!(await tryExclusiveLock(handle,)))
        continue;
      /**
       Metadata of the opened file, whose time is when the lock file last changed.
       */
      // oxlint-disable-next-line no-await-in-loop -- the opened file's time is read before it is removed
      const opened = await handle.stat();
      if ((nowMs - opened.mtimeMs) <= MS_PER_DAY)
        continue;
      // oxlint-disable-next-line no-await-in-loop -- the opened file is checked against the path before it is removed
      if (!(await pathIsSameFile({
        handle,
        path,
      },)))
        continue;
      // oxlint-disable-next-line no-await-in-loop -- the stale lock file is removed before the next
      await unlink(path,);
    }
    catch (error: unknown) {
      if (errorCode(error,) !== NOT_FOUND_CODE)
        throw error;
    }
  }
}

//endregion Sweep

//region Lock

/**
 Acquires the local lock for one machine, or refuses when a live caller holds it.
 The lock file is `<name>.held`; a `<name>.lock` link an older mvm left is
 respected while its owner lives and never replaced.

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
  if (await oldLockLinkRefusesNewTaker(join(
    lockDirectory,
    `${name}${OLD_LOCK_SUFFIX}`,
  ),))
    throw new RunCommitMachineBusyError(name,);
  /**
   Path of this machine's held lock file.
   */
  const path = join(
    lockDirectory,
    `${name}${HELD_LOCK_SUFFIX}`,
  );
  /**
   Locked open description of the lock file; closing it releases the lock.
   */
  const handle = await lockHeldFile({
    ...((beforeTakingTheLock === undefined) ? {} : { beforeTakingTheLock, }),
    name,
    path,
  },);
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
  if (await oldLockLinkIsHeld(join(
    lockDirectory,
    `${name}${OLD_LOCK_SUFFIX}`,
  ),))
    return true;
  /**
   Path of the held lock file.
   */
  const path = join(
    lockDirectory,
    `${name}${HELD_LOCK_SUFFIX}`,
  );
  try {
    /**
     Open description used once to ask the kernel whether the lock is free.
     */
    await using handle = await open(
      path,
      constants.O_RDWR | constants.O_NOFOLLOW,
    );
    /**
     Whether the lock was free for this probe.
     */
    const free = await tryExclusiveLock(handle,);
    return (!free) || (!(await pathIsSameFile({
      handle,
      path,
    },)));
  }
  catch (error: unknown) {
    return errorCode(error,) !== NOT_FOUND_CODE;
  }
}

//endregion Lock
