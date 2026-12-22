/**
 Reservation files for one agent directory's settings transaction.

 Each reservation file is created through an exclusive hard link from a fresh private temporary
 file, so a reader never finds an empty reservation. A stale entry is removed only after proving
 its recorded process gone and confirming the moved entry is the judged one.
 */

import { randomUUID, } from 'node:crypto';
import {
  link,
  lstat,
  readFile,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  INVALID_OWNER,
  parseLockOwner,
  sameOwner,
  type LockOwner,
} from './install-settings-lock-owner.ts';

//region Constants

/**
 File mode of a reservation and its private temporary sibling.
 */
const LOCK_FILE_MODE = 0o600;

//endregion Constants

//region Types

/**
 A reservation entry as found on disk.
 */
export type ExistingLock =
  | { readonly kind: 'absent' }
    | { readonly kind: 'invalid' }
    | {
      readonly kind: 'valid';
      readonly owner: LockOwner;
      readonly ino: number;
      readonly dev: number;
    };

//endregion Types

//region Temporary cleanup

/**
 Builds the cleanup guard that removes a temporary path this call created.

 @param tempPath - temporary path owned by this call

 @returns asynchronous disposable removing the temporary path

 @example
 ```ts
 await using cleanup = ownedTemporaryCleanup({ tempPath });
 ```
 */
function ownedTemporaryCleanup({ tempPath, }: { readonly tempPath: string; },): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await unlink(tempPath,);
      }
      catch (error) {
        if (!isErrorCode({
          error,
          code: 'ENOENT',
        },)) {
          throw new SettingsInstallationError({
            operation: 'write',
            message: `The temporary lock file ${tempPath} could not be removed: ${caughtValueText(error,)}.`,
            cause: error,
          },);
        }
      }
    },
  };
}

//endregion Temporary cleanup

//region Reservation inspection

/**
 Inspects a reservation path without changing it.

 @param lockPath - reservation path to inspect

 @returns absence, a validated entry with its inode, or an invalid entry

 @example
 ```ts
 const existing = await inspectExistingLock({ lockPath });
 ```
 */
export async function inspectExistingLock({
  lockPath,
}: { readonly lockPath: string; },): Promise<ExistingLock> {
  try {
    /**
     Metadata of the entry at the reservation path.
     */
    const info = await lstat(lockPath,);
    if (!info.isFile()) {
      return { kind: 'invalid', };
    }
    /**
     File text found at the reservation path.
     */
    const text = await readFile(
      lockPath,
      { encoding: 'utf8', },
    );
    /**
     Validated owner record or the invalid sentinel.
     */
    const owner = parseLockOwner(text,);
    if (owner === INVALID_OWNER) {
      return { kind: 'invalid', };
    }
    return {
      kind: 'valid',
      owner,
      ino: info.ino,
      dev: info.dev,
    };
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      return { kind: 'absent', };
    }
    return { kind: 'invalid', };
  }
}

/**
 Attempts to create the reservation with one exclusive hard link.

 @param lockPath - reservation path to create

 @param owner - record to store

 @returns whether this call created the reservation

 @example
 ```ts
 const created = await tryCreateLock({ lockPath, owner });
 ```
 */
export async function tryCreateLock({
  lockPath,
  owner,
}: {
  readonly lockPath: string;
  readonly owner: LockOwner;
},): Promise<boolean> {
  /**
   Fresh temporary path that becomes the reservation through a hard link.
   */
  const tempPath = `${lockPath}.${String(process.pid,)}-${randomUUID()}.tmp`;
  try {
    await writeFile(
      tempPath,
      `${JSON.stringify(owner,)}\n`,
      {
        encoding: 'utf8',
        flag: 'wx',
        mode: LOCK_FILE_MODE,
      },
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The transaction lock ${lockPath} could not be prepared: ${caughtValueText(error,)}; nothing was changed.`,
      cause: error,
    },);
  }
  /**
   Guard that removes this call's temporary lock file on exit.
   */
  await using _cleanup = ownedTemporaryCleanup({ tempPath, },);
  try {
    await link(
      tempPath,
      lockPath,
    );
    return true;
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'EEXIST',
    },)) {
      return false;
    }
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The transaction lock ${lockPath} could not be taken: ${caughtValueText(error,)}; nothing was changed.`,
      cause: error,
    },);
  }
}

