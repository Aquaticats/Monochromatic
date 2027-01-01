// Pushing one stored OpenZFS module tar into a guest and answering the path the guest reads it at.
//
// What:  leaves a local backend's tar where it is, or runs `mvm push` for the tar into a cloud guest and returns the
//        pushed folder's path.
// Why here: the guest preparation stays within its code line budget while this step keeps its own bounds and logs.

import {
  host,
} from './host-commands.ts';
import {
  ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  type StoredModuleArchive,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';

//region Pushing the stored module

/**
 Push one stored module tar into a guest and answer the path the guest reads it at.

 @param options - guest options naming the backend and guest

 @param archive - stored module archive to push

 @returns the tar path inside the guest, or its host path on a local backend

 @throws Error when `mvm push` failed

 @example
 ```ts
 await pushStoredModuleToGuest({ options, archive });
 ```
 */
export async function pushStoredModuleToGuest({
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

//endregion Pushing the stored module
