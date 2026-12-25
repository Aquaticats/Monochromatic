/**
 Release directories and the `current` link the installed watcher service runs through.

 A release holds the watcher bundle and the notification library it opens, is named by one SHA-256 digest of both, is
 placed by renaming a staging directory inside the releases directory, and is selected by replacing the `current` symbolic
 link with a sibling link renamed over it.

 @module
 */

import type { Stats, } from 'node:fs';
import { createHash, } from 'node:crypto';
import {
  chmod,
  lstat,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  rename,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isMissingFile, } from './files.ts';
import {
  CURRENT_RELEASE_LINK_NAME,
  currentLinkTargetFor,
  currentReleaseLinkOf,
  DAEMON_BUNDLE_FILE_NAME,
  InstalledCopyError,
  NOTIFICATION_LIBRARY_FILE_NAME,
} from './installed-daemon-paths.ts';

/**
 Permission bits of an installed bundle or library file.
 */
const RELEASE_FILE_MODE = 0o644;

/**
 Permission bits of one release directory.
 */
const RELEASE_DIRECTORY_MODE = 0o755;

/**
 Sentinel returned when the `current` path is absent or is not a symbolic link.
 */
export const NO_CURRENT_TARGET: unique symbol = Symbol('installed-daemon/current-link-has-no-target',);

/**
 Sentinel returned when a release directory lacks one of its files.
 */
const NO_FILE_BYTES: unique symbol = Symbol('installed-daemon/release-lacks-a-file',);

/**
 Sentinel returned when a release path is absent.
 */
const RELEASE_ABSENT: unique symbol = Symbol('installed-daemon release directory has no entry at its path',);

/**
 Target text of the `current` link, when it is a symbolic link.

 @param currentLink - absolute path of the link

 @returns the link's target text, or {@link NO_CURRENT_TARGET}

 @example
 ```ts
 await currentLinkTargetOf('~/.local/share/claude-cpu-cap/daemon/current',);
 ```
 */
export async function currentLinkTargetOf(currentLink: string,): Promise<string | typeof NO_CURRENT_TARGET> {
  try {
    /**
     Metadata of the link path itself.
     */
    const stats = await lstat(currentLink,);
    if (!stats.isSymbolicLink()) return NO_CURRENT_TARGET;
    return await readlink(currentLink,);
  }
  catch (error) {
    if (isMissingFile(error,)) return NO_CURRENT_TARGET;
    throw error;
  }
}

/**
 SHA-256 digest of some bytes.

 @param bytes - what to digest

 @returns the digest itself
 */
function digestOf(bytes: Uint8Array,): Buffer {
  return createHash('sha256',)
    .update(bytes,)
    .digest();
}

/**
 Name of the release directory that holds one bundle beside one library: the SHA-256 digest of their two SHA-256 digests,
 so a change of either is another release, and the two cannot be confused with each other.

 @param bundle - watcher bundle contents

 @param library - notification library contents

 @returns lowercase SHA-256 hexadecimal digest

 @example
 ```ts
 releaseNameOf({ bundle: await readFile(bundlePath,), library: await readFile(libraryPath,), },);
 ```
 */
export function releaseNameOf({
  bundle,
  library,
}: Readonly<{
  bundle: Uint8Array;
  library: Uint8Array;
}>,): string {
  return createHash('sha256',)
    .update(digestOf(bundle,),)
    .update(digestOf(library,),)
    .digest('hex',);
}

/**
 Reads a file of a release directory, treating a missing file as absent.

 @param path - absolute path of the file

 @returns bytes, or {@link NO_FILE_BYTES} when the file is missing
 */
async function readFileIfPresent(path: string,): Promise<Buffer | typeof NO_FILE_BYTES> {
  try {
    return await readFile(path,);
  }
  catch (error) {
    if (isMissingFile(error,)) return NO_FILE_BYTES;
    throw error;
  }
}

/**
 Whether a file of a release directory holds exactly these bytes, treating a missing file as not holding them.

 @param path - absolute path of the file

 @param bytes - what it has to hold

 @returns whether it does

 @throws Error when the file is there and cannot be read
 */
async function holdsExactly({
  path,
  bytes,
}: Readonly<{
  path: string;
  bytes: Buffer;
}>,): Promise<boolean> {
  /**
   What the file holds.
   */
  const found = await readFileIfPresent(path,);
  return (found !== NO_FILE_BYTES) && found.equals(bytes,);
}

/**
 Reads metadata of a path, treating a missing path as absent.

 @param path - absolute path to inspect

 @returns metadata, or {@link RELEASE_ABSENT} when the path is missing
 */
async function lstatOf(path: string,): Promise<Stats | typeof RELEASE_ABSENT> {
  try {
    return await lstat(path,);
  }
  catch (error) {
    if (isMissingFile(error,)) return RELEASE_ABSENT;
    throw error;
  }
}

/**
 Places the bundle and the library in their own release directory when that directory does not already hold the same
 bytes.

 @param releasesDirectory - directory holding every release

 @param releaseName - release directory name, the digest of both files

 @param bundle - complete bundle contents

 @param library - complete notification library contents

 @returns whether this call created the release directory

 @throws InstalledCopyError when the release path exists but is not a directory holding exactly these bytes

 @example
 ```ts
 await placeRelease({ releasesDirectory, releaseName, bundle, library, },);
 ```
 */
