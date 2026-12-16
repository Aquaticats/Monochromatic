/**
 Installs the built terminal launcher into an account and brings an installed
 copy up to date.

 The account installation is two links in `~/.local/bin` to the bundle folder
 `.terminal-launches` beside them. The bundle may hold files no build of this
 package wrote, such as the Konsole diagnostics installed there. Those files
 stay untouched. New modules are written beside the old ones and only the entry
 point is switched, by one rename, after every module it imports is in place,
 so a program starting a terminal during the update finds the old copy whole or
 the new copy whole.

 @module
 */

import {
  chmod,
  mkdir,
  readdir,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  parseManifest,
  readBuiltFiles,
} from './account-installation-build.ts';
import { describeChanges, } from './account-installation-changes.ts';
import {
  ACCOUNT_BIN_RELATIVE_DIRECTORY,
  ACCOUNT_LINK_NAMES,
  ACCOUNT_LINK_TARGET,
  BUNDLE_DIRECTORY_NAME,
  ENTRY_ABSENT,
  ENTRY_POINT_NAME,
  FILE_ABSENT,
  InstallLauncherError,
  MANIFEST_FILE_NAME,
  MODULE_FILE_MODE,
  NO_MANIFEST,
  PRE_MANIFEST_BUILD_SHA256,
  PRIVATE_DIRECTORY_MODE,
} from './account-installation-constants.ts';
import {
  lstatIfPresent,
  readFileIfPresent,
  writeFileBeside,
} from './account-installation-files.ts';
import type {
  AccountInstallationResult,
  InstallLauncherOptions,
  InstalledManifest,
  PlannedFile,
  PlannedLink,
} from './account-installation-types.ts';
import {
  planAccountLink,
  planBuiltFile,
} from './account-installation-planning.ts';

export { InstallLauncherError, } from './account-installation-constants.ts';
export type {
  AccountInstallationResult,
  InstallLauncherOptions,
} from './account-installation-types.ts';

/**
 Tagged logger for this module.
 */
const l = tagged({
  tag: 'account-installation',
  l: tagged({ tag: 'terminal-exec', },),
},);

/**
 Installs the built launcher into `home`, or brings an installed copy up to date.

 @param home - account home folder to install into

 @param builtDirectory - folder holding the built `index.mjs` and its modules

 @param preManifestBuildSha256 - known digests of builds made before manifests existed

 @param beforeEntryPointSwitch - hook called after staging and before the entry point rename

 @returns the changes made, and whether the copy was already current

 @throws when an existing path is not something this package's build wrote, or a
   link occupies a name without pointing at this copy

 @example
 ```ts
 await installLauncher({ home: '/home/example', builtDirectory: 'dist/final/node', });
 ```
 */
