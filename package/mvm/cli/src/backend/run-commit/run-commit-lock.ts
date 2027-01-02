/**
 The per-machine lock that keeps two local `run-commit` calls from writing one
 standing machine's checkout at the same time.

 A lock is an atomic symbolic link whose target holds the owner's process id,
 process start id, a fresh token and the process namespace the owner lives in,
 so a complete owner record exists from the moment the link appears. A link
 whose owner is gone is removed by the next caller, which is how a caller killed
 in the middle does not block the next call for good. An owner in another
 process namespace counts as alive: its process id means another process here,
 or none. The next run takes such a lock over after one day, when the machine of
 its run has been ended by the provider. The guest script also locks its checkout with `flock`, so callers on
 different hosts are kept apart there and the kernel releases that lock when the
 guest process dies.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  lstat,
  mkdir,
  readlink,
  rename,
  symlink,
  unlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import { DATA_DIR, } from '../../config.ts';
import {
  ownerProcessIsAlive,
  readProcessNamespace,
  readProcessStartId,
} from '../process-owner.ts';

//region Constants

/**
 Folder under mvm's data directory holding one lock link per machine.
 */
const LOCK_DIRECTORY_NAME = 'run-commit-locks';

/**
 Bytes in a lock's random token.
 */
const LOCK_TOKEN_BYTES = 16;

/**
 Attempts to create a lock after removing a dead owner's link.
 */
const LOCK_ACQUIRE_ATTEMPTS = 3;

/**
 Number of space-separated fields in a lock link target.
 */
const OWNER_FIELD_COUNT = 4;

/**
 Separator inside the token field before the owner's process namespace, kept
 there so older readers of exactly four fields still read the token.
 */
const OWNER_NAMESPACE_SEPARATOR = '@ns=';

/**
 How long the lock of an owner in another process namespace keeps the next run
 waiting. Nothing here can tell whether that owner still lives, and a sandbox
 that was killed never comes back to remove its link. After one day its provider
 has ended the machine of that run
 (`GCLOUD_ONE_COMMAND_DELETE_AFTER` in `../gcloud/one-command-end.ts`), so
 there is nothing left the lock could guard.
 */
const FOREIGN_OWNER_LOCK_LASTS_MS: number = MS_PER_DAY;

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
 One held machine lock, disposed on scope exit.
 */
export type RunCommitMachineLock = AsyncDisposable & {
  /**
   Path of the symbolic link holding the lock.
   */
  readonly path: string;
};

//endregion Errors and type

//region Owner identity

/**
 Whether a lock whose owner lives in another process namespace is older than any
 machine of its run, so the next run may take it over.

 @param namespaceId - owner process namespace, absent for an older lock

 @param path - lock link

 @returns whether the link may be taken over; an owner of this namespace is judged by its process alone
 */
async function foreignOwnerLockIsOver({
  namespaceId,
  path,
}: {
  readonly namespaceId?: string;
  readonly path: string;
},): Promise<boolean> {
  if ((namespaceId === undefined) || (namespaceId === (await readProcessNamespace())))
    return false;
  try {
    /**
     The link itself, whose time is the one its owner made it at.
     */
    const link = await lstat(path,);
    return (Date.now() - link.mtimeMs) > FOREIGN_OWNER_LOCK_LASTS_MS;
  }
  catch (error: unknown) {
    // The owner removed its link in the meantime, so the next try makes one.
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return true;
    throw error;
  }
}

/**
 Whether a lock link target holds a complete owner record.

 @param target - text the symbolic link points at

 @returns the owner parts, or the statement that the target is not one
 */
