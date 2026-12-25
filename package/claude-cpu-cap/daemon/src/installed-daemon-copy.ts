/**
 Installing a built watcher copy and its notification library into a release directory of their own and switching the
 service's `current` link to it in one rename, only after the copied bundle has passed its start check.

 A failed start check removes the new release and leaves `current` and the previous release untouched, so an update that
 does not start, or cannot open its library, leaves the old copy in place and the caller reports why. Older release
 directories are removed after a successful switch: every release is self-contained, and a running watcher keeps its
 loaded code and its library, which it opened when it started.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  currentLinkTargetOf,
  NO_CURRENT_TARGET,
  placeRelease,
  pointCurrentAt,
  releaseNameOf,
  removeOtherReleases,
} from './installed-daemon-releases.ts';
import {
  currentReleaseLinkOf,
  installedBundlePath,
  installedDaemonDirectory,
  InstalledCopyError,
  releaseDirectoryOf,
  releasesDirectoryOf,
} from './installed-daemon-paths.ts';
import {
  checkInstalledDaemonStarts,
  START_CHECK_TIMEOUT_MILLISECONDS,
} from './installed-daemon-start-check.ts';

/**
 Reads a built file to install, throwing one install error when it cannot be read.

 @param path - built file to copy

 @param what - words the error names the file by

 @returns complete file contents

 @throws InstalledCopyError when the file cannot be read
 */
async function readBuiltFileOrThrow({
  path,
  what,
}: Readonly<{
  path: string;
  what: string;
}>,): Promise<Buffer> {
  try {
    return await readFile(path,);
  }
  catch (error) {
    throw new InstalledCopyError(
      `cannot read ${what} ${path}: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 What one installation did.

 `previousTarget` is absent when the `current` link held no target before; `currentChanged` says whether the new target
 differs from the value that was there.
 */
export type InstalledCopyResult = Readonly<{
  readonly daemonDirectory: string;
  readonly releaseName: string;
  readonly releaseDirectory: string;
  readonly installedBundlePath: string;
  readonly currentLink: string;
  readonly previousTarget?: string;
  readonly currentChanged: boolean;
  readonly removedReleaseNames: readonly string[];
  readonly removalWarnings: readonly string[];
}>;

/**
 Installs one built watcher bundle beside its notification library and points `current` at them after the bundle's start
 check passes.

 @param home - home folder the installation belongs to

 @param bundlePath - built bundle file to copy

 @param libraryPath - built notification library to place beside it

 @param nodePath - node executable the service runs the bundle with

 @param probeTimeoutMilliseconds - deadline for the start check

 @returns what was placed and switched

 @throws InstalledCopyError when the bundle or the library cannot be read, the release folder conflicts with the bytes, or
   the new copy does not start; in every case the previous `current` link is left as it was

 @example
 ```ts
 await installBuiltDaemonCopy({ home: '/home/example', bundlePath, libraryPath, nodePath: '/usr/bin/node', },);
 ```
 */
export async function installBuiltDaemonCopy({
  home,
  bundlePath,
  libraryPath,
  nodePath,
  probeTimeoutMilliseconds = START_CHECK_TIMEOUT_MILLISECONDS,
}: Readonly<{
  home: string;
  bundlePath: string;
  libraryPath: string;
  nodePath: string;
  probeTimeoutMilliseconds?: number;
}>): Promise<InstalledCopyResult> {
  /**
   Complete bytes of the built bundle to install.
   */
  const bundle = await readBuiltFileOrThrow({
    path: bundlePath,
    what: 'the built watcher bundle',
  },);
  /**
   Complete bytes of the notification library to place beside it.
   */
  const library = await readBuiltFileOrThrow({
    path: libraryPath,
    what: 'the built notification library',
  },);
  /**
   Release directory name derived from both files' bytes.
   */
  const releaseName = releaseNameOf({
    bundle,
    library,
  },);
  /**
   Installed daemon directory holding releases and the current link.
   */
  const daemonDirectory = installedDaemonDirectory(home,);
  /**
   Directory holding every release directory.
   */
  const releasesDirectory = releasesDirectoryOf(daemonDirectory,);
  await mkdir(
    releasesDirectory,
    { recursive: true, },
  );
  /**
   Whether this call created the release directory.
   */
  const createdRelease = await placeRelease({
    releasesDirectory,
    releaseName,
    bundle,
    library,
  },);
  /**
   Absolute path of the installed bundle inside its release directory.
   */
  const installedBundle = installedBundlePath({
    daemonDirectory,
    releaseName,
  },);
  /**
   Result of starting the copied bundle under a disposable path fixture.
   */
  const startCheck = await checkInstalledDaemonStarts({
    home,
    nodePath,
    copyPath: installedBundle,
    timeoutMilliseconds: probeTimeoutMilliseconds,
  },);
  /**
   Path of the `current` link.
   */
  const currentLink = currentReleaseLinkOf(daemonDirectory,);
  if (!startCheck.ok) {
    /**
     Note about a failed release directory this call created that could not be removed.
     */
    let cleanupNote = '';
    if (createdRelease) {
      try {
        await rm(
          releaseDirectoryOf({
            daemonDirectory,
            releaseName,
          },),
          {
            recursive: true,
            force: true,
          },
        );
      }
      catch (cleanupError) {
        cleanupNote = ` The failed release folder ${releaseDirectoryOf({
          daemonDirectory,
          releaseName,
        },)} could not be removed: ${caughtValueText(cleanupError,)}`;
      }
    }
    /**
     What the current link held before this attempt.
     */
    const currentTarget = await currentLinkTargetOf(currentLink,);
    /**
     Sentence naming what remains current.
     */
    const remains = currentTarget === NO_CURRENT_TARGET
      ? 'no copy was installed before this attempt'
      : `current still points at ${currentTarget}`;
    throw new InstalledCopyError(
      `the new copy ${installedBundle} did not start with ${nodePath}: ${startCheck.detail}. The previous copy was left as it was: ${remains}.${cleanupNote}`,
    );
  }
  /**
   Target `current` held before it was replaced.
   */
  const previousTarget = await currentLinkTargetOf(currentLink,);
  /**
   Relative target written to the new link.
   */
  const target = await pointCurrentAt({
    daemonDirectory,
    releaseName,
  },);
  /**
   Older release removals and warnings collected after the switch.
   */
  const cleanup = await removeOtherReleases({
    releasesDirectory,
    keepName: releaseName,
  },);
  return {
    daemonDirectory,
    releaseName,
    releaseDirectory: releaseDirectoryOf({
      daemonDirectory,
      releaseName,
    },),
    installedBundlePath: installedBundle,
    currentLink,
    ...previousTarget === NO_CURRENT_TARGET ? {} : { previousTarget, },
    currentChanged: previousTarget !== target,
    removedReleaseNames: cleanup.removed,
    removalWarnings: cleanup.warnings,
  };
}
