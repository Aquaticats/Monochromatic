/**
 The `uses/` links a move renames, writes beside the ones a standing folder keeps, and removes, for a whole folder and for the
 files that leave it.
 */

import {
  readlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  underSourceRoot,
} from './source-root-paths.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import { isThere, } from './native-source-folder-move-applying-a-move-the-folders-a-write-needs.ts';
import {
  foldersUnder,
  entryNamesOf,
  foldersUsed,
  usesFolder,
} from './native-source-folder-move-the-links-of-a-move.ts';
import {
  withoutLevel,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  MovedPath,
  MadeLink,
} from './native-source-folder-move-types.ts';

/**
 The `uses/` links the move renames: the links from the moved folder, and the links other folders hold to it.

 A link's own target is a folder. A folder the move splits into several target folders leaves one link per target whose
 files use that folder, and a folder that uses the moved folder gets one link per target whose files it uses.

 @param crateRoot - the crate's root

 @param sourceFolder - the source folder's path under `src/`

 @param oldFolder - the old folder's own name

 @param placements - every placed file, with the rule that placed it

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param sourceRoot - the crate's source root under `src/`

 @param folderPaths - the path each target folder has after the move

 @param modulePaths - the segments each target folder is named by after the move

 @param levelTake - whether this move also takes the source root's own level

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @returns each link's old path and new path

 @example
 ```ts
 const links = await linkMoves({ crateRoot, sourceFolder, oldFolder, answer, newSourceText });
 ```
 */
export async function linkMoves({
  crateRoot,
  sourceFolder,
  oldFolder,
  placements,
  newSourceText,
  sourceRoot,
  folderPaths,
  modulePaths,
  levelTake,
  leaving,
}: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly leaving?: TheFilesLeaving;
},): Promise<{
  readonly links: readonly MovedPath[];
  readonly made: readonly MadeLink[];
  readonly removed: readonly string[];
}> {
  if ((leaving !== undefined) && (!leaving.theFolderGoes)) return linksOfTheFilesLeaving({
    crateRoot,
    sourceFolder,
    oldFolder,
    placements,
    newSourceText,
    sourceRoot,
    folderPaths,
    leaving,
  },);
  /**
   The target folders the move writes, each once.
   */
  const targets: readonly string[] = [...new Set(placements.map(function targetOf(placement): string {
    return placement.targetFolder;
  },),),];
  /**
   The folders each target folder's moved files use.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements,
    newSourceText,
    oldFolder,
  },);
  /**
   Every link the move renames.
   */
  const links: MovedPath[] = [];
  /**
   The moved folder's own links, each of which belongs to every target folder whose files use its target.
   */
  const oldUsesFolder: string = join(
    crateRoot,
    'src',
    sourceFolder,
    'uses',
  );
  if (await isThere({ path: oldUsesFolder, },)) {
    for (const entry of await entryNamesOf({ folder: oldUsesFolder, },)) {
      /**
       An entry named for one of this move's own target folders is the folder's link to the folder it becomes: an earlier
       move wrote it into this folder's `uses/`, and copying it into that target folder would make the folder use itself.
       */
      if (targets.includes(entry,)) continue;
      for (const target of targets) {
        if (usedByTarget.get(target,)
          ?.has(entry,)
          !== true) continue;
        links.push({
          from: `src/${sourceFolder}/uses/${entry}`,
          to: `src/${folderPaths.get(target,) ?? target}/uses/${entry}`,
        },);
      }
    }
  }
  /**
   Every other folder's link to the moved folder, renamed to each target that folder's files use.
   */
  for (const folder of await foldersUnder({
    crateRoot,
    sourceRoot,
  },)) {
    if (folder === sourceFolder) continue;
    /**
     The link's own path under the crate's root before the move.
     */
    const oldLink: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
      oldFolder,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each link is looked at before the next is made
    if (!await isThere({ path: oldLink, },)) continue;
    /**
     The target folders whose files use the folder the link points at.
     */
    const used: readonly string[] = targets.filter(function usedHere(target): boolean {
      return usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths,
      },);
    },);
    /**
     The target folders the link is made for: the ones that use the folder, and otherwise the first of them.
     */
    const each: readonly string[] = used.length > 0 ? used : targets.slice(
      0,
      1,
    );
    /**
     The link's own path after the level take, when this move takes the level.
     */
    const linkFolder: string = levelTake ? withoutLevel({
      path: folder,
      sourceRoot,
    },) : folder;
    for (const target of each) {
      links.push({
        from: `src/${folder}/uses/${oldFolder}`,
        to: `src/${linkFolder}/uses/${target}`,
      },);
    }
  }
  return {
    links,
    made: [],
    removed: [],
  };
}

/**
 The `uses/` links of a folder that keeps standing, and of the folders the files it loses land in.

 A folder that loses some of its files keeps every link one of the files it keeps uses, gains no link for a folder only a
 file that left used, and loses the link of a folder no file of it uses any more. Each target folder gains a link for
 every folder a file that landed in it uses, beside the links it already holds.

 @param crateRoot - the crate's root

 @param sourceFolder - the source folder's path under `src/`

 @param oldFolder - the old folder's own name

 @param placements - every placed file, with the rule that placed it

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param sourceRoot - the crate's source root under `src/`

 @param folderPaths - the path each target folder has after the move

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @returns the links the move removes, the links it writes at a path no link stood at, and no link it renames

 @example
 ```ts
 await linksOfTheFilesLeaving({ crateRoot, sourceFolder, oldFolder, placements, newSourceText, folderPaths, leaving });
 ```
 */
