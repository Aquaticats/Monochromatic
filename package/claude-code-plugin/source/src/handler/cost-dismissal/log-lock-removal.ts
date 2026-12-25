/**
 Conditional removal of a judged cost-dismissal lock or takeover entry.

 The entry is renamed aside under a private name, compared by inode,
 modification time and record with the one judged gone, and put back when a peer
 replaced it in the meantime, so a removal never deletes a live holder's fresh lock.

 The inode number alone does not tell two entries apart: a file system such as
 ext4 hands a removed directory's number to the next one made, and a peer's lock
 has no owner record between its `mkdir` and that write. Its modification time
 does: an ownerless entry is judged gone only once it is older than the
 staleness bound, and renaming an entry leaves that time as it was.
 .
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { randomUUID, } from 'node:crypto';
import {
  link,
  lstat,
  rename,
  rm,
  unlink,
} from 'node:fs/promises';

import {
  PLATFORM_ABSENT,
  sameOwnerRecord,
  type LockOwnerRecord,
} from './log-lock-owner.ts';
import {
  readOwnerRecord,
  readTakeoverRecord,
} from './log-lock-records.ts';

/**
 Module logger for conditional entry removal.
 */
const loggerForRemoval = tagged({ tag: 'cost-dismissal-log-lock-removal', },);

/**
 Puts an entry moved aside back when it was not the judged one.

 @param aside - private sibling path the entry was moved to

 @param path - original lock path

 @param kind - whether the entry is a lock or a takeover record

 @example
 ```ts
 await restoreAside({ aside, path: lockPath, kind: 'lock' });
 ```
 */
async function restoreAside(
  {
    aside,
    path,
    kind,
  }: {
    readonly aside: string;
    readonly path: string;
    readonly kind: 'lock' | 'takeover';
  },
): Promise<void> {
  try {
    if (kind === 'takeover') {
      await link(
        aside,
        path,
      );
      return;
    }
    /**
     Entry now standing at the original path.
     */
    const current = await lstat(path,);
    loggerForRemoval.warn(`moved lock ${aside} cannot return over ${path} holding inode ${String(current.ino,)}`,);
  } catch (error) {
    if (!hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      loggerForRemoval.warn(`could not restore moved lock ${path}: ${String(error,)}`,);
      return;
    }
    try {
      await rename(
        aside,
        path,
      );
    } catch (restoreError) {
      loggerForRemoval.warn(`could not restore moved lock ${path}: ${String(restoreError,)}`,);
    }
  }
}

/**
 Removes a private aside entry left by one conditional removal.

 @param aside - private sibling path holding the entry

 @param path - original lock path

 @param kind - whether the entry is a lock or a takeover record

 @example
 ```ts
 await discardAside({ aside, path: lockPath, kind: 'lock' });
 ```
 */
async function discardAside(
  {
    aside,
    path,
    kind,
  }: {
    readonly aside: string;
    readonly path: string;
    readonly kind: 'lock' | 'takeover';
  },
): Promise<void> {
  try {
    if (kind === 'lock') {
      await rm(
        aside,
        {
          recursive: true,
          force: true,
        },
      );
      return;
    }
    await unlink(aside,);
  } catch (error) {
    if (!hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      loggerForRemoval.warn(`moved lock entry ${aside} for ${path} was not removed: ${String(error,)}`,);
    }
  }
}

/**
 Inspects the entry moved aside, discarding it when it cannot be read.

 @param aside - private sibling path the entry was moved to

 @param path - original lock path

 @param kind - whether the entry is a lock or a takeover record

 @returns metadata of the moved entry, or the absent sentinel when unreadable

 @example
 ```ts
 await inspectMovedAside({ aside, path: lockPath, kind: 'lock' });
 ```
 */
async function inspectMovedAside(
  {
    aside,
    path,
    kind,
  }: {
    readonly aside: string;
    readonly path: string;
    readonly kind: 'lock' | 'takeover';
  },
): Promise<Awaited<ReturnType<typeof lstat>> | typeof PLATFORM_ABSENT> {
  try {
    return await lstat(aside,);
  } catch (error) {
    loggerForRemoval.warn(`moved lock entry ${aside} could not be inspected: ${String(error,)}`,);
    await discardAside({
      aside,
      path,
      kind,
    },);
    return PLATFORM_ABSENT;
  }
}

/**
 Removes one judged entry only if it is still the entry judged gone.

 The entry is renamed aside under a private name first, then compared by inode,
 modification time and record. An entry that is not the judged one is put back,
 so a lock another caller took in the meantime is restored rather than deleted.

 @param path - path holding the entry to remove

 @param kind - whether the entry is a lock or a takeover record

 @param expected - inode, device, modification time and owner record judged gone

 @returns whether the judged entry was removed

 @example
 ```ts
 await removeJudgedEntry({ path: lockPath, kind: 'lock', expected });
 ```
 */
async function removeJudgedEntry(
  {
    path,
    kind,
    expected,
  }: {
    readonly path: string;
    readonly kind: 'lock' | 'takeover';
    readonly expected: {
      readonly ino: number;
      readonly dev: number;
      readonly mtimeMs: number;
      readonly owner?: LockOwnerRecord;
    };
  },
): Promise<boolean> {
  /**
   Private sibling path the entry is moved to before comparison.
   */
  const aside = `${path}.${String(process.pid,)}-${randomUUID()}.removed`;
  try {
    await rename(
      path,
      aside,
    );
  } catch (error) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) return false;
    throw error;
  }
  /**
   Metadata of the entry actually moved aside, or the absent sentinel.
   */
  const moved = await inspectMovedAside({
    aside,
    path,
    kind,
  },);
  if ((typeof moved) === 'symbol') return false;
  /**
   Owner record the moved entry carries, or the absent sentinel.
   */
  const movedOwner = kind === 'lock'
    ? await readOwnerRecord(aside,)
    : await readTakeoverRecord(aside,);
  /**
   Owner record the judgement expected, or the absent sentinel.
   */
  const expectedOwner = expected.owner ?? PLATFORM_ABSENT;
  /**
   Whether the moved entry is the inode, device and modification time judged gone.
   */
  const sameEntry = (moved.ino === expected.ino) && (moved.dev === expected.dev)
    && (moved.mtimeMs === expected.mtimeMs);
  /**
   Whether the moved entry still carries the judged owner record.
   */
  const sameHolder = sameOwnerRecord({
    left: movedOwner,
    right: expectedOwner,
  },);
  /**
   Whether the moved entry is still the judged one.
   */
  const matched = sameEntry && sameHolder;
  if (matched) {
    await discardAside({
      aside,
      path,
      kind,
    },);
    return true;
  }
  await restoreAside({
    aside,
    path,
    kind,
  },);
  if (kind === 'takeover') await discardAside({
    aside,
    path,
    kind,
  },);
  return false;
}

export { removeJudgedEntry, };