function parseOwnerText(target: string,): {
  readonly kind: 'owner';
  readonly namespaceId?: string;
  readonly pid: number;
  readonly startId: string;
  readonly token: string;
} | { readonly kind: 'unknown'; } {
  /**
   Space-separated owner fields.
   */
  const parts = target.split(' ',);
  if (parts.length !== OWNER_FIELD_COUNT)
    return { kind: 'unknown', };
  /**
   The tag and fields of the owner record, in order.
   */
  const [tag, pidField, startField, tokenField,] = parts;
  if ((tag !== 'mvm-run-commit-lock')
    || (pidField === undefined)
    || (startField === undefined)
    || (tokenField === undefined)
    || (!pidField.startsWith('pid=',))
    || (!startField.startsWith('start=',))
    || (!tokenField.startsWith('token=',)))
    return { kind: 'unknown', };
  /**
   Parsed owner process id.
   */
  const pid = Number(pidField.slice('pid='.length,),);
  if ((!Number.isSafeInteger(pid,)) || (pid <= 0))
    return { kind: 'unknown', };
  /**
   Token text with the optional namespace suffix.
   */
  const tokenText = tokenField.slice('token='.length,);
  /**
   Where the namespace suffix begins, or minus one when this lock has none.
   */
  const namespaceAt = tokenText.indexOf(OWNER_NAMESPACE_SEPARATOR,);
  /**
   Where the token identifier ends before an optional namespace suffix.
   */
  const tokenEnd = namespaceAt === (-1) ? tokenText.length : namespaceAt;
  /**
   Token identifier without the namespace suffix.
   */
  const token = tokenText.slice(
    0,
    tokenEnd,
  );
  return {
    kind: 'owner',
    ...((namespaceAt === (-1))
      ? {}
      : { namespaceId: tokenText.slice(namespaceAt + OWNER_NAMESPACE_SEPARATOR.length,), }),
    pid,
    startId: startField.slice('start='.length,),
    token,
  };
}

//endregion Owner identity

//region Lock

/**
 Acquires the local lock for one machine, or refuses when a live caller holds it.

 @param name - machine name without mvm's prefix

 @param lockDirectory - folder holding lock links, defaulting to mvm's data folder

 @param beforeTakingOverALink - pause reached after deciding a link's owner is gone and before taking its link over; a test holds a caller there while another caller makes its own link

 @returns the held lock, whose disposal removes the link

 @throws {@link RunCommitMachineBusyError} when a live caller holds the lock

 @example
 ```ts
 await using lock = await acquireRunCommitLock({ name: 'dev-01' });
 ```
 */