//endregion Reservation inspection

//region Reclaim and release

/**
 Puts a moved-aside reservation path back when it was not the judged stale entry.

 @param asidePath - path the entry was moved to

 @param lockPath - original reservation path
 */
async function restoreMovedAside({
  asidePath,
  lockPath,
}: {
  readonly asidePath: string;
  readonly lockPath: string;
},): Promise<void> {
  try {
    await link(
      asidePath,
      lockPath,
    );
    await unlink(asidePath,);
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The transaction lock ${lockPath} could not be restored from ${asidePath}: ${caughtValueText(error,)}; nothing was changed.`,
      cause: error,
    },);
  }
}

/**
 Reclaims a reservation proven stale without deleting a peer's fresh entry.

 @param lockPath - reservation path to reclaim

 @param observed - the stale entry that was inspected

 @example
 ```ts
 await reclaimStaleLock({ lockPath, observed });
 ```
 */
export async function reclaimStaleLock({
  lockPath,
  observed,
}: {
  readonly lockPath: string;
  readonly observed: {
    readonly kind: 'valid';
    readonly owner: LockOwner;
    readonly ino: number;
    readonly dev: number
  };
},): Promise<void> {
  /**
   Fresh sibling path receiving the stale reservation before removal.
   */
  const asidePath = `${lockPath}.${String(process.pid,)}-${randomUUID()}.stale`;
  try {
    await rename(
      lockPath,
      asidePath,
    );
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      return;
    }
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The stale transaction lock ${lockPath} could not be moved aside: ${caughtValueText(error,)}; nothing was changed.`,
      cause: error,
    },);
  }
  /**
   Inspection of the entry actually moved aside.
   */
  const moved = await inspectExistingLock({ lockPath: asidePath, },);
  if ((moved.kind !== 'valid')
    || (moved.ino !== observed.ino)
    || (moved.dev !== observed.dev)
    || (!sameOwner({
      left: moved.owner,
      right: observed.owner,
    },))) {
    await restoreMovedAside({
      asidePath,
      lockPath,
    },);
    return;
  }
  try {
    await unlink(asidePath,);
  }
  catch (error) {
    if (!isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      throw new SettingsInstallationError({
        operation: 'validate',
        message: `The stale transaction lock ${asidePath} could not be removed: ${caughtValueText(error,)}; nothing was changed.`,
        cause: error,
      },);
    }
  }
}

/**
 Releases a held reservation only when it still carries this holding's record.

 @param lockPath - reservation path to release

 @param owner - record this holding wrote

 @example
 ```ts
 await releaseOwnLock({ lockPath, owner });
 ```
 */
export async function releaseOwnLock({
  lockPath,
  owner,
}: {
  readonly lockPath: string;
  readonly owner: LockOwner;
},): Promise<void> {
  /**
   Current entry at the reservation path.
   */
  const existing = await inspectExistingLock({ lockPath, },);
  if (existing.kind === 'absent') {
    return;
  }
  if (existing.kind === 'invalid') {
    return;
  }
  if (!sameOwner({
    left: existing.owner,
    right: owner,
  },)) {
    return;
  }
  try {
    await unlink(lockPath,);
  }
  catch (error) {
    if (!isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      throw new SettingsInstallationError({
        operation: 'rollback',
        message: `The transaction lock ${lockPath} could not be released: ${caughtValueText(error,)}.`,
        cause: error,
      },);
    }
  }
}

//endregion Reclaim and release
