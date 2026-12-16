/**
 Lock and takeover record files for the cost-dismissal shadow log lock.

 Records live in the lock directory or as a takeover file beside it, and are
 written atomically so no reader sees a partial owner record.
 .
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { randomUUID, } from 'node:crypto';
import {
  link,
  mkdir,
  readFile,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  LOCK_OWNER_FILE_NAME,
  parseOwnerRecord,
  PLATFORM_ABSENT,
  type LockOwnerRecord,
} from './shadow-log-lock-owner.ts';

/**
 Module logger for record file errors that do not stop a lock take.
 */
const loggerForRecords = tagged({ tag: 'pi-cost-dismissal-log-lock-records', },);

/**
 Reports whether a caught filesystem failure carries one errno code.

 @param error - caught exception

 @param code - expected errno code

 @returns whether the error has that code

 @example
 ```ts
 isErrnoCode({ error, code: 'ENOENT' });
 ```
 */
function isErrnoCode(
  {
    error,
    code,
  }: {
    readonly error: unknown;
    readonly code: string;
  },
): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === code);
}

/**
 Path of the owner record inside one lock directory.

 @param lockPath - lock directory path

 @returns path of its owner record file

 @example
 ```ts
 ownerPathFor('/state/shadow.jsonl.lock');
 ```
 */
function ownerPathFor(lockPath: string,): string {
  return join(
    lockPath,
    LOCK_OWNER_FILE_NAME,
  );
}

/**
 Path of the arbitration record for one lock's takeover.

 @param lockPath - lock path being taken over

 @returns sibling path naming the takeover arbitration record

 @example
 ```ts
 takeoverPathFor('/state/shadow.jsonl.lock');
 ```
 */
function takeoverPathFor(lockPath: string,): string {
  return `${lockPath}.takeover`;
}

/**
 Removes one temporary record file, logging failure at debug level.

 @param temporary - temporary file path

 @example
 ```ts
 await removeTemporaryRecord('/state/shadow.jsonl.lock.1-x.tmp');
 ```
 */
async function removeTemporaryRecord(temporary: string,): Promise<void> {
  try {
    await unlink(temporary,);
  } catch (error) {
    loggerForRecords.debug(`temporary lock record ${temporary} was not removed: ${String(error,)}`,);
  }
}

/**
 Reads the owner record of a lock directory, or reports that there is none.

 @param lockPath - lock directory to read

 @returns owner record, or the absent sentinel when absent or not a record

 @example
 ```ts
 await readOwnerRecord('/state/shadow.jsonl.lock');
 ```
 */
async function readOwnerRecord(lockPath: string,): Promise<LockOwnerRecord | typeof PLATFORM_ABSENT> {
  try {
    /**
     Owner record text as the file holds it.
     */
    const text = await readFile(
      ownerPathFor(lockPath,),
      { encoding: 'utf8', },
    );
    return parseOwnerRecord(text,);
  } catch (error) {
    loggerForRecords.debug(`no owner record in ${lockPath}: ${String(error,)}`,);
    return PLATFORM_ABSENT;
  }
}

/**
 Reads one takeover record file.

 @param path - takeover record path

 @returns record, or the absent sentinel when unreadable or not a record

 @example
 ```ts
 await readTakeoverRecord('<lock>.takeover');
 ```
 */
async function readTakeoverRecord(path: string,): Promise<LockOwnerRecord | typeof PLATFORM_ABSENT> {
  try {
    /**
     Takeover record text as the file holds it.
     */
    const text = await readFile(
      path,
      { encoding: 'utf8', },
    );
    return parseOwnerRecord(text,);
  } catch (error) {
    loggerForRecords.debug(`no takeover record at ${path}: ${String(error,)}`,);
    return PLATFORM_ABSENT;
  }
}

/**
 Creates a lock directory holding one owner record.

 @param lockPath - lock directory to create

 @param owner - record to write into it

 @returns whether this call created the directory

 @example
 ```ts
 await takeDirectoryLock({ lockPath, owner });
 ```
 */
async function takeDirectoryLock(
  {
    lockPath,
    owner,
  }: {
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
  },
): Promise<boolean> {
  try {
    await mkdir(lockPath,);
  } catch (error) {
    loggerForRecords.debug(`lock take failed: ${String(error,)}`,);
    return false;
  }
  try {
    await writeFile(
      ownerPathFor(lockPath,),
      `${JSON.stringify(owner,)}\n`,
      {
        encoding: 'utf8',
        flag: 'wx',
        mode: 0o600,
      },
    );
    return true;
  } catch (error) {
    loggerForRecords.warn(`lock directory ${lockPath} was made without its owner record: ${String(error,)}`,);
    return false;
  }
}

/**
 Creates a takeover record atomically at one path.

 The record is written to a private sibling and hard-linked onto the path,
 so no reader sees an incomplete record and of two callers racing for the path
 exactly one wins.

 @param path - path to create

 @param owner - record to write there

 @returns whether this call created the path

 @example
 ```ts
 await createExclusiveRecord({ path: takeoverPath, owner });
 ```
 */
async function createExclusiveRecord(
  {
    path,
    owner,
  }: {
    readonly path: string;
    readonly owner: LockOwnerRecord;
  },
): Promise<boolean> {
  /**
   Private sibling file this call writes before linking it into place.
   */
  const temporary = `${path}.${String(process.pid,)}-${randomUUID()}.tmp`;
  /**
   Disposable that removes the temporary record when this call settles.
   */
  await using _cleanup: AsyncDisposable = {
    async [Symbol.asyncDispose]() {
      await removeTemporaryRecord(temporary,);
    },
  };
  await writeFile(
    temporary,
    `${JSON.stringify(owner,)}\n`,
    {
      encoding: 'utf8',
      flag: 'wx',
      mode: 0o600,
    },
  );
  try {
    await link(
      temporary,
      path,
    );
    return true;
  } catch (error) {
    /**
     Whether the failure is only the path already existing.
     */
    const alreadyExists = isErrnoCode({
      error,
      code: 'EEXIST',
    },);
    if (alreadyExists) return false;
    throw error;
  }
}

export {
  createExclusiveRecord,
  isErrnoCode,
  ownerPathFor,
  readOwnerRecord,
  readTakeoverRecord,
  takeDirectoryLock,
  takeoverPathFor,
};
