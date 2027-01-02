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

 Taking over a dead owner's link, in this order (the Rust lock being written
 on another branch follows the same steps):

 1. Read the link; its owner is dead (or over one day in another
    namespace); its text is D. Pause at `beforeClaim`.
 2. Make a second link beside the first, exclusively, named from a digest
    of D and pointing at this process's owner text. If it is there already,
    its owner living means refuse as busy; its owner dead means repeat this
    step once with a digest of that dead text. Pause at `afterClaim`.
 3. Pause at `beforeCheck`. Read the first link again; unless it still
    says D, remove the second links held and begin again (step 1).
 4. Pause at `beforeReplace`. Rename a fresh link of this process over
    the first link in one atomic step. Pause at `beforeReleaseClaims`,
    then remove the second links held.

 Only who holds the second link for D may replace D, so a living holder's
 link is never moved or removed by anybody else (step 2's exclusivity
 decides the one taker; step 3 proves D was not replaced meanwhile).
 A taker killed between steps 2 and 4 leaves its second link, whose
 owner is dead, so the next taker claims a link for that dead text and
 goes on; the stale second link keeps the digest of the text it gated,
 so it blocks no other text.

 @module
 */

import {
  createHash,
  randomBytes,
} from 'node:crypto';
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
 Step of a takeover at which `beforeTakingOverALink` pauses a caller.
 */
export type RunCommitLockPauseStep =
  | 'beforeClaim'
  | 'afterClaim'
  | 'beforeCheck'
  | 'beforeReplace'
  | 'beforeReleaseClaims';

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

//region Takeover claim

/**
 Whether a link's owner may be taken over: it does not live, or its lock
 outlasted one day in another namespace.

 @param owner - parsed owner record of the link

 @param path - lock link, for its time

 @returns whether the next caller may take the link over
 */
async function ownerMayBeTakenOver({
  owner,
  path,
}: {
  readonly owner: {
    readonly namespaceId?: string;
    readonly pid: number;
    readonly startId: string;
  };
  readonly path: string;
},): Promise<boolean> {
  /**
   Whether the owner still lives, as far as this process can tell.
   */
  const alive = await ownerProcessIsAlive({
    ...(owner.namespaceId === undefined ? {} : { processNamespace: owner.namespaceId, }),
    pid: owner.pid,
    processStart: owner.startId,
  },);
  if (!alive)
    return true;
  /**
   Whether the lock outlived whatever its owner in another namespace could still hold.
   */
  const over = await foreignOwnerLockIsOver({
    ...((owner.namespaceId === undefined) ? {} : { namespaceId: owner.namespaceId, }),
    path,
  },);
  return over;
}

/**
 Path of the claim link gating one link text, named from its digest.

 @param lockDirectory - folder holding lock links

 @param name - machine name without mvm's prefix

 @param text - link text the claim gates

 @returns claim link path beside the lock link
 */
function claimPathOf({
  lockDirectory,
  name,
  text,
}: {
  readonly lockDirectory: string;
  readonly name: string;
  readonly text: string;
},): string {
  /**
   Digest naming the claim for this text.
   */
  const digest = createHash('sha256',)
    .update(text,)
    .digest('hex',);
  return join(
    lockDirectory,
    `.${name}.lock.claim-${digest}`,
  );
}

/**
 Removes claim links this process made, and no other.

 @param claims - claim paths this acquisition made

 @param ownerText - this process's owner text
 */
async function removeOwnClaims({
  claims,
  ownerText,
}: {
  readonly claims: readonly string[];
  readonly ownerText: string;
},): Promise<void> {
  await Promise.all(claims.map(async function removeOne(claimPath,): Promise<void> {
    try {
      if ((await readlink(claimPath,)) === ownerText)
        await unlink(claimPath,);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
    }
  },),);
}

//endregion Takeover claim

//region Lock

