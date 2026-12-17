/**
 Installing a built watcher copy into a release directory of its own and switching the service's `current` link to it in
 one rename, only after the copied bundle has passed its start check.

 A failed start check removes the new release and leaves `current` and the previous release untouched, so an update that
 does not start leaves the old copy in place and the caller reports why. Older release directories are removed after a
 successful switch, since every release is self-contained and a running process keeps its loaded code.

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
 Reads the bundle file to install, throwing one install error when it cannot be read.

 @param bundlePath - built bundle file to copy

 @returns complete bundle contents

 @throws InstalledCopyError when the file cannot be read
 */
async function readBundleOrThrow(bundlePath: string,): Promise<Buffer> {
  try {
    return await readFile(bundlePath,);
  }
  catch (error) {
    throw new InstalledCopyError(
      `cannot read the built watcher bundle ${bundlePath}: ${caughtValueText(error,)}`,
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
 Installs one built watcher bundle and points `current` at it after its start check passes.

 @param home - home folder the installation belongs to

 @param bundlePath - built bundle file to copy

 @param nodePath - node executable the service runs the bundle with

 @param probeTimeoutMilliseconds - deadline for the start check

 @returns what was placed and switched

 @throws InstalledCopyError when the bundle cannot be read, the release folder conflicts with the bytes, or the new copy
   does not start; in every case the previous `current` link is left as it was

 @example
 ```ts
 await installBuiltDaemonCopy({ home: '/home/example', bundlePath: '/repo/dist/cpu-watch.mjs', nodePath: '/usr/bin/node', },);
 ```
 */
export async function installBuiltDaemonCopy({
  home,
  bundlePath,
  nodePath,
  probeTimeoutMilliseconds = START_CHECK_TIMEOUT_MILLISECONDS,
}: Readonly<{
  home: string;
  bundlePath: string;
  nodePath: string;
  probeTimeoutMilliseconds?: number;
}>): Promise<InstalledCopyResult> {
  /**
   Complete bytes of the built bundle to install.
   */
  const bytes = await readBundleOrThrow(bundlePath,);
  /**
   Release directory name derived from the bundle bytes.
   */
  const releaseName = releaseNameOf(bytes,);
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
    bytes,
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
