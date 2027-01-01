// The folders a rented add suite's guests may read a stored OpenZFS module from, and staging into the caller's cache.
//
// What:  stages the archive machine's module into the folder the caller named in `ZFS_MODULE_CACHE_DIR` when it does
//        not already hold it, logs a staging failure instead of throwing, and answers the folders in the order a guest
//        tries them: the caller's cache before the archive build folder.
// Why no throw: a failed shortcut never turns the suite red; a guest that finds no matching module compiles its own.

import {
  moduleCacheDirectoryOf,
} from './preparing-the-module-cache-on-this-machine.ts';
import {
  stageModuleArchiveInCache,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';

/**
 Stage the archive machine's stored module in the caller's named cache folder and answer the folders a guest tries.

 @param archiveOk - whether the archive build succeeded

 @param buildDirectory - the suite's build folder holding the pulled archive and stored module files

 @returns the stored module folders in the order a guest tries them

 @example
 ```ts
 await storedModuleFoldersForSuite({ archiveOk: true, buildDirectory: '/logs/add-tests-build' });
 ```
 */
export async function storedModuleFoldersForSuite({
  archiveOk,
  buildDirectory,
}: {
  readonly archiveOk: boolean;
  readonly buildDirectory: string;
},): Promise<readonly string[]> {
  /**
   The cache folder the caller named in `ZFS_MODULE_CACHE_DIR`, or empty text when it named none.
   */
  const namedCacheDirectory = moduleCacheDirectoryOf();
  if (archiveOk && (namedCacheDirectory !== '')) {
    try {
      /**
       The line staging the archive machine's module in the caller's cache says, empty when nothing was copied.
       */
      const stagedLine = await stageModuleArchiveInCache({
        sourceFolder: buildDirectory,
        cacheDirectory: namedCacheDirectory,
      },);
      if (stagedLine !== '')
        console.log(stagedLine,);
    }
    catch (error: unknown) {
      console.error(`zfs add suite: staging the archive machine's OpenZFS module in ${namedCacheDirectory} failed, so every guest compiles its own: ${String(error,)}`,);
    }
  }
  return [
    ...((namedCacheDirectory === '') ? [] : [namedCacheDirectory,]),
    ...((archiveOk) ? [buildDirectory,] : []),
  ];
}
