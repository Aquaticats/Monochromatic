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
} from 'node:fs';
import {
  mkdir,
  open,
  readlink,
  type FileHandle,
  unlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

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
 Exit status `flock` reports when another open file description holds the lock.
 */
const FLOCK_CONFLICT_STATUS = 200;

/**
 Attempts to open the lock file while an old lock link may be replaced.
 */
const LOCK_OPEN_ATTEMPTS = 3;

/**
 Error code of an operation whose target is gone.
 */
const NOT_FOUND_CODE = 'ENOENT';

/**
 Error code of a path that is not a symbolic link.
 */
const NOT_SYMLINK_CODE = 'EINVAL';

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
 Takes an exclusive `flock` on an open file through util-linux `flock`, which
 inherits the open file description as standard input. The lock belongs to the
 inherited description, so it stays held on `handle` after the helper exits and
 the kernel drops it when `handle` closes or the process dies.

 @param handle - open file whose lifetime bounds the lock

 @param nonblock - whether to refuse at once when another description holds the lock

 @returns whether the lock was taken; false means another description holds it

 @throws Error when `flock` cannot run or ends without taking or refusing the lock
 */
async function lockFile({
  handle,
  nonblock,
}: {
  readonly handle: FileHandle;
  readonly nonblock: boolean;
},): Promise<boolean> {
  /**
   The helper holding the lock on the shared open file description.
   */
  const child = spawn(
    'flock',
    [
      '--exclusive',
      ...(nonblock
        ? [
          '--nonblock',
          `--conflict-exit-code=${String(FLOCK_CONFLICT_STATUS,)}`,
        ]
        : []),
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
 Takes a non-blocking exclusive `flock` on an open file.

 @param handle - open file whose lifetime bounds the lock

 @returns whether the lock was taken; false means another description holds it
 */
async function tryExclusiveLock(handle: FileHandle,): Promise<boolean> {
  return await lockFile({
    handle,
    nonblock: true,
  },);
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
 Replaces an old symbolic-link lock with the plain lock file, if the old link
 has no living owner. A lock on the folder keeps two new callers from removing
 the link at once.

 @param name - machine name without mvm's prefix

 @param path - lock file path
 */
async function replaceOldLockLink({
  name,
  path,
}: {
  readonly name: string;
  readonly path: string;
},): Promise<void> {
  try {
    /**
     Target text of the old lock link.
     */
    const target = await readlink(path,);
    if (!(await oldLockLinkMayBeTakenOver({
      path,
      target,
    },)))
      throw new RunCommitMachineBusyError(name,);
  }
  catch (error: unknown) {
    if (errorCode(error,) !== NOT_FOUND_CODE)
      throw error;
    return;
  }
  /**
   Open folder holding the lock, whose own kernel lock serializes replacement.
   */
  await using folder = await open(
    dirname(path,),
    constants.O_RDONLY,
  );
  await lockFile({
    handle: folder,
    nonblock: false,
  },);
  try {
    /**
     Link target read again under the folder lock, after another caller may
     have replaced the link.
     */
    const current = await readlink(path,);
    if (!(await oldLockLinkMayBeTakenOver({
      path,
      target: current,
    },)))
      throw new RunCommitMachineBusyError(name,);
    await unlink(path,);
  }
  catch (error: unknown) {
    if (errorCode(error,) === NOT_SYMLINK_CODE)
      return;
    if (errorCode(error,) !== NOT_FOUND_CODE)
      throw error;
  }
}

/**
 Opens the lock file for one name, replacing a symbolic link left by an older
 mvm whose owner record lived in its target and has gone.

 @param path - lock file path

 @param name - machine name without mvm's prefix

 @returns the open file handle

 @throws {@link RunCommitMachineBusyError} when a living old-format holder owns the link
 */
async function openLockFile({
  name,
  path,
}: {
  readonly name: string;
  readonly path: string;
},): Promise<FileHandle> {
  for (let attempt = 0; attempt < LOCK_OPEN_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one open per bounded attempt after an old link is replaced
      return await open(
        path,
        constants.O_CREAT
          | constants.O_RDWR
          | constants.O_NOFOLLOW,
        LOCK_FILE_MODE,
      );
    }
    catch (error: unknown) {
      if (errorCode(error,) !== 'ELOOP')
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- one old-link check per bounded attempt
      await replaceOldLockLink({
        name,
        path,
      },);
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
  const handle = await openLockFile({
    name,
    path,
  },);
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
   Path of the lock file.
   */
  const path = join(
    lockDirectory,
    `${name}.lock`,
  );
  try {
    /**
     Open description used once to ask the kernel whether the lock is free.
     */
    await using handle = await open(
      path,
      constants.O_RDWR | constants.O_NOFOLLOW,
    );
    try {
      return !(await tryExclusiveLock(handle,));
    }
    catch (error: unknown) {
      if (Error.isError(error,))
        return true;
      throw error;
    }
  }
  catch (error: unknown) {
    return await heldByOldLinkOrError({
      error,
      path,
    },);
  }
}

/**
 Answers the held check when opening the lock file failed.

 @param error - failure of the open call

 @param path - lock file path

 @returns whether an old lock link holds the name, or true for any other failure
 */
async function heldByOldLinkOrError({
  error,
  path,
}: {
  readonly error: unknown;
  readonly path: string;
},): Promise<boolean> {
  if (errorCode(error,) === NOT_FOUND_CODE)
    return false;
  if (errorCode(error,) !== 'ELOOP')
    return true;
  try {
    /**
     Target text of the old symbolic-link lock.
     */
    const target = await readlink(path,);
    /**
     Owner record an old lock link names, or the unknown kind when unreadable.
     */
    const owner = parseOldLockOwner(target,);
    return (owner.kind === 'unknown') || (await oldLockOwnerIsAlive(owner,));
  }
  catch (readError: unknown) {
    return errorCode(readError,) !== NOT_FOUND_CODE;
  }
}

//endregion Lock
