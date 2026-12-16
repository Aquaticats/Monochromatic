// Reading the headers tree and the installed objects, whose own debug information names the kernel they were
// built against.

import {
  readFile,
} from 'node:fs/promises';

import {
  headersTreePaths,
  RebuildError,
} from './config.ts';
import {
  OBJECT_NAMES,
  RECORDED_MODULES_DIR,
} from './limit.ts';

/**
 The header path fragment every object built against one kernel's headers carries in its debug information.

 @param release - the kernel release

 @returns the bytes to look for in an object

 @example
 ```ts
 kernelMarker();
 ```
 */
export function kernelMarker({
  release,
}: Readonly<{
  release: string;
}>): Buffer {
  return Buffer.from(
    `${RECORDED_MODULES_DIR}/${release}/build/`,
    'utf8',
  );
}

/**
 The object paths that do not exist or do not carry the kernel's marker.

 @param objectDir - the folder holding the objects

 @param release - the kernel release the objects must name

 @param names - the object file names to check

 @returns the names that are missing or name another kernel

 @example
 ```ts
 await missingMarkerObjects({ objectDir: '/usr/lib/opensnitchd/ebpf', release: '7.3.9-1-cachyos', names: OBJECT_NAMES },);
 ```
 */
export async function missingMarkerObjects({
  objectDir,
  release,
  names = OBJECT_NAMES,
}: Readonly<{
  objectDir: string;
  release: string;
  names?: readonly string[];
}>): Promise<readonly string[]> {
  /**
   The marker bytes a matching object must hold.
   */
  const marker = kernelMarker({
    release,
  },);
  /**
   Whether one object is present and holds the marker.

   @param name - the object file name to read

   @returns whether it exists and carries the marker
   */
  async function hasMarker(name: string,): Promise<boolean> {
    try {
      /**
       The object file's bytes.
       */
      const bytes = await readFile(`${objectDir}/${name}`,);
      return bytes.includes(marker,);
    }
    catch (_error) {
      // A missing object is one the build must replace.
      return false;
    }
  }
  /**
   Whether each object exists and carries the marker.
   */
  const checks = await Promise.all(names.map(hasMarker,),);
  return names.filter(function isMissing(
    _name: string,
    index: number,
  ): boolean {
    return checks[index] !== true;
  },);
}

/**
 Whether every installed object is present and names the requested kernel.

 @param objectDir - the folder holding the installed objects

 @param release - the kernel release the objects must name

 @returns whether all three objects carry the marker

 @example
 ```ts
 installedBuiltFor();
 ```
 */
export async function installedBuiltFor({
  objectDir,
  release,
}: Readonly<{
  objectDir: string;
  release: string;
}>): Promise<boolean> {
  /**
   The names of objects that do not carry the marker.
   */
  const missing = await missingMarkerObjects({
    objectDir,
    release,
  },);
  return missing.length === 0;
}

/**
 Checks that a headers tree exists and its own generated file names the release.

 @param release - the kernel release the tree must belong to

 @param modulesDir - the folder holding every kernel's module tree

 @returns the tree folder

 @throws when the tree, its Makefile or its release file is absent or names another release

 @example
 ```ts
 verifiedHeadersTree();
 ```
 */
export async function verifiedHeadersTree({
  release,
  modulesDir,
}: Readonly<{
  release: string;
  modulesDir: string;
}>): Promise<string> {
  /**
   The tree, Makefile and release file paths.
   */
  const paths = headersTreePaths({
    release,
    modulesDir,
  },);
  try {
    await readFile(
      paths.makefilePath,
      'utf8',
    );
  }
  catch (error) {
    throw new RebuildError({
      message: `the headers tree ${paths.treeDir} has no Makefile at ${paths.makefilePath}`,
      plain: `The headers for kernel ${release} are not installed where this program looks for them, so nothing was built.`,
    },);
  }
  /**
   Reads the release file from this headers tree.

   @returns the release name held in the file
   */
  async function readsRelease(): Promise<string> {
    try {
      return await readFile(
        paths.releaseFilePath,
        'utf8',
      );
    }
    catch (_error) {
      throw new RebuildError({
        message: `the headers tree ${paths.treeDir} has no ${paths.releaseFilePath}`,
        plain: `The headers for kernel ${release} do not name their own kernel, so nothing was built.`,
      },);
    }
  }
  /**
   The release name read from the tree's own file.
   */
  const releaseText = await readsRelease();
  if (releaseText.trim() !== release) {
    throw new RebuildError({
      message: `the headers tree ${paths.treeDir} names ${releaseText.trim()}, not ${release}`,
      plain: `The headers tree for kernel ${release} names another kernel, so nothing was built.`,
    },);
  }
  return paths.treeDir;
}
