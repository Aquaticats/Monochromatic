/**
 Plans and writes the installed copies of this package's units and watcher config.

 @module
 */

import {
  copyFile,
  mkdir,
  readdir,
  rename,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';

/**
 Folder in the package that holds the unit sources.
 */
const UNIT_SOURCE_FOLDER = 'systemd';

/**
 Folder in the user's config that holds the installed units.
 */
export const UNIT_TARGET_FOLDER: string = join(
  '.config',
  'systemd',
  'user',
);

/**
 Watcher config source, relative to the package folder.
 */
const WATCHER_CONFIG_SOURCE = join(
  'config',
  'garage-plain.yml',
);

/**
 Watcher config target, relative to the user's home.
 */
const WATCHER_CONFIG_TARGET = join(
  '.config',
  'directory-watcher',
  'garage-plain.yml',
);

/**
 One file to install: where it comes from and where it goes.

 Both paths are absolute.
 */
export type PlannedCopy = {
  readonly source: string;
  readonly target: string;
};

/**
 One installed file that is not a copy of its source.
 */
export type InstalledProblem = {
  readonly target: string;
  readonly problem: string;
};

/**
 Lists the files under a folder, one level of subfolders deep.

 The units sit in the folder itself and in its `<unit>.d/` drop-in folders, and nothing
 deeper, so two levels are enough and a stray deep folder is not silently installed.

 @param folder - absolute folder to list

 @returns absolute paths of the files found, in directory order

 @example
 ```ts
 await listFiles({ folder: '/repo/package/garage-file-sync/linux-client/systemd', },);
 ```
 */
export async function listFiles({ folder, }: Readonly<{ folder: string; }>,): Promise<readonly string[]> {
  /**
   Entries of the top folder.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   Files that sit in the folder itself.
   */
  const ownFiles = entries
    .filter(function isFile(entry,) {
      return entry.isFile();
    },)
    .map(function ownPath(entry,) {
      return join(
        folder,
        entry.name,
      );
    },);
  /**
   Files of each drop-in folder, read in parallel.
   */
  const dropInFiles = await Promise.all(entries
    .filter(function isFolder(entry,) {
      return entry.isDirectory();
    },)
    .map(async function dropInPaths(entry,): Promise<readonly string[]> {
      /**
       Entries of this drop-in folder.
       */
      const nestedEntries = await readdir(
        join(
          folder,
          entry.name,
        ),
        { withFileTypes: true, },
      );
      return nestedEntries
        .filter(function isNestedFile(nested,) {
          return nested.isFile();
        },)
        .map(function nestedPath(nested,) {
          return join(
            folder,
            entry.name,
            nested.name,
          );
        },);
    },));
  return [
    ...ownFiles,
    ...dropInFiles.flat(),
  ];
}

/**
 Plans every copy the install makes.

 @param sourceRoot - the package folder that holds `systemd/` and `config/`

 @param home - home folder to install into

 @returns one source and target per installed file

 @example
 ```ts
 const copies = await planCopies({ sourceRoot: packageRoot, home: '/home/example', },);
 copies[0]; // { source: '.../systemd/rclone-bisync-garage.service', target: '.../.config/systemd/user/...' }
 ```
 */
export async function planCopies({
  sourceRoot,
  home,
}: Readonly<{
  sourceRoot: string;
  home: string;
}>): Promise<readonly PlannedCopy[]> {
  /**
   Absolute folder that holds the unit sources.
   */
  const unitSourceFolder = join(
    sourceRoot,
    UNIT_SOURCE_FOLDER,
  );
  /**
   Unit sources, drop-ins included.
   */
  const unitSources = await listFiles({ folder: unitSourceFolder, },);
  return [
    ...unitSources.map(function planUnit(source,) {
      return {
        source,
        target: join(
          home,
          UNIT_TARGET_FOLDER,
          relative(
            unitSourceFolder,
            source,
          ),
        ),
      };
    },),
    {
      source: join(
        sourceRoot,
        WATCHER_CONFIG_SOURCE,
      ),
      target: join(
        home,
        WATCHER_CONFIG_TARGET,
      ),
    },
  ];
}

/**
 Copies every planned file into place.

 Each file is written beside its target and renamed over it, so a copy is either the
 old file or the new one and never half of either. A rename replaces a link with a
 regular file instead of writing through it.

 @param sourceRoot - the package folder that holds `systemd/` and `config/`

 @param home - home folder to install into

 @returns the targets written, in plan order

 @example
 ```ts
 await installFiles({ sourceRoot: packageRoot, home: '/home/example', },);
 ```
 */
export async function installFiles({
  sourceRoot,
  home,
}: Readonly<{
  sourceRoot: string;
  home: string;
}>): Promise<readonly string[]> {
  /**
   The copies this install makes.
   */
  const copies = await planCopies({
    sourceRoot,
    home,
  },);
  return await Promise.all(copies.map(async function installCopy(copy,) {
    await mkdir(
      dirname(copy.target,),
      { recursive: true, },
    );
    /**
     Temporary copy beside the target, renamed over it once complete.
     */
    const staged = `${copy.target}.new`;
    await copyFile(
      copy.source,
      staged,
    );
    await rename(
      staged,
      copy.target,
    );
    return copy.target;
  },),);
}