/**
 Acquires the local lock for one machine, or refuses when a live caller holds it.

 @param name - machine name without mvm's prefix

 @param lockDirectory - folder holding lock links, defaulting to mvm's data folder

 @param beforeTakingOverALink - pause at each takeover step, named in the module comment; a test holds a caller at one step while other callers try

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
  readonly beforeTakingOverALink?: (step: RunCommitLockPauseStep,) => Promise<void>;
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
  /**
   The held lock for this acquisition, removing only its own link.
   */
  const heldLock = (): RunCommitMachineLock => ({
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
  });
  /**
   Pause at one takeover step when a caller asked for a pause.
   */
  const pauseAt = async function pauseAt(step: RunCommitLockPauseStep,): Promise<void> {
    if (beforeTakingOverALink !== undefined)
      await beforeTakingOverALink(step,);
  };
  for (let attempt = 0; attempt < LOCK_ACQUIRE_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one bounded retry after removing a dead owner's link
      await symlink(
        ownerText,
        path,
      );
      return heldLock();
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
       Whether this link's owner may be taken over.
       */
      // oxlint-disable-next-line no-await-in-loop -- one liveness read per bounded attempt
      if (!(await ownerMayBeTakenOver({ owner, path, },)))
        throw new RunCommitMachineBusyError(name,);
      // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, once per bounded attempt
      await pauseAt('beforeClaim',);
      /**
       Claim links this acquisition holds, gating the text named by `claimFor`.
       */
      const claims: string[] = [];
      /**
       Text whose claim link gates the replacement, dead texts chained.
       */
      let claimFor = existing;
      /**
       Whether a claim link is held.
       */
      let claimed = false;
      for (let claimAttempt = 0; (claimAttempt < LOCK_ACQUIRE_ATTEMPTS) && (!claimed); claimAttempt += 1) {
        /**
         Claim link for the text currently gated.
         */
        const claimPath = claimPathOf({ lockDirectory, name, text: claimFor, },);
        try {
          // oxlint-disable-next-line no-await-in-loop -- one claim link per bounded claim attempt
          await symlink(
            ownerText,
            claimPath,
          );
          claims.push(claimPath,);
          claimed = true;
        }
        catch (claimError: unknown) {
          if (!(Error.isError(claimError,) && ('code' in claimError)
            && (claimError.code === 'EEXIST'))) {
            // oxlint-disable-next-line no-await-in-loop -- give up a claim this attempt made before failing
            await removeOwnClaims({ claims, ownerText, });
            throw claimError;
          }
          /**
           Text of the claim link already there.
           */
          let claimText = '';
          try {
            // oxlint-disable-next-line no-await-in-loop -- one read of the claim link per bounded claim attempt
            claimText = await readlink(claimPath,);
          }
          catch (readError: unknown) {
            if (Error.isError(readError,) && ('code' in readError)
              && (readError.code === 'ENOENT'))
              continue;
            throw readError;
          }
          /**
           Parsed claim owner, or unknown.
           */
          const claimOwner = parseOwnerText(claimText,);
          if ((claimOwner.kind === 'unknown')
            // oxlint-disable-next-line no-await-in-loop -- one liveness read per bounded claim attempt
            || (!(await ownerMayBeTakenOver({ owner: claimOwner, path: claimPath, },)))) {
            // oxlint-disable-next-line no-await-in-loop -- give up a claim this attempt made before refusing
            await removeOwnClaims({ claims, ownerText, });
            throw new RunCommitMachineBusyError(name,);
          }
          // The claim's owner is dead: gate on a claim for its text instead.
          claimFor = claimText;
        }
      }
      if (!claimed) {
        // oxlint-disable-next-line no-await-in-loop -- give up claims this attempt made before refusing
        await removeOwnClaims({ claims, ownerText, });
        throw new RunCommitMachineBusyError(name,);
      }
      // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, once per bounded attempt
      await pauseAt('afterClaim',);
      // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, once per bounded attempt
      await pauseAt('beforeCheck',);
      /**
       Text of the first link read again.
       */
      let current = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one re-read of the first link per bounded attempt
        current = await readlink(path,);
      }
      catch (readError: unknown) {
        if (Error.isError(readError,) && ('code' in readError)
          && (readError.code === 'ENOENT')) {
          // oxlint-disable-next-line no-await-in-loop -- give up the claims before beginning again
          await removeOwnClaims({ claims, ownerText, });
          continue;
        }
        throw readError;
      }
      if (current !== existing) {
        // oxlint-disable-next-line no-await-in-loop -- give up the claims before beginning again
        await removeOwnClaims({ claims, ownerText, });
        continue;
      }
      // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, once per bounded attempt
      await pauseAt('beforeReplace',);
      /**
       Fresh link of this process, renamed over the first link in one step.
       */
      const fresh = join(
        lockDirectory,
        `.${name}.lock.fresh-${token}`,
      );
      try {
        // oxlint-disable-next-line no-await-in-loop -- one fresh link per bounded attempt
        await symlink(
          ownerText,
          fresh,
        );
        // oxlint-disable-next-line no-await-in-loop -- one atomic replacement per bounded attempt
        await rename(
          fresh,
          path,
        );
      }
      catch (replaceError: unknown) {
        try {
          // oxlint-disable-next-line no-await-in-loop -- take the fresh link away before failing
          await unlink(fresh,);
        }
        catch (removeError: unknown) {
          if (!(Error.isError(removeError,) && ('code' in removeError)
            && (removeError.code === 'ENOENT')))
            throw removeError;
        }
        // oxlint-disable-next-line no-await-in-loop -- give up the claims before failing
        await removeOwnClaims({ claims, ownerText, });
        throw replaceError;
      }
      // oxlint-disable-next-line no-await-in-loop -- the pause a test asked for, once per bounded attempt
      await pauseAt('beforeReleaseClaims',);
      // oxlint-disable-next-line no-await-in-loop -- take the second links away once per bounded attempt
      await removeOwnClaims({ claims, ownerText, });
      return heldLock();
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
