// Pushing the stored OpenZFS module chosen for a guest, or naming why the guest compiles its own instead.

import {
  host,
} from './host-commands.ts';
import {
  ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  type StoredModuleArchive,
  type StoredModuleChoice,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Types

/**
 What happened when the chosen stored module was pushed to the guest.
 */
export type StoredModulePushAttempt =
  | {
    readonly kind: 'none';
    readonly reason: string;
  }
    | {
      readonly kind: 'pushed';
      readonly path: string;
    };

//endregion Types

//region The attempt

/**
 Push the chosen stored module into the guest, or answer why the guest compiles its own instead.

 @param options - guest options naming the backend and guest

 @param storedModule - the stored module chosen for this guest, or why none could serve it

 @returns the pushed path, or the reason the guest builds in itself

 @example
 ```ts
 await attemptStoredModulePush({ options, storedModule });
 ```
 */
export async function attemptStoredModulePush({
  options,
  storedModule,
}: {
  readonly options: Options;
  readonly storedModule?: StoredModuleChoice;
},): Promise<StoredModulePushAttempt> {
  if (storedModule?.archive
    === undefined)
    return {
      kind: 'none',
      reason: storedModule?.reason
        ?? 'no stored module was named',
    };
  try {
    return {
      kind: 'pushed',
      path: await pushStoredModuleToGuest({
        options,
        archive: storedModule.archive,
      },),
    };
  }
  catch (error: unknown) {
    return {
      kind: 'none',
      reason: `pushing the stored module failed: ${String(error,)}`,
    };
  }
}

/**
 Push one stored module tar into a guest and answer the path the guest reads it at.

 @param options - guest options naming the backend and guest

 @param archive - stored module archive to push

 @returns the tar path inside the guest, or its host path on a local backend

 @throws Error when `mvm push` failed
 */
async function pushStoredModuleToGuest({
  options,
  archive,
}: {
  readonly options: Options;
  readonly archive: StoredModuleArchive;
},): Promise<string> {
  if (options.backend
    .local
    === true)
    return archive.tarPath;
  await host({
    options,
    command: 'mvm',
    args: [
      ...options.backend
        .mvmArgumentWords,
      'push',
      options.name,
      archive.tarPath,
      options.backend
        .pushDestinationOf(ZFS_MODULE_ARCHIVE_FILE_NAME,),
    ],
    log: 'guest-stored-module-push.log',
    timeoutMs: ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
  },);
  return `${options.backend
    .pushedFolder}/${ZFS_MODULE_ARCHIVE_FILE_NAME}`;
}

//endregion The attempt
