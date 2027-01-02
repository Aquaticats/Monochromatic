/**
 Owner records and takeover claim links for the per-machine `run-commit`
 lock in `run-commit-lock.ts`, whose module comment gives the takeover
 steps these helpers serve.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  lstat,
  readlink,
  unlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import {
  ownerProcessIsAlive,
  readProcessNamespace,
} from '../process-owner.ts';

//region Constants

/**
 Number of space-separated fields in a lock link target.
 */
const OWNER_FIELD_COUNT = 4;

/**
 Separator inside the token field before the owner's process namespace, kept
 there so older readers of exactly four fields still read the token.
 */
export const OWNER_NAMESPACE_SEPARATOR = '@ns=';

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

//region Owner identity

/**
 One parsed lock owner record, or the statement that a text is not one.
 */
export type ParsedLockOwner = {
  readonly kind: 'owner';
  readonly namespaceId?: string;
  readonly pid: number;
  readonly startId: string;
  readonly token: string;
} | { readonly kind: 'unknown'; };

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

 @example
 ```ts
 parseOwnerText('mvm-run-commit-lock pid=42 start=1 token=abc');
 ```
 */
export function parseOwnerText(target: string,): ParsedLockOwner {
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

/**
 Whether a link's owner may be taken over: it does not live, or its lock
 outlasted one day in another namespace.

 @param owner - parsed owner record of the link

 @param path - lock link, for its time

 @returns whether the next caller may take the link over

 @example
 ```ts
 await ownerMayBeTakenOver({ owner: { pid: 42, startId: '1', }, path: 'dev-01.lock', });
 ```
 */
export async function ownerMayBeTakenOver({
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

//endregion Owner identity

//region Takeover claim

/**
 Path of the claim link gating one link text, named from its digest.

 @param lockDirectory - folder holding lock links

 @param name - machine name without mvm's prefix

 @param text - link text the claim gates

 @returns claim link path beside the lock link

 @example
 ```ts
 claimPathOf({ lockDirectory: 'locks', name: 'dev-01', text: 'dead text', });
 ```
 */
export function claimPathOf({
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

 @example
 ```ts
 await removeOwnClaims({ claims: [], ownerText: 'own text', });
 ```
 */
export async function removeOwnClaims({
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
