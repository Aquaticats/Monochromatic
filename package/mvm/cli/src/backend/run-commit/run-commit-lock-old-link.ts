/**
 Owner records of the symbolic-link lock an older mvm kept at `<name>.lock`.
 Read only to tell whether a link of that format still has a live owner, so a
 newer program treats a living holder's lock as busy and a dead link as free.

 @module
 */

import {
  lstat,
  readlink as readFileLink,
} from 'node:fs/promises';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import {
  ownerProcessIsAlive,
  readProcessNamespace,
} from '../process-owner.ts';

//region Constants

/**
 Number of space-separated fields in an old lock link target.
 */
const OLD_OWNER_FIELD_COUNT = 4;

/**
 Error code of an absent old lock link.
 */
const OLD_LOCK_NOT_FOUND_CODE = 'ENOENT';

/**
 Error code of an old lock path that is no symbolic link.
 */
const OLD_LOCK_NOT_A_SYMLINK_CODE = 'EINVAL';

/**
 Separator inside the token field before the owner's process namespace.
 */
const OLD_OWNER_NAMESPACE_SEPARATOR = '@ns=';

/**
 How long an old link whose owner lives in another process namespace keeps the
 next run waiting, matching the program that wrote it.
 */
const FOREIGN_OWNER_LOCK_LASTS_MS = MS_PER_DAY;

//endregion Constants

//region Old owner record

/**
 Owner record read from an old lock link target.
 */
export type OldLockOwner = {
  readonly kind: 'owner';
  readonly namespaceId?: string;
  readonly pid: number;
  readonly startId: string;
};

/**
 One parsed old lock owner record, or the statement that a text is not one.
 */
export type ParsedOldLockOwner = OldLockOwner | { readonly kind: 'unknown'; };

/**
 Parses an old lock link target into its owner record.

 @param target - text the symbolic link points at

 @returns owner record, or the unknown kind when the text is not a complete record

 @example
 ```ts
 parseOldLockOwner('mvm-run-commit-lock pid=42 start=1 token=abc');
 ```
 */
export function parseOldLockOwner(target: string,): ParsedOldLockOwner {
  /**
   Space-separated owner fields.
   */
  const parts = target.split(' ',);
  if (parts.length !== OLD_OWNER_FIELD_COUNT)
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
   Parsed owner process number.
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
  const namespaceAt = tokenText.indexOf(OLD_OWNER_NAMESPACE_SEPARATOR,);
  return {
    kind: 'owner',
    ...((namespaceAt === (-1))
      ? {}
      : { namespaceId: tokenText.slice(namespaceAt + OLD_OWNER_NAMESPACE_SEPARATOR.length,), }),
    pid,
    startId: startField.slice('start='.length,),
  };
}

/**
 Whether the process an old lock link names still lives.

 @param owner - parsed old owner record

 @returns whether the owner counts as alive

 @example
 ```ts
 await oldLockOwnerIsAlive({ kind: 'owner', pid: 42, startId: '1', });
 ```
 */
export async function oldLockOwnerIsAlive(owner: OldLockOwner,): Promise<boolean> {
  return await ownerProcessIsAlive({
    ...(owner.namespaceId === undefined ? {} : { processNamespace: owner.namespaceId, }),
    pid: owner.pid,
    processStart: owner.startId,
  },);
}

/**
 Whether an old link's owner in another process namespace outlasted one day.

 @param namespaceId - owner process namespace, absent for an older lock

 @param path - old lock link, for its modification time

 @returns whether the link may be taken over; an owner of this namespace is
 judged by its process alone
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
    /**
     The link's modification time in milliseconds.
     */
    const modifiedMs = link.mtimeMs;
    /**
     How long ago its owner made the link in milliseconds.
     */
    const ageMs = Date.now() - modifiedMs;
    return ageMs > FOREIGN_OWNER_LOCK_LASTS_MS;
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return true;
    throw error;
  }
}

/**
 Whether a new program may replace an old lock link.

 @param path - old lock link

 @param target - text the link points at

 @returns whether the link's owner is gone or its foreign lock outlasted a day

 @example
 ```ts
 await oldLockLinkMayBeTakenOver({ path: 'dev-01.lock', target: 'mvm-run-commit-lock pid=42 start=1 token=abc', });
 ```
 */
export async function oldLockLinkMayBeTakenOver({
  path,
  target,
}: {
  readonly path: string;
  readonly target: string;
},): Promise<boolean> {
  /**
   Owner record the old link target names, or the unknown kind.
   */
  const owner = parseOldLockOwner(target,);
  if (owner.kind === 'unknown')
    return false;
  if (!(await oldLockOwnerIsAlive(owner,)))
    return true;
  return await foreignOwnerLockIsOver({
    ...(owner.namespaceId === undefined ? {} : { namespaceId: owner.namespaceId, }),
    path,
  },);
}

//endregion Old owner record

/**
 Whether an older mvm's symbolic-link lock holds one name. A plain file or an
 absent path holds no name, so it holds nobody up.

 @param path - `<name>.lock` path

 @param countOutlivedForeignOwner - whether an owner in another process
 namespace counts alive however old its link is

 @returns whether the link holds the name, or the path could not be read plainly

 @example
 ```ts
 await oldLockLinkHoldsName({ path: 'dev-01.lock', countOutlivedForeignOwner: false });
 ```
 */
export async function oldLockLinkHoldsName({
  path,
  countOutlivedForeignOwner,
}: {
  readonly path: string;
  readonly countOutlivedForeignOwner: boolean;
},): Promise<boolean> {
  try {
    /**
     Target text of the old lock link.
     */
    const target = await readFileLink(path,);
    if (countOutlivedForeignOwner) {
      /**
       Owner record the old link target names, or the unknown kind.
       */
      const owner = parseOldLockOwner(target,);
      return (owner.kind === 'unknown') || (await oldLockOwnerIsAlive(owner,));
    }
    return !(await oldLockLinkMayBeTakenOver({
      path,
      target,
    },));
  }
  catch (error: unknown) {
    /**
     Error code of the failed read, empty when the value carries none.
     */
    const code = (
      Error.isError(error,)
      && ('code' in error)
      && ((typeof error.code) === 'string')
    )
      ? error.code
      : '';
    return (code !== OLD_LOCK_NOT_FOUND_CODE) && (code !== OLD_LOCK_NOT_A_SYMLINK_CODE);
  }
}
