/**
 The artifact a red `plugin-bundles` check leaves, and the paths it may hold.

 The check copies only the bundle files its build changed into one checkout-local folder at their repository-relative
 paths. The workflow uploads that folder as the run's artifact. The command that takes it validates every path before
 writing anything, so an artifact can never write outside a committed bundle folder.

 Imports only `node:` modules and sibling files that do, because the workflow step runs with the runner's own Node.

 @module
 */

import {
  copyFile,
  mkdir,
  readdir,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import type { CommittedPluginBundle, } from './ci-push-checks-plugin-bundles-discovery.ts';
import type { GitStatusEntry, } from './ci-push-checks-plugin-bundles-git.ts';
import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';

//region Names

/**
 Name of the artifact a red `plugin-bundles` run keeps.
 */
export const PLUGIN_BUNDLES_ARTIFACT_NAME: string = 'plugin-bundles-built';

/**
 Folder inside the checkout where a red check gathers the built bundle files, from the repository root.
 */
export const PLUGIN_BUNDLES_ARTIFACT_FOLDER: string = 'target/plugin-bundles-built';

/**
 Pants target that runs the command taking a red run's built bundles.
 */
export const PLUGIN_BUNDLES_TAKE_TARGET: string = '//package/monorepo-task/core-exec:take.plugin.bundles';

/**
 The one command a stale-bundle red line names beside the build command.
 */
export const PLUGIN_BUNDLES_TAKE_COMMAND: string = `pants --no-pantsd run ${PLUGIN_BUNDLES_TAKE_TARGET}`;

//endregion Names

//region Validating a built bundle path

/**
 Whether one repository-relative path is a plain path below a folder, with no way out of it.

 @param path - repository-relative path to check

 @returns the path when every segment is a plain name, and nothing otherwise

 @example
 ```ts
 safeRelativePathOf({ path: 'package/a/bundle/node/index.mjs' });
 ```
 */
function safeRelativePathOf({ path, }: { readonly path: string; },): Absence<string> {
  if ((path === '') || path.startsWith('/',) || path.includes('\\',)) return NOTHING_FOUND;
  for (const segment of path.split('/',)) {
    if ((segment === '') || (segment === '.') || (segment === '..')) return NOTHING_FOUND;
  }
  return present(path,);
}

/**
 One path the artifact may hold, when it sits under the bundle folder the check named.

 @param folder - the package's built folder, from the repository root

 @param path - one repository-relative path from a Git status or an artifact

 @returns the path when it stays inside that folder, and nothing for a path that would leave it

 @example
 ```ts
 bundleFilePathWithinFolder({ folder: 'package/a/bundle/node', path: 'package/a/bundle/node/index.mjs' });
 ```
 */
export function bundleFilePathWithinFolder({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
},): Absence<string> {
  /**
   The path, when every segment is plain.
   */
  const safe = safeRelativePathOf({ path, },);
  if (!safe.present) return NOTHING_FOUND;
  return safe.value.startsWith(`${folder}/`,) ? present(safe.value,) : NOTHING_FOUND;
}

/**
 One path the artifact may hold, when it sits under one of the checkout's committed bundle folders.

 @param bundleFolders - every committed bundle folder of the checkout

 @param path - one repository-relative path from an artifact

 @returns the folder holding the path, and the path itself, or nothing for a path outside every bundle folder

 @example
 ```ts
 bundleFilePathWithinFolders({ bundleFolders: ['package/a/bundle/node'], path: 'package/a/bundle/node/index.mjs' });
 ```
 */
export function bundleFilePathWithinFolders({
  bundleFolders,
  path,
}: {
  readonly bundleFolders: readonly string[];
  readonly path: string;
},): Absence<{
  readonly folder: string;
  readonly path: string;
}> {
  /**
   The path, when every segment is plain.
   */
  const safe = safeRelativePathOf({ path, },);
  if (!safe.present) return NOTHING_FOUND;
  for (const folder of bundleFolders) {
    if (safe.value.startsWith(`${folder}/`,)) return present({
      folder,
      path: safe.value,
    },);
  }
  return NOTHING_FOUND;
}

//endregion Validating a built bundle path

//region Keeping built files for a red run

/**
 The files one differing bundle's build wrote that exist on disk and may be kept.

 Deleted files are left out because an artifact holds files, not absences, and a path that would leave the bundle
 folder is refused rather than copied.

 @param bundle - the bundle the check found differing

 @param entries - the files Git status reported under that bundle's built folder

 @returns each changed path that still exists, ordered and without repeats

 @example
 ```ts
 builtFilesToKeep({ bundle, entries });
 ```
 */
export function builtFilesToKeep({
  bundle,
  entries,
}: {
  readonly bundle: CommittedPluginBundle;
  readonly entries: readonly GitStatusEntry[];
},): readonly string[] {
  /**
   The paths gathered so far.
   */
  const paths = new Set<string>();
  for (const entry of entries) {
    if (entry.status.includes('D',)) continue;
    /**
     The entry's path, when it stays inside this bundle's folder.
     */
    const safe = bundleFilePathWithinFolder({
      folder: bundle.folder,
      path: entry.path,
    },);
    if (safe.present) paths.add(safe.value,);
  }
  return [...paths,].toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}

/**
 Copies one differing bundle's built files into the artifact folder at their repository-relative paths.

 @param cwd - the checkout root

 @param artifactFolder - the artifact folder, relative to the checkout root

 @param bundle - the bundle the check found differing

 @param entries - the files Git status reported under that bundle's built folder

 @returns the paths copied

 @example
 ```ts
 await keepBuiltBundleFiles({ cwd, artifactFolder: PLUGIN_BUNDLES_ARTIFACT_FOLDER, bundle, entries });
 ```
 */
export async function keepBuiltBundleFiles({
  cwd,
  artifactFolder,
  bundle,
  entries,
}: {
  readonly cwd: string;
  readonly artifactFolder: string;
  readonly bundle: CommittedPluginBundle;
  readonly entries: readonly GitStatusEntry[];
},): Promise<readonly string[]> {
  /**
   The changed built paths that exist.
   */
  const paths = builtFilesToKeep({
    bundle,
    entries,
  },);
  for (const path of paths) {
    /**
     Destination inside the artifact folder.
     */
    const destination = join(
      cwd,
      artifactFolder,
      path,
    );
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    await copyFile(
      join(
        cwd,
        path,
      ),
      destination,
    );
  }
  return paths;
}

/**
 Removes a previous artifact folder, so a green run leaves none of an earlier red run's files.

 @param cwd - the checkout root

 @param artifactFolder - the artifact folder, relative to the checkout root

 @example
 ```ts
 await clearPluginBundleArtifact({ cwd, artifactFolder: PLUGIN_BUNDLES_ARTIFACT_FOLDER });
 ```
 */
export async function clearPluginBundleArtifact({
  cwd,
  artifactFolder,
}: {
  readonly cwd: string;
  readonly artifactFolder: string;
},): Promise<void> {
  await rm(
    join(
      cwd,
      artifactFolder,
    ),
    {
      force: true,
      recursive: true,
    },
  );
}

//endregion Keeping built files for a red run

//region Reading the downloaded artifact

/**
 Collects every regular file under one folder as a repository-relative path.

 Symbolic links and entries that are neither files nor folders are reported as unsafe paths instead of followed.

 @param root - extracted artifact root

 @returns the relative paths and any non-file paths that were refused

 @example
 ```ts
 await artifactFilesOf({ root: '/artifact' });
 ```
 */
export async function artifactFilesOf({ root, }: { readonly root: string; },): Promise<{
  readonly files: readonly string[];
  readonly refused: readonly string[];
}> {
  /**
   The files found.
   */
  const files: string[] = [];
  /**
   The paths that were neither a regular file nor a folder.
   */
  const refused: string[] = [];
  /**
   Folders still to read, with their prefix from the artifact root.
   */
  const stack: { readonly absolute: string; readonly prefix: string }[] = [
    { absolute: root, prefix: '', },
  ];
  for (const item of stack) {
    /**
     Its entries.
     */
    const entries = await readdir(
      item.absolute,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       The path relative to the artifact root, with forward slashes.
       */
      const relative = item.prefix === '' ? entry.name : `${item.prefix}/${entry.name}`;
      if (entry.isDirectory()) {
        stack.push({
          absolute: join(item.absolute, entry.name,),
          prefix: relative,
        },);
        continue;
      }
      if (entry.isFile()) {
        files.push(relative,);
        continue;
      }
      refused.push(relative,);
    }
  }
  return {
    files: files.toSorted(function byPath(left: string, right: string,): number {
      return left.localeCompare(right,);
    },),
    refused,
  };
}

/**
 The artifact's own root, handling `gh run download` both with and without an artifact-name folder.

 @param downloadFolder - folder `gh run download` extracted into

 @returns the folder that holds the repository-relative paths

 @example
 ```ts
 await artifactRootOf({ downloadFolder });
 ```
 */
export async function artifactRootOf({ downloadFolder, }: { readonly downloadFolder: string; },): Promise<string> {
  /**
   Top-level entries of the download folder.
   */
  const entries = await readdir(
    downloadFolder,
    { withFileTypes: true, },
  );
  /**
   The one entry when it is the artifact's own name folder.
   */
  const named = entries.length === 1 ? entries[0] : undefined;
  if (named?.isDirectory() === true && named.name === PLUGIN_BUNDLES_ARTIFACT_NAME) {
    return join(downloadFolder, named.name,);
  }
  return downloadFolder;
}

//endregion Reading the downloaded artifact