export async function installLauncher({
  home,
  builtDirectory,
  preManifestBuildSha256 = PRE_MANIFEST_BUILD_SHA256,
  beforeEntryPointSwitch,
}: InstallLauncherOptions,): Promise<AccountInstallationResult> {
  l.debug(`installing built launcher from '${builtDirectory}' into home '${home}'`,);

  /**
   Folder holding the account links and the bundle folder.
   */
  const binDirectory = join(
    home,
    ACCOUNT_BIN_RELATIVE_DIRECTORY,
  );
  /**
   Folder holding installed modules and files of other tools.
   */
  const bundleDirectory = join(
    binDirectory,
    BUNDLE_DIRECTORY_NAME,
  );
  /**
   Path of the manifest the last install wrote.
   */
  const manifestPath = join(
    bundleDirectory,
    MANIFEST_FILE_NAME,
  );
  /**
   Metadata of the bundle folder, or {@link ENTRY_ABSENT}.
   */
  const bundleStats = await lstatIfPresent(bundleDirectory,);
  if ((bundleStats !== ENTRY_ABSENT) && (!bundleStats.isDirectory())) {
    throw new InstallLauncherError(
      `'${bundleDirectory}' exists and is not a directory; refusing to replace it, nothing changed`,
    );
  }
  /**
   Whether an installed bundle folder is already there.
   */
  const bundleExists = bundleStats !== ENTRY_ABSENT;
  /**
   Built modules to install now.
   */
  const builtFiles = await readBuiltFiles({ builtDirectory, },);
  /**
   Plan of each account link, checked before any file is written.
   */
  const linkPlans: readonly PlannedLink[] = await Promise.all(ACCOUNT_LINK_NAMES.map(async function planByName(name,) {
    return await planAccountLink({
      linkPath: join(
        binDirectory,
        name,
      ),
      expectedTarget: join(
        bundleDirectory,
        ENTRY_POINT_NAME,
      ),
    },);
  },),);
  /**
   Bytes of the existing manifest, or {@link FILE_ABSENT}.
   */
  const existingManifestBytes = bundleExists
    ? await readFileIfPresent(manifestPath,)
    : FILE_ABSENT;
  /**
   Parsed manifest of the existing installation, or {@link NO_MANIFEST}.
   */
  const manifest = existingManifestBytes === FILE_ABSENT
    ? NO_MANIFEST
    : parseManifest({
      text: new TextDecoder().decode(existingManifestBytes,),
      path: manifestPath,
    },);
  /**
   One planned action per built module.
   */
  const filePlans: readonly PlannedFile[] = await Promise.all(builtFiles.map(async function planOne(file,) {
    return await planBuiltFile({
      file,
      bundleDirectory,
      manifest,
      preManifestBuildSha256,
    },);
  },),);
  /**
   Manifest to record after the files are in place.
   */
  const nextManifest: InstalledManifest = {
    files: Object.fromEntries(builtFiles.map(function entryFor(file,) {
      return [
        file.name,
        file.sha256,
      ];
    },),),
  };
  /**
   Canonical manifest text for the installed files.
   */
  const nextManifestText = `${JSON.stringify(
    nextManifest,
    undefined,
    2,
  )}\n`;
  /**
   Existing manifest text decoded, or absent.
   */
  const existingManifestText = existingManifestBytes === FILE_ABSENT
    ? undefined
    : new TextDecoder().decode(existingManifestBytes,);
  /**
   Whether the manifest must be written.
   */
  const writeManifest = existingManifestText !== nextManifestText;
  /**
   Every user-facing change this run makes.
   */
  const changes = describeChanges({
    filePlans,
    manifestPath,
    manifestExists: existingManifestBytes !== FILE_ABSENT,
    writeManifest,
    linkPlans,
  },);

  if (changes.length === 0) {
    l.debug('account launcher copy is current; nothing changed',);
    return {
      changes: [],
      current: true,
    };
  }

  if (!bundleExists) {
    await mkdir(
      binDirectory,
      { recursive: true, },
    );
    await mkdir(
      bundleDirectory,
      { mode: PRIVATE_DIRECTORY_MODE, },
    );
    await chmod(
      bundleDirectory,
      PRIVATE_DIRECTORY_MODE,
    );
  }

  /**
   Modules to write before the entry point switch.
   */
  const beforeSwitch = filePlans.filter(function beforeEntry(plan,) {
    return (plan.action !== 'keep') && (plan.file
      .name
      !== ENTRY_POINT_NAME);
  },);
  await Promise.all(beforeSwitch.map(async function writeBefore(plan,) {
    await writeFileBeside({
      directory: bundleDirectory,
      name: plan.file
        .name,
      bytes: plan.file
        .bytes,
      mode: plan.file
        .mode,
    },);
  },));
  /**
   Entry point plan, present unless the entry point already matches.
   */
  const entryPlan = filePlans.find(function entryOf(plan,) {
    return (plan.file
      .name
      === ENTRY_POINT_NAME) && (plan.action !== 'keep');
  },);
  if (entryPlan !== undefined) {
    await beforeEntryPointSwitch?.();
    await writeFileBeside({
      directory: bundleDirectory,
      name: entryPlan.file
        .name,
      bytes: entryPlan.file
        .bytes,
      mode: entryPlan.file
        .mode,
    },);
  }
  if (writeManifest) {
    await writeFileBeside({
      directory: bundleDirectory,
      name: MANIFEST_FILE_NAME,
      bytes: nextManifestText,
      mode: MODULE_FILE_MODE,
    },);
  }
  await Promise.all(linkPlans
    .filter(function creates(plan,) {
      return plan.action === 'create';
    },)
    .map(async function makeLink(plan,) {
      await symlink(
        ACCOUNT_LINK_TARGET,
        plan.linkPath,
      );
    },));

  return {
    changes,
    current: false,
  };
}
