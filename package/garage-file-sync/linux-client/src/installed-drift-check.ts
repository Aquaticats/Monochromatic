/**
 Reports installed copies that drifted and files the user manager loads though this package does not ship them.

 @module
 */

import type {
  Dirent,
  Stats,
} from 'node:fs';
import {
  lstat,
  readdir,
  readFile,
  readlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  planCopies,
  type InstalledProblem,
  type PlannedCopy,
  UNIT_TARGET_FOLDER,
} from './install-plan.ts';
import { UNIT_NAME_PREFIX, } from './units.ts';

/**
 Metadata of one installed file, or the reason it has none.

 @param target - absolute path of the installed file

 @returns the file's own metadata, or `missing` when nothing is there
 */
async function readInstalledMetadata(target: string,): Promise<{
  readonly entry?: Stats;
  readonly problem?: string;
}> {
  try {
    return { entry: await lstat(target,), };
  } catch (error) {
    return { problem: String(error,), };
  }
}

/**
 Reads one installed file's text.

 @param target - absolute path of the installed file

 @returns the text, or the reason it could not be read
 */
async function readInstalledText(target: string,): Promise<{
  readonly text?: string;
  readonly problem?: string;
}> {
  try {
    return {
      text: await readFile(
        target,
        'utf8',
      ),
    };
  } catch (error) {
    return { problem: String(error,), };
  }
}

/**
 Entries of one folder.

 @param folder - absolute folder to list

 @returns the entries, or none when the folder is absent

 @example
 ```ts
 await entriesIn('/home/example/.config/systemd/user',);
 ```
 */
async function entriesIn(folder: string,): Promise<readonly Dirent[]> {
  /**
   Folder's own metadata, absent when nothing is there at all.
   */
  const {entry} = await readInstalledMetadata(folder,);
  if (entry === undefined) return [];
  if (!entry.isDirectory()) return [];
  return await readdir(
    folder,
    { withFileTypes: true, },
  );
}

/**
 Reports the files the user manager loads although this package does not ship them.

 The user manager loads every unit file whose name matches this package's prefix, and
 every file in a drop-in folder of a unit it ships, whatever the install wrote; a unit
 file the package stopped shipping, or a drop-in somebody added, keeps acting beside the
 current ones. Only the unit folder is searched: the watcher config is never loaded by
 name, and a drop-in folder of a unit the package does not ship has no unit to act on.

 @param copies - the copies this package would make

 @param home - home folder the installed files belong to

 @returns one problem per file this package does not ship, empty when it ships none
 */
async function unshippedProblems({
  copies,
  home,
}: Readonly<{
  copies: readonly PlannedCopy[];
  home: string;
}>): Promise<readonly InstalledProblem[]> {
  /**
   Folder that holds the installed units and their drop-in folders.
   */
  const unitFolder = join(
    home,
    UNIT_TARGET_FOLDER,
  );
  /**
   Targets this package installs, so any other file of the folder is not one of them.
   */
  const planned = new Set(copies.map(function targetPath(copy,) {
    return copy.target;
  },),);
  /**
   Entries of the unit folder itself.
   */
  const entries = await entriesIn(unitFolder,);
  /**
   Unit files in the folder itself, whose name this package owns.
   */
  const staleUnits = entries
    .filter(function isPackageUnitFile(entry,) {
      /**
       Name of this entry inside the unit folder.
       */
      const {name} = entry;
      return (!entry.isDirectory()) && name.startsWith(UNIT_NAME_PREFIX,);
    },)
    .map(function unitPath(entry,) {
      return join(
        unitFolder,
        entry.name,
      );
    },)
    .filter(function unplanned(path,) {
      return !planned.has(path,);
    },)
    .map(function staleUnitProblem(path,) {
      return {
        target: path,
        problem: `not shipped: ${path} is a unit file this package does not ship;`
          + ' the user manager still loads it, so remove it or ship it',
      };
    },);
  /**
   Drop-in folders of the units this package ships, which the user manager reads.
   */
  const dropInFolders = copies
    .map(function targetPath(copy,) {
      return copy.target;
    },)
    .filter(function isUnitFile(path,) {
      return dirname(path,) === unitFolder;
    },)
    .map(function dropInPath(path,) {
      return `${path}.d`;
    },);
  /**
   Extra files of every drop-in folder, read in parallel.
   */
  const extraDropIns = await Promise.all(dropInFolders.map(async function extraInFolder(folder,): Promise<readonly InstalledProblem[]> {
    return (await entriesIn(folder,))
      .filter(function isDropInFile(entry,) {
        return !entry.isDirectory();
      },)
      .map(function dropInPath(entry,) {
        return join(
          folder,
          entry.name,
        );
      },)
      .filter(function unplanned(path,) {
        return !planned.has(path,);
      },)
      .map(function extraDropInProblem(path,) {
        return {
          target: path,
          problem: `extra drop-in: ${path} sits in ${folder}, a drop-in folder of a unit this package ships,`
            + ' but this package does not ship it; the user manager still loads it, so remove it',
        };
      },);
  },),);
  return [
    ...staleUnits,
    ...extraDropIns.flat(),
  ];
}