export async function acquireRunCommitLock({
  beforeTakingOverALink,
  name,
  lockDirectory = join(
    DATA_DIR,
    LOCK_DIRECTORY_NAME,
  ),
}: {
  readonly beforeTakingOverALink?: () => Promise<void>;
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
   Path of this machine's lock link.
   */
  const path = join(
    lockDirectory,
    `${name}.lock`,
  );
  /**
   Fresh token identifying this acquisition.
   */
  const token = randomBytes(LOCK_TOKEN_BYTES,)
    .toString('hex',);
  /**
   This process's start id, empty when unavailable.
   */
  const startId = await readProcessStartId(process.pid,);
  /**
   This process's namespace identity, empty when unavailable.
   */
  const namespaceId = await readProcessNamespace();
  /**
   Owner text the symbolic link points at.
   */
  const ownerText = `mvm-run-commit-lock pid=${String(process.pid,)} start=${startId} token=${token}${namespaceId === '' ? '' : `${OWNER_NAMESPACE_SEPARATOR}${namespaceId}`}`;
  for (let attempt = 0; attempt < LOCK_ACQUIRE_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one bounded retry after removing a dead owner's link
      await symlink(
        ownerText,
        path,
      );
      return {
        path,
        async [Symbol.asyncDispose](): Promise<void> {
          try {
            /**
             Current target of the link, to remove only this holder's own link.
             */
            const current = await readlink(path,);
            if (current !== ownerText)
              return;
            await unlink(path,);
          }
          catch (error: unknown) {
            if (!(Error.isError(error,) && ('code' in error)
              && (error.code === 'ENOENT')))
              throw error;
          }
        },
      };
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'EEXIST')))
        throw error;
      /**
       Existing lock's target.
       */
      let existing = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one read of the existing link per bounded attempt
        existing = await readlink(path,);
      }
      catch (readError: unknown) {
        if (Error.isError(readError,) && ('code' in readError)
          && (readError.code === 'ENOENT'))
          continue;
        throw readError;
      }
      /**
       Parsed owner record, or unknown.
       */
      const owner = parseOwnerText(existing,);
      if (owner.kind === 'unknown')
        throw new RunCommitMachineBusyError(name,);
      /**
       Namespace the owner recorded, for the two questions about it.
       */
      const ownerNamespace = (owner.namespaceId === undefined) ? {} : { namespaceId: owner.namespaceId, };
      /**
       Whether the owner still lives, as far as this process can tell.
       */
      // oxlint-disable-next-line no-await-in-loop -- one liveness read per bounded attempt
      const alive = await ownerProcessIsAlive({
        ...(owner.namespaceId === undefined ? {} : { processNamespace: owner.namespaceId, }),
        pid: owner.pid,
        processStart: owner.startId,
      },);
      /**
       Whether the lock outlived whatever its owner in another namespace could still hold.
       */
      // oxlint-disable-next-line no-await-in-loop -- one read of the link's time per bounded attempt
      const over = await foreignOwnerLockIsOver({
        ...ownerNamespace,
        path,
      },);
      if (alive && (!over))
        throw new RunCommitMachineBusyError(name,);
      if (beforeTakingOverALink !== undefined)
        // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, reached once per bounded attempt
        await beforeTakingOverALink();
      /**
       Own spare name the link moves to, so the move itself decides whose link it was.
       */
      const spare = join(
        lockDirectory,
        `.${name}.lock.taken-${String(attempt,)}-${token}`,
      );
      try {
        // oxlint-disable-next-line no-await-in-loop -- one move of the link per bounded attempt
        await rename(
          path,
          spare,
        );
      }
      catch (moveError: unknown) {
        if (Error.isError(moveError,) && ('code' in moveError)
          && (moveError.code === 'ENOENT'))
          continue;
        throw moveError;
      }
      /**
       Text of the link the move carried, read from the spare name.
       */
      let moved = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one read of the moved link per bounded attempt
        moved = await readlink(spare,);
      }
      catch (readError: unknown) {
        if (Error.isError(readError,) && ('code' in readError)
          && (readError.code === 'ENOENT'))
          continue;
        throw readError;
      }
      if (moved === existing) {
        // The dead owner's link, now ours to delete: the next attempt makes our own.
        try {
          // oxlint-disable-next-line no-await-in-loop -- remove the moved dead link once per bounded attempt
          await unlink(spare,);
        }
        catch (removeError: unknown) {
          if (!(Error.isError(removeError,) && ('code' in removeError)
            && (removeError.code === 'ENOENT')))
            throw removeError;
        }
        continue;
      }
      /**
       Another holder's link was moved: put a link with its text back at once, then leave the spare copy.
       */
      try {
        // oxlint-disable-next-line no-await-in-loop -- put the moved link back at once, once per bounded attempt
        await symlink(
          moved,
          path,
        );
      }
      catch (putBackError: unknown) {
        if (!(Error.isError(putBackError,) && ('code' in putBackError)
          && (putBackError.code === 'EEXIST')))
          throw putBackError;
      }
      try {
        // oxlint-disable-next-line no-await-in-loop -- remove the spare copy once per bounded attempt
        await unlink(spare,);
      }
      catch (removeError: unknown) {
        if (!(Error.isError(removeError,) && ('code' in removeError)
          && (removeError.code === 'ENOENT')))
          throw removeError;
      }
    }
  }
  throw new RunCommitMachineBusyError(name,);
}

/**
 Whether a live process holds the local lock for one machine or template. A
 lock that cannot be read is treated as held, so a disk it may name is left
 alone.

 @param name - machine or template name without mvm's prefix

 @param lockDirectory - folder holding lock links, defaulting to mvm's data folder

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
  try {
    /**
     Target text of the lock link.
     */
    const target = await readlink(join(
      lockDirectory,
      `${name}.lock`,
    ),);
    /**
     Parsed owner record, or unknown.
     */
    const owner = parseOwnerText(target,);
    if (owner.kind === 'unknown')
      return true;
    return await ownerProcessIsAlive({
      ...(owner.namespaceId === undefined ? {} : { processNamespace: owner.namespaceId, }),
      pid: owner.pid,
      processStart: owner.startId,
    },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    return true;
  }
}

//endregion Lock
