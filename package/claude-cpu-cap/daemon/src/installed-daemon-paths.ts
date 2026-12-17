/**
 Paths of the installed watcher copies and of the toolchain node the service runs them with.

 The service's `ExecStart` names `current` under the installed daemon directory, and the installer points that
 symbolic link at one release directory in one rename after the new copy has started. Each release directory holds
 its own complete bundle, so replacing the link changes which file the service runs without rewriting any file a
 running process has open.

 @module
 */

import { join, } from 'node:path';

/**
 Home-relative folders of the installed daemon copies.
 */
export const INSTALLED_DAEMON_DIRECTORY_PARTS: readonly string[] = [
  '.local',
  'share',
  'claude-cpu-cap',
  'daemon',
];

/**
 Name of the folder inside the installed daemon directory that holds one directory per release.
 */
export const RELEASES_DIRECTORY_NAME = 'releases';

/**
 Name of the symbolic link that points at the release the service runs.
 */
export const CURRENT_RELEASE_LINK_NAME = 'current';

/**
 Name of the built watcher bundle inside each release directory.
 */
export const DAEMON_BUNDLE_FILE_NAME = 'cpu-watch.mjs';

/**
 Home-relative path of the toolchain node link the installed unit's `ExecStart` runs the bundle with.
 */
export const DEFAULT_NODE_PATH_PARTS: readonly string[] = [
  '.local',
  'share',
  'monochromatic-dev',
  'toolchain-global',
  'exposure',
  'node',
];

/**
 Raised when an installed copy cannot be placed, checked or switched to, or when the install command line is
 unusable.
 */
export class InstalledCopyError extends Error {
  /**
   Creates one install error with its explanation.

   @param message - what failed and what the operator can do about it

   @param options - optional cause from the failed operation

   @example
   ```ts
   new InstalledCopyError('the new copy did not start', { cause: error, },);
   ```
   */
  public constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'InstalledCopyError';
  }
}

/**
 Absolute folder holding the installed daemon's releases and its `current` link.

 @param home - home folder the installation belongs to

 @returns absolute installed daemon directory

 @example
 ```ts
 installedDaemonDirectory('/home/example',); // '/home/example/.local/share/claude-cpu-cap/daemon'
 ```
 */
export function installedDaemonDirectory(home: string,): string {
  return join(
    home,
    ...INSTALLED_DAEMON_DIRECTORY_PARTS,
  );
}

/**
 Absolute folder holding every installed release directory.

 @param daemonDirectory - installed daemon directory

 @returns absolute releases directory

 @example
 ```ts
 releasesDirectoryOf('/home/example/.local/share/claude-cpu-cap/daemon',);
 ```
 */
export function releasesDirectoryOf(daemonDirectory: string,): string {
  return join(
    daemonDirectory,
    RELEASES_DIRECTORY_NAME,
  );
}

/**
 Absolute path of the release directory with one content digest.

 @param daemonDirectory - installed daemon directory

 @param releaseName - release directory name, the bundle's content digest

 @returns absolute release directory

 @example
 ```ts
 releaseDirectoryOf({ daemonDirectory: '/d', releaseName: 'abc', },); // '/d/releases/abc'
 ```
 */
export function releaseDirectoryOf({
  daemonDirectory,
  releaseName,
}: Readonly<{
  daemonDirectory: string;
  releaseName: string;
}>): string {
  return join(
    releasesDirectoryOf(daemonDirectory,),
    releaseName,
  );
}

/**
 Absolute path of the bundle inside one release directory.

 @param daemonDirectory - installed daemon directory

 @param releaseName - release directory name, the bundle's content digest

 @returns absolute path of the built watcher bundle

 @example
 ```ts
 installedBundlePath({ daemonDirectory: '/d', releaseName: 'abc', },); // '/d/releases/abc/cpu-watch.mjs'
 ```
 */
export function installedBundlePath({
  daemonDirectory,
  releaseName,
}: Readonly<{
  daemonDirectory: string;
  releaseName: string;
}>): string {
  return join(
    releaseDirectoryOf({
      daemonDirectory,
      releaseName,
    },),
    DAEMON_BUNDLE_FILE_NAME,
  );
}

/**
 Absolute path of the symbolic link the unit's `ExecStart` names.

 @param daemonDirectory - installed daemon directory

 @returns absolute path of the `current` link

 @example
 ```ts
 currentReleaseLinkOf('/home/example/.local/share/claude-cpu-cap/daemon',);
 ```
 */
export function currentReleaseLinkOf(daemonDirectory: string,): string {
  return join(
    daemonDirectory,
    CURRENT_RELEASE_LINK_NAME,
  );
}

/**
 Target text a `current` link carries for one release, relative to the link's own directory.

 @param releaseName - release directory name

 @returns relative link target naming the release directory

 @example
 ```ts
 currentLinkTargetFor('abc',); // 'releases/abc'
 ```
 */
export function currentLinkTargetFor(releaseName: string,): string {
  return `${RELEASES_DIRECTORY_NAME}/${releaseName}`;
}

/**
 Default node executable the service runs the installed bundle with, through the toolchain's exposure farm.

 @param home - home folder the installation belongs to

 @returns absolute path of the toolchain node link

 @example
 ```ts
 defaultNodePath('/home/example',);
 ```
 */
export function defaultNodePath(home: string,): string {
  return join(
    home,
    ...DEFAULT_NODE_PATH_PARTS,
  );
}