async function linksOfTheFilesLeaving({
  crateRoot,
  sourceFolder,
  oldFolder,
  placements,
  newSourceText,
  sourceRoot,
  folderPaths,
  leaving,
}: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly leaving: TheFilesLeaving;
},): Promise<{
  readonly links: readonly MovedPath[];
  readonly made: readonly MadeLink[];
  readonly removed: readonly string[];
}> {
  /**
   The target folders the files that leave land in, each once.
   */
  const targets: readonly string[] = [...new Set(placements.filter(function leaves(placement): boolean {
    return leaving.sources
      .includes(placement.source,);
  },)
    .map(function targetOf(placement): string {
      return placement.targetFolder;
    },),),];
  /**
   The folder the files stayed in, and the folders their new text names.
   */
  const usedByTheFolder: ReadonlySet<string> = new Set([...foldersUsed({
    placements: placements.filter(function stays(placement): boolean {
      return !leaving.sources
        .includes(placement.source,);
    },),
    newSourceText,
    oldFolder,
  },)
    .values(),].flatMap(function names(folders): readonly string[] {
      return [...folders,];
    },),);
  /**
   Each target folder's own path under `src/`, and the segments a `crate::` path names it by, read from the placements
   that land in it: a folder the tree did not hold has no entry of the crate's own to read either from.
   */
  const targetPaths: ReadonlyMap<string, string> = new Map(placements
    .filter(function leaves(placement): boolean {
      return leaving.sources
        .includes(placement.source,);
    },)
    .map(function pair(placement): [
      string,
      string
    ] {
      return [
        placement.targetFolder,
        underSourceRoot({
          sourceFolder: sourceRoot,
          path: placement.modulePath
            .split('::',)
            .join('/',),
        }),
      ];
    },),);
  /**
   The module each target folder is named by, keyed by the folder's path under `src/`.
   */
  const targetModules: ReadonlyMap<string, string> = new Map(placements
    .filter(function leaves(placement): boolean {
      return leaving.sources
        .includes(placement.source,);
    },)
    .map(function pair(placement): [
      string,
      string
    ] {
      return [
        placement.targetFolder,
        placement.modulePath,
      ];
    },),);
  /**
   The folders each target folder's files use, keyed by the target folder's name.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements: placements.filter(function leaves(placement): boolean {
      return leaving.sources
        .includes(placement.source,);
    },),
    newSourceText,
    oldFolder,
  },);
  /**
   Every link this move writes where no link stood.
   */
  const made: MadeLink[] = [];
  /**
   Every link this move removes, because no file of the folder that keeps standing uses it.
   */
  const removed: string[] = [];
  /**
   Each friend folder the folder's own links name: a link a file of the folder still uses stays where it stands, and a
   target folder whose files use the friend folder gains a link of its own. A link no file of the folder uses any more,
   and that no target folder's files use either, is removed.
   */
  /**
   The folder's own `uses/` folder, and no entry when it holds none: a folder of files that use nothing has no links.
   */
  const usesFolderPath: string = join(
    crateRoot,
    'src',
    sourceFolder,
    'uses',
  );
  for (const entry of await isThere({ path: usesFolderPath, },) ? await entryNamesOf({ folder: usesFolderPath, },) : []) {
    /**
     The link the folder holds, and the folder it points at, read from its own text: a link a move carries is written
     with the path the standing link already spells.
     */
    const at: string = join(
      crateRoot,
      'src',
      sourceFolder,
      'uses',
      entry,
    );
    /**
     The folder the link points at, as the link itself spells it.
     */
    const pointedAt: string = relative(
      join(
        crateRoot,
        'src',
      ),
      resolve(
        dirname(at,),
        // oxlint-disable-next-line eslint/no-await-in-loop -- each link's target is read before the next link
        await readlink(at,),
      ),
    );
    /**
     The target folders whose files use the folder the link points at.
     */
    const each: readonly string[] = targets.filter(function usesIt(target): boolean {
      return usedByTarget.get(target,)
        ?.has(entry,)
        === true;
    },);
    if ((!usedByTheFolder.has(entry,)) && (each.length === 0)) {
      removed.push(`src/${sourceFolder}/uses/${entry}`,);
    }
    for (const target of each) {
      made.push({
        path: `src/${targetPaths.get(target,) ?? (folderPaths.get(target,) ?? target)}/uses/${entry}`,
        to: pointedAt,
      },);
    }
  }
  /**
   Each other folder's link to the folder that keeps standing, which only gains the target folders the folder's files use.
   */
  for (const folder of await foldersUnder({
    crateRoot,
    sourceRoot,
  },)) {
    if (folder === sourceFolder) continue;
    /**
     The link's own path under the crate's root before the move.
     */
    const oldLink: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
      oldFolder,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each link is looked at before the next is made
    if (!await isThere({ path: oldLink, },)) continue;
    for (const target of targets) {
      if (!usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths: targetModules,
      },)) continue;
      made.push({
        path: `src/${folder}/uses/${target}`,
        to: targetPaths.get(target,) ?? target,
      },);
    }
  }
  return {
    links: [],
    made,
    removed,
  };
}