export async function placeRelease({
  releasesDirectory,
  releaseName,
  bundle,
  library,
}: Readonly<{
  releasesDirectory: string;
  releaseName: string;
  bundle: Buffer;
  library: Buffer;
}>): Promise<boolean> {
  /**
   Directory the release would occupy.
   */
  const releaseDirectory = join(
    releasesDirectory,
    releaseName,
  );
  /**
   The files a release holds, under the names it holds them by.
   */
  const files = [
    {
      name: DAEMON_BUNDLE_FILE_NAME,
      bytes: bundle,
    },
    {
      name: NOTIFICATION_LIBRARY_FILE_NAME,
      bytes: library,
    },
  ] as const;
  /**
   Metadata of the release path, or {@link RELEASE_ABSENT} when absent.
   */
  const existing = await lstatOf(releaseDirectory,);
  if (existing !== RELEASE_ABSENT) {
    /**
     Whether each file of the existing release holds its bytes.
     */
    const held = existing.isDirectory()
      ? await Promise.all(files.map(async function isHeld({
        name,
        bytes,
      },): Promise<boolean> {
        return await holdsExactly({
          path: join(
            releaseDirectory,
            name,
          ),
          bytes,
        },);
      },),)
      : [false,];
    if (held.includes(false,)) {
      throw new InstalledCopyError(
        `the release folder ${releaseDirectory} is not a complete copy of ${releaseName}: remove that folder or install from a clean build`,
      );
    }
    return false;
  }
  /**
   Staging directory inside the releases folder, so its rename into place stays on one filesystem.
   */
  const stagingDirectory = await mkdtemp(join(
    releasesDirectory,
    `.${releaseName}.`,
  ),);
  try {
    await Promise.all(files.map(async function writeOne({
      name,
      bytes,
    },): Promise<void> {
      await writeFile(
        join(
          stagingDirectory,
          name,
        ),
        bytes,
        { mode: RELEASE_FILE_MODE, },
      );
    },),);
    await chmod(
      stagingDirectory,
      RELEASE_DIRECTORY_MODE,
    );
    await rename(
      stagingDirectory,
      releaseDirectory,
    );
    return true;
  }
  catch (error) {
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
}

/**
 Points the `current` link at one release, replacing any previous link in one rename of a sibling link.

 @param daemonDirectory - installed daemon directory

 @param releaseName - release directory name

 @returns the relative target text written

 @throws Error when the sibling link cannot be made or renamed into place

 @example
 ```ts
 await pointCurrentAt({ daemonDirectory, releaseName: 'abc', },); // 'releases/abc'
 ```
 */
export async function pointCurrentAt({
  daemonDirectory,
  releaseName,
}: Readonly<{
  daemonDirectory: string;
  releaseName: string;
}>): Promise<string> {
  /**
   Relative target the service follows through the link.
   */
  const target = currentLinkTargetFor(releaseName,);
  /**
   Sibling link name of this process.
   */
  const beside = join(
    daemonDirectory,
    `.${CURRENT_RELEASE_LINK_NAME}.${String(process.pid,)}.link`,
  );
  await rm(
    beside,
    { force: true, },
  );
  await symlink(
    target,
    beside,
  );
  try {
    await rename(
      beside,
      currentReleaseLinkOf(daemonDirectory,),
    );
  }
  catch (error) {
    await rm(
      beside,
      { force: true, },
    );
    throw error;
  }
  return target;
}

/**
 Removes every release directory except the one `current` now names.

 @param releasesDirectory - directory holding every release

 @param keepName - release directory name to keep

 @returns names removed and warnings for directories that could not be removed

 @example
 ```ts
 await removeOtherReleases({ releasesDirectory, keepName: 'abc', },);
 ```
 */
export async function removeOtherReleases({
  releasesDirectory,
  keepName,
}: Readonly<{
  releasesDirectory: string;
  keepName: string;
}>): Promise<Readonly<{
  removed: readonly string[];
  warnings: readonly string[];
}>> {
  /**
   Entries of the releases directory.
   */
  const entries = await readdir(
    releasesDirectory,
    { withFileTypes: true, },
  );
  /**
   Names of older release directories that were removed.
   */
  const removed: string[] = [];
  /**
   Descriptions of older release directories that could not be removed.
   */
  const warnings: string[] = [];
  await Promise.all(entries
    .filter(function isOlderRelease(entry,) {
      return entry.isDirectory() && (entry.name !== keepName);
    },)
    .map(async function removeOne(entry,): Promise<void> {
      /**
       Absolute path of the older release directory.
       */
      const path = join(
        releasesDirectory,
        entry.name,
      );
      try {
        await rm(
          path,
          {
            recursive: true,
            force: true,
          },
        );
        removed.push(entry.name,);
      }
      catch (error) {
        warnings.push(`could not remove older release ${path}: ${caughtValueText(error,)}`,);
      }
    },),);
  return {
    removed,
    warnings,
  };
}
