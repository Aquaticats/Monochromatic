/**
 Cross-process reservation around one agent directory's settings installation or rollback.

 The reservation is a sibling file whose content names its holder. A stale reservation
 is reclaimed only when its recorded process is proven gone; an unreadable or foreign
 entry is never removed.
 */

import { mkdir, } from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  inspectExistingLock,
  reclaimStaleLock,
  releaseOwnLock,
  tryCreateLock,
} from './install-settings-lock-files.ts';
import {
  currentLockOwner,
  holderIsGone,
  type LockOwner,
} from './install-settings-lock-owner.ts';
import {
  PRIVATE_DIRECTORY_MODE,
  type SettingsPaths,
} from './install-settings-paths.ts';

//region Constants

/**
 Milliseconds between two attempts to take a busy reservation.
 */
const LOCK_RETRY_MILLISECONDS = 25;

/**
 Milliseconds to wait for a live reservation before refusing the operation.
 */
const LOCK_WAIT_MILLISECONDS = 10_000;

//endregion Constants

//region Types

/**
 A held reservation that releases itself through its returned function.
 */
export type SettingsTransactionLock = {
  /**
   Releases the reservation only when it still names this holding.
   */
  readonly release: () => Promise<void>;

  /**
   Releases the reservation when an `await using` scope exits.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

//endregion Types

//region Paths and acquisition

/**
 Builds the reservation path beside the Pi agent directory.

 @param paths - resolved installation paths

 @returns absolute sibling path of the agent directory's reservation

 @example
 ```ts
 const lockPath = settingsTransactionLockPath({ paths });
 ```
 */
export function settingsTransactionLockPath({
  paths,
}: { readonly paths: SettingsPaths; },): string {
  return join(
    dirname(paths.agentDirectory,),
    `.${basename(paths.agentDirectory,)}.pi-resource-limit-install.lock`,
  );
}

/**
 Builds a held reservation handle releasing its own record.

 @param lockPath - reservation path this handle owns

 @param owner - record this holding wrote

 @returns held reservation handle

 @example
 ```ts
 const lock = heldLockOf({ lockPath, owner });
 ```
 */
function heldLockOf({
  lockPath,
  owner,
}: {
  readonly lockPath: string;
  readonly owner: LockOwner;
},): SettingsTransactionLock {
  return {
    release: async function release(): Promise<void> {
      await releaseOwnLock({
        lockPath,
        owner,
      },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseOwnLock({
        lockPath,
        owner,
      },);
    },
  };
}

/**
 Waits for and takes the reservation for one agent directory.

 @param paths - resolved installation paths

 @returns the held reservation

 @throws SettingsInstallationError when a foreign or invalid lock is present, or a live holder waits too long

 @example
 ```ts
 const lock = await acquireSettingsTransactionLock({ paths });
 await lock.release();
 ```
 */
export async function acquireSettingsTransactionLock({
  paths,
}: { readonly paths: SettingsPaths; },): Promise<SettingsTransactionLock> {
  /**
   Absolute reservation path beside the agent directory.
   */
  const lockPath = settingsTransactionLockPath({ paths, },);
  try {
    await mkdir(
      dirname(lockPath,),
      {
        recursive: true,
        mode: PRIVATE_DIRECTORY_MODE,
      },
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The transaction lock directory ${dirname(lockPath,)} could not be created: ${caughtValueText(error,)}; nothing was changed.`,
      cause: error,
    },);
  }
  /**
   Reservation record naming this process and acquisition.
   */
  const owner = await currentLockOwner();
  /**
   Instant after which waiting for a live holder refuses the operation.
   */
  const deadline = Date.now() + LOCK_WAIT_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- each pass looks at whether another holder released the reservation before trying again. */
  for (;;) {
    if (await tryCreateLock({
      lockPath,
      owner,
    },)) {
      return heldLockOf({
        lockPath,
        owner,
      },);
    }
    /**
     Current entry at the reservation path.
     */
    const observed = await inspectExistingLock({ lockPath, },);
    if (observed.kind === 'absent') {
      continue;
    }
    if (observed.kind === 'invalid') {
      throw new SettingsInstallationError({
        operation: 'validate',
        message: `The transaction lock ${lockPath} is not a record this package wrote; refusing to remove it and changing nothing.`,
      },);
    }
    if (await holderIsGone({ owner: observed.owner, },)) {
      await reclaimStaleLock({
        lockPath,
        observed,
      },);
      continue;
    }
    if (Date.now() >= deadline) {
      throw new SettingsInstallationError({
        operation: 'validate',
        message: `The transaction lock ${lockPath} is held by process ${String(observed.owner
          .pid,)}; nothing was changed.`,
      },);
    }
    await delay(LOCK_RETRY_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Runs one installation or rollback while holding the agent directory's reservation.

 @param paths - resolved installation paths

 @param run - work to run under the reservation

 @returns what `run` returned

 @throws SettingsInstallationError when the reservation cannot be taken or released

 @example
 ```ts
 await withSettingsTransactionLock({ paths, run: async function run() {} });
 ```
 */
export async function withSettingsTransactionLock<Result>({
  paths,
  run,
}: {
  readonly paths: SettingsPaths;
  readonly run: () => Promise<Result>;
},): Promise<Result> {
  /**
   Held reservation released when this function's scope exits.
   */
  await using _lock = await acquireSettingsTransactionLock({ paths, },);
  return await run();
}

//endregion Paths and acquisition
