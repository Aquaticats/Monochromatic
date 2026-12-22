/**
 Staging a built Node entry as an installed package in the invented home.

 A package whose README tells a person to run it as
 `node node_modules/<package name>/<built entry>` declares no executable
 command to stage in the input bin folder. This module places the built entry
 and its runtime dependencies under the staged input home, and the recording
 container copies that tree into the invented home before the shell starts.
 */

import {
  access,
  copyFile,
  cp,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  constants,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  packageDirectoryOf,
  stageCliDependencies,
} from './cli-dependencies.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  stageInstalledBinWrappers,
} from './installed-home-bin.ts';
import {
  packageNameOf,
} from './package-manifest-dependencies.ts';
import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 Name of the staged home folder the recording container copies into the
 invented home.
 */
export const INSTALLED_HOME_DIRECTORY_NAME = 'home';

/**
 Whether a path exists and can be read.

 @param path - path to check

 @returns whether access succeeds
 */
async function canAccess(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      constants.R_OK,
    );
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Reads the package manifest's `files` entries that name shipped package files.

 @param packageDirectory - package folder holding the manifest

 @returns normalized relative paths from the manifest `files` array

 @throws RecordingEnvironmentError when `files` is not an array of safe paths
 */
async function publishedPackageFiles(packageDirectory: string,): Promise<readonly string[]> {
  /**
   Manifest text of the package being staged.
   */
  const manifestText = await readFile(
    join(
      packageDirectory,
      'package.json',
    ),
    'utf8',
  );
  /**
   Parsed manifest object for reading its file allowlist.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (!isUnknownRecord(manifest,)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} is not an object`,
    );
  }
  /**
   Raw `files` field of the manifest, absent for packages without an allowlist.
   */
  const { files, } = manifest;
  if (files === undefined)
    return [];
  if (!Array.isArray(files,)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} has a non-array files field`,
    );
  }
  /**
   Checked paths shipped beside the built entry.
   */
  const paths: string[] = [];
  for (const entry of files) {
    if ((typeof entry) !== 'string') {
      throw new RecordingEnvironmentError(
        `package.json of ${packageDirectory} has a non-string files entry`,
      );
    }
    /**
     Normalized path of one shipped file or folder.
     */
    const normalized = normalizedHomeFilePath(entry,);
    if (normalized === UNSAFE_PATH) {
      throw new RecordingEnvironmentError(
        `package.json of ${packageDirectory} names files entry "${entry}" outside the package`,
      );
    }
    paths.push(normalized,);
  }
  return paths;
}

/**
 Stages a built package entry at
 `<inputDirectory>/home/node_modules/<package name>/<entry path>`, its manifest
 and `files` entries beside the entry, and its runtime dependencies under
 `<inputDirectory>/home/node_modules`.

 @param cliExecutablePath - host path of the built CLI entry

 @param inputDirectory - host staging input folder mounted read-only inside the
   recording container

 @throws RecordingEnvironmentError when the package manifest has no usable name,
   has an invalid `files` field or the entry path is unsafe

 @example
 ```ts
 await stageInstalledHomePackage({
   cliExecutablePath: 'package/demo/cli/dist/final/node/index.mjs',
   inputDirectory: '/cache/staging/input',
 });
 ```
 */
export async function stageInstalledHomePackage({
  cliExecutablePath,
  inputDirectory,
  packageFiles,
}: {
  readonly cliExecutablePath: string;
  readonly inputDirectory: string;
  readonly packageFiles?: readonly string[];
},): Promise<void> {
  /**
   Absolute path of the built entry being staged.
   */
  const absoluteEntryPath = resolve(cliExecutablePath,);
  /**
   Package folder holding the manifest that names the installed package.
   */
  const packageDirectory = await packageDirectoryOf(absoluteEntryPath,);
  /**
   Package name used as the installed folder path.
   */
  const packageName = await packageNameOf(packageDirectory,);
  /**
   Normalized package name segments, refusing anything that leaves home.
   */
  const normalizedPackageName = normalizedHomeFilePath(packageName,);
  if (normalizedPackageName === UNSAFE_PATH) {
    throw new RecordingEnvironmentError(
      `package name "${packageName}" cannot be installed in the invented home`,
    );
  }
  /**
   Built entry path relative to its package folder.
   */
  const relativeEntryPath = relative(
    packageDirectory,
    absoluteEntryPath,
  );
  /**
   Normalized relative entry path, refusing anything that leaves home.
   */
  const normalizedEntryPath = normalizedHomeFilePath(relativeEntryPath,);
  if (normalizedEntryPath === UNSAFE_PATH) {
    throw new RecordingEnvironmentError(
      `built entry "${cliExecutablePath}" cannot be installed under the package folder`,
    );
  }
  /**
   Folder inside the staged home that holds the installed package.
   */
  const installedDirectory = join(
    inputDirectory,
    INSTALLED_HOME_DIRECTORY_NAME,
    'node_modules',
    ...normalizedPackageName.split('/',),
  );
  /**
   Destination path of the built entry inside the staged home.
   */
  const stagedEntryPath = join(
    installedDirectory,
    normalizedEntryPath,
  );
  await mkdir(
    dirname(stagedEntryPath,),
    { recursive: true, },
  );
  await copyFile(
    join(
      packageDirectory,
      'package.json',
    ),
    join(
      installedDirectory,
      'package.json',
    ),
  );
  /**
   Package paths to ship beside the entry: the scenario's list or the manifest's.
   */
  const shippedEntries = packageFiles ?? await publishedPackageFiles(packageDirectory,);
  for (const entry of shippedEntries) {
    /**
     Path of this shipped entry in the package folder.
     */
    const source = join(
      packageDirectory,
      entry,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- checks each shipped path before copying it.
    if (!(await canAccess(source,)))
      continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- copies each shipped package entry in manifest order.
    await cp(
      source,
      join(
        installedDirectory,
        entry,
      ),
      {
        recursive: true,
        dereference: true,
      },
    );
  }
  await copyFile(
    absoluteEntryPath,
    stagedEntryPath,
  );
  await stageCliDependencies({
    cliExecutablePath: absoluteEntryPath,
    binDirectory: join(
      inputDirectory,
      INSTALLED_HOME_DIRECTORY_NAME,
    ),
    entryDirectory: dirname(stagedEntryPath,),
    declaredDependencyDirectory: packageDirectory,
  },);
  await stageInstalledBinWrappers({
    inputDirectory,
    packageDirectory,
    packageName,
  },);
}

/**
 Copies the staged installed package tree into the invented home when a
 package was staged there.

 @param inputDirectory - staged input folder mounted inside the container

 @param homeDirectory - invented home folder receiving the tree

 @example
 ```ts
 await placeInstalledHomePackage({
   inputDirectory: '/recording/input',
   homeDirectory: '/home/recorder',
 });
 ```
 */
export async function placeInstalledHomePackage({
  inputDirectory,
  homeDirectory,
}: {
  readonly inputDirectory: string;
  readonly homeDirectory: string;
},): Promise<void> {
  /**
   Staged home folder holding the installed package tree.
   */
  const stagedHomeDirectory = join(
    inputDirectory,
    INSTALLED_HOME_DIRECTORY_NAME,
  );
  if ((!await canAccess(stagedHomeDirectory,)))
    return;
  await cp(
    stagedHomeDirectory,
    homeDirectory,
    { recursive: true, },
  );
}
