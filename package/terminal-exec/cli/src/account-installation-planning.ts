/**
 Planning the account links, the files to replace, and the order that switches
 the entry point last.

 @module
 */

import {
  readFile,
  readlink,
  realpath,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ENTRY_ABSENT,
  InstallLauncherError,
  NO_MANIFEST,
} from './account-installation-constants.ts';
import {
  lstatIfPresent,
  sha256Of,
} from './account-installation-files.ts';
import type {
  ExistingFileState,
  InstalledManifest,
  ManifestRead,
  PlannedFile,
  PlannedLink,
} from './account-installation-types.ts';

/**
 Tagged logger for this module.
 */
const l = tagged({
  tag: 'account-installation-planning',
  l: tagged({ tag: 'terminal-exec', },),
},);

/**
 Reports whether one existing file was written by a build of this package.

 @param name - file name inside the bundle, used to look up known digests

 @param target - absolute path of the file a new build would replace

 @param newSha256 - digest of the new build's file

 @param manifest - manifest the last install wrote, or {@link NO_MANIFEST}

 @param preManifestBuildSha256 - known digests of builds made before the manifest existed

 @returns the existing state, absent or build-written, or foreign

 @example
 ```ts
 await inspectExistingFile({ name: 'index.mjs', target, newSha256, manifest, preManifestBuildSha256 });
 ```
 */
export async function inspectExistingFile({
  name,
  target,
  newSha256,
  manifest,
  preManifestBuildSha256,
}: {
  readonly name: string;
  readonly target: string;
  readonly newSha256: string;
  readonly manifest: ManifestRead;
  readonly preManifestBuildSha256: ReadonlyMap<string, string>;
},): Promise<ExistingFileState> {
  /**
   Metadata of the target, absent when nothing is there.
   */
  const stats = await lstatIfPresent(target,);
  if (stats === ENTRY_ABSENT)
    return { kind: 'absent', };

  if (!stats.isFile())
    return { kind: 'foreign', };

  /**
   Bytes of the existing file.
   */
  const bytes = await readFile(target,);
  /**
   Digest of the existing file.
   */
  const existingSha256 = sha256Of(bytes,);

  if (existingSha256 === newSha256)
    return {
      kind: 'build',
      bytes,
    };

  /**
   Digest the last install recorded for this file, if any.
   */
  const recorded = manifest === NO_MANIFEST
    ? undefined
    : manifest.files[name];
  /**
   Digest of a known build made before manifests existed, if any.
   */
  const legacy = preManifestBuildSha256.get(name,);

  if ((recorded === existingSha256) || (legacy === existingSha256))
    return {
      kind: 'build',
      bytes,
    };

  l.debug(`'${target}' digest '${existingSha256}' is not a build digest for ${name}`,);
  return { kind: 'foreign', };
}

/**
 Plans one built module's action against the existing bundle.

 @param file - built module to install

 @param bundleDirectory - absolute bundle folder

 @param manifest - manifest of the existing install, or {@link NO_MANIFEST}

 @param preManifestBuildSha256 - known digests of earlier builds

 @returns the planned action for this module

 @throws when an existing path was not written by a build of this package

 @example
 ```ts
 await planBuiltFile({ file, bundleDirectory, manifest, preManifestBuildSha256 });
 ```
 */
export async function planBuiltFile({
  file,
  bundleDirectory,
  manifest,
  preManifestBuildSha256,
}: {
  readonly file: PlannedFile['file'];
  readonly bundleDirectory: string;
  readonly manifest: InstalledManifest | typeof NO_MANIFEST;
  readonly preManifestBuildSha256: ReadonlyMap<string, string>;
},): Promise<PlannedFile> {
  /**
   Absolute target of this built module in the bundle.
   */
  const target = join(
    bundleDirectory,
    file.name,
  );
  /**
   What is already at the target.
   */
  const existing = await inspectExistingFile({
    name: file.name,
    target,
    newSha256: file.sha256,
    manifest,
    preManifestBuildSha256,
  },);

  if (existing.kind === 'foreign') {
    throw new InstallLauncherError(
      `'${target}' was not written by a build of this package; refusing to replace it, nothing changed`,
    );
  }

  if (existing.kind === 'absent') {
    return {
      file,
      target,
      action: 'create',
    };
  }

  /**
   Whether the existing bytes already equal the new build.
   */
  const unchanged = (existing.bytes
    .byteLength
    === file.bytes
      .byteLength)
    && (sha256Of(existing.bytes,) === file.sha256);
  return {
    file,
    target,
    action: unchanged
      ? 'keep'
      : 'replace',
  };
}

/**
 Plans one account link: create when absent, keep when it already points at this copy.

 @param linkPath - absolute path of the account link

 @param expectedTarget - absolute path the link must point at

 @returns whether the link must be created

 @throws when something else already occupies the path

 @example
 ```ts
 await planAccountLink({ linkPath, expectedTarget });
 ```
 */
export async function planAccountLink({
  linkPath,
  expectedTarget,
}: {
  readonly linkPath: string;
  readonly expectedTarget: string;
},): Promise<PlannedLink> {
  /**
   Metadata of the link path, absent when nothing is there.
   */
  const stats = await lstatIfPresent(linkPath,);
  if (stats === ENTRY_ABSENT) {
    return {
      linkPath,
      action: 'create',
    };
  }

  if (!stats.isSymbolicLink()) {
    throw new InstallLauncherError(
      `'${linkPath}' already exists and is not a symbolic link; refusing to replace it, nothing changed`,
    );
  }

  /**
   Text of the existing symbolic link.
   */
  const linkTarget = await readlink(linkPath,);
  /**
   Absolute target the existing link reaches.
   */
  const resolvedTarget = resolve(
    dirname(linkPath,),
    linkTarget,
  );
  if ((resolvedTarget !== expectedTarget) && (!await reachesSameFile({
    linkPath,
    expectedTarget,
  },))) {
    throw new InstallLauncherError(
      `'${linkPath}' points to '${linkTarget}', not to this copy at '${expectedTarget}'; refusing to replace it, nothing changed`,
    );
  }
  return {
    linkPath,
    action: 'keep',
  };
}

/**
 Reports whether two paths resolve through symbolic links to the same file.

 @param linkPath - existing link whose chain is followed

 @param expectedTarget - expected file of this copy

 @returns whether both resolve to one file, false when either is missing or unresolvable

 @example
 ```ts
 await reachesSameFile({ linkPath: '/home/example/.local/bin/xdg-terminal-exec', expectedTarget: '/home/example/.local/bin/.terminal-launches/index.mjs' });
 ```
 */
async function reachesSameFile({
  linkPath,
  expectedTarget,
}: {
  readonly linkPath: string;
  readonly expectedTarget: string;
},): Promise<boolean> {
  try {
    /**
     Real paths of the link and of this copy's entry point.
     */
    const resolvedPaths = await Promise.all([
      realpath(linkPath,),
      realpath(expectedTarget,),
    ],);
    return resolvedPaths[0] === resolvedPaths[1];
  }
  catch (error) {
    l.debug(`resolving '${linkPath}' against '${expectedTarget}' failed: ${caughtValueText(error,)}`,);
    return false;
  }
}
