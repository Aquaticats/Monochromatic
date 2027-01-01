// Reading and naming the module cache a throwaway GitHub runner restores, builds and saves.

import {
  access,
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  OPENZFS_MODULE_RELEASE_MARKER,
  OPENZFS_RELEASE,
} from './the-guest-and-openzfs-paths.ts';

/**
 Where an earlier run's built module and userspace are cached, when the environment names one.

 @returns the cache folder, or empty text

 @example
 ```ts
 moduleCacheDirectoryOf();
 ```
 */
export function moduleCacheDirectoryOf(): string {
  /**
   The environment word exactly as the workflow wrote it, trimmed before it is trusted as a path.
   */
  const value = (process.env
    .ZFS_MODULE_CACHE_DIR
    ?? '').trim();
  return value;
}

/**
 Name the running kernel, the kernels the cache holds and the build that follows when a share misses the cache.

 @param release - the running kernel release

 @param cachedReleases - the kernel releases the cache holds modules for

 @returns the one log line a miss prints

 @example
 ```ts
 moduleCacheMissLine({ release: '7.0.0-1024-azure', cachedReleases: ['7.0.0-1021-aws'] });
 ```
 */
export function moduleCacheMissLine({
  release,
  cachedReleases,
}: {
  readonly release: string;
  readonly cachedReleases: readonly string[];
},): string {
  /**
   What the cache holds, named by the kernels its module folders belong to.
   */
  const held = (cachedReleases.length === 0)
    ? 'the cache holds no built module for any kernel'
    : `the cache holds modules for ${cachedReleases.join(', ')}`;
  return `zfs add suite: kernel ${release} has no cached module (${held}); this share builds OpenZFS ${OPENZFS_RELEASE}, about six minutes`;
}

/**
 Whether a cached path can be read by this process, without logging a missing kernel as a broken cache.

 @param path - one cached file or folder

 @returns whether the path can be read

 @throws Error when the file system refused the read for a reason other than the path being absent

 @example
 ```ts
 await canReadCachedPath('/opt/openzfs-2.4.4');
 ```
 */
async function canReadCachedPath(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 The kernel releases the cache folder holds a module directory for.

 @param cacheDirectory - cache folder the workflow restored

 @returns the sorted kernel release folder names under the cache's modules directory

 @throws Error when the modules directory could not be read for a reason other than being absent

 @example
 ```ts
 await cachedKernelReleases('/tmp/zfs-module-cache');
 ```
 */
export async function cachedKernelReleases(cacheDirectory: string,): Promise<readonly string[]> {
  try {
    /**
     The entries under the cache's modules folder, whose directory names are kernel releases.
     */
    const entries = await readdir(
      join(
        cacheDirectory,
        'modules',
      ),
      { withFileTypes: true, },
    );
    return entries
      .filter(function isDirectory(entry: { readonly isDirectory: () => boolean },): boolean {
        return entry.isDirectory();
      },)
      .map(function releaseOf(entry: { readonly name: string },): string {
        return entry.name;
      },)
      .toSorted();
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Whether a cache folder holds the built OpenZFS userspace and the two modules for a kernel release.

 @param cacheDirectory - cache folder the workflow restored
 
 @param release - the running kernel's release

 @param openZfsRelease - the OpenZFS release the cache must say it was built for

 @returns whether the built userspace, both module files and the matching OpenZFS release marker are there

 @example
 ```ts
 await moduleCacheHolds({ cacheDirectory: '/tmp/zfs-module-cache', release: '7.0.0-1021-aws' });
 ```
 */
export async function moduleCacheHolds({
  cacheDirectory,
  release,
  openZfsRelease = OPENZFS_RELEASE,
}: {
  readonly cacheDirectory: string;
  readonly release: string;
  readonly openZfsRelease?: string;
},): Promise<boolean> {
  /**
   Whether every built userspace and module file can be read from the cache folder.
   */
  const filesHold = await canReadCachedPath(join(
    cacheDirectory,
    'opt',
    'openzfs-2.4.4',
    'sbin',
    'zfs',
  ),)
    && await canReadCachedPath(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'zfs.ko',
    ),)
    && await canReadCachedPath(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'spl.ko',
    ),);
  if (!filesHold)
    return false;
  try {
    /**
     The OpenZFS release the cache folder's marker names.
     */
    const marker = (await readFile(
      join(
        cacheDirectory,
        OPENZFS_MODULE_RELEASE_MARKER,
      ),
      'utf8',
    )).trim();
    return marker === openZfsRelease;
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}