/**
 Checks every planned file against the installed copy.

 @param sourceRoot - the package folder that holds `systemd/` and `config/`

 @param home - home folder the installed copies belong to

 @returns one problem per installed file that is missing, is a link, cannot be read or
   differs, and one per unit file or drop-in this package does not ship; empty when
   every copy matches and the user manager loads nothing else

 @example
 ```ts
 const problems = await checkInstalled({ sourceRoot: packageRoot, home, },);
 problems.length; // 0 when the install is current
 ```
 */
export async function checkInstalled({
  sourceRoot,
  home,
}: Readonly<{
  sourceRoot: string;
  home: string;
}>): Promise<readonly InstalledProblem[]> {
  /**
   The copies the install would make.
   */
  const copies = await planCopies({
    sourceRoot,
    home,
  },);
  /**
   One entry per copy: the problem it reported, or nothing when it matches.
   */
  const reported = await Promise.all(copies.map(async function inspectCopy(copy,): Promise<readonly InstalledProblem[]> {
    /**
     Installed file's own metadata, or the reason it could not be read.
     */
    const metadata = await readInstalledMetadata(copy.target,);
    /**
     Installed file's own metadata, absent when nothing is there.
     */
    const stats = metadata.entry;
    if (stats === undefined) {
      return [{
        target: copy.target,
        problem: `missing: ${copy.target} was never installed; run pants --no-pantsd export-codegen //package/garage-file-sync/linux-client:install`,
      },];
    }
    if (stats.isSymbolicLink()) {
      return [{
        target: copy.target,
        problem: `is a link: ${copy.target} -> ${await readlink(copy.target,)};`
          + ' the user manager would load nothing once the checkout is away, so install a copy',
      },];
    }
    if (!stats.isFile()) {
      return [{
        target: copy.target,
        problem: `is not a regular file: ${copy.target}; install a copy of ${copy.source}`,
      },];
    }
    /**
     Source file's own metadata, which a hard link into the checkout shares.
     */
    const sourceStats = await lstat(copy.source,);
    if ((stats.dev === sourceStats.dev) && (stats.ino === sourceStats.ino)) {
      return [{
        target: copy.target,
        problem: `is a link: ${copy.target} and ${copy.source} are one file, a hard link;`
          + ' the user manager would load nothing once the checkout is away, so install a copy',
      },];
    }
    /**
     Installed text, or the reason it could not be read.
     */
    const installed = await readInstalledText(copy.target,);
    if (installed.problem !== undefined) {
      return [{
        target: copy.target,
        problem: `unreadable: ${copy.target} could not be read, so its text cannot be compared with ${copy.source}: ${installed.problem};`
          + ' install a copy of it again',
      },];
    }
    /**
     Source's current text.
     */
    const sourceText = await readFile(
      copy.source,
      'utf8',
    );
    if (installed.text !== sourceText) {
      return [{
        target: copy.target,
        problem: `differs: ${copy.target} is not the current text of ${copy.source}; install it again`,
      },];
    }
    return [];
  },),);
  return [
    ...reported.flat(),
    ...await unshippedProblems({
      copies,
      home,
    },),
  ];
}
