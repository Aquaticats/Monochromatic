/**
 The placing of every file of one crate, read in the order `layout-placement/README.md` gives.

 `the-crate-split-rounds-left-placements.ts` is this module's public surface and re-exports `placementsIn` from here.

 The tree a caller hands is used; a caller that hands none is read against the facts the data itself holds, which
 `placementDataOf` read from the repository's root. Either way a file that is no row's own is placed by
 `placementRowOfOneFile`, the mover's one rule, so the two readings cannot answer a file differently.

 Unapproved and non-final: the owner declares completion.
 */
import {
  join,
  sep,
} from 'node:path';

import {
  type OneFilesPlacement,
  type PlacementRowAnswer,
  indexTargetFoldersOf,
  moduleOfFile,
  placementRowOfOneFile,
  sourceFolderTargetsOf,
  theLastDeclarerOfEachName,
} from './native-source-folder-placement.ts';
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  standingTwiceUnder,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  type PlacementIndex,
  placementIn,
  placementIndexIn,
} from './the-crate-split-rounds-left-placement-rules.ts';
import {
  targetFolderUnderSource,
} from './the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts';
import {
  folderOf,
  isOldIndexFile,
  isPlacedByItsOwnRow,
  isSidecar,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  filesOfEachFolderOf,
} from './the-crate-split-rounds-left-placements-the-trees-facts.ts';
import type {
  PlacementDataWithTheFacts,
  PlacementTree,
} from './the-crate-split-rounds-left-what-a-placing-is-handed.ts';
import type {
  PlacementRule,
  Placements,
} from './the-crate-split-rounds-left-placements.ts';

//region The folders the plan names as targets

/**
 The folders the plan names as target folders, each with the row that spells its path.

 A file standing in one of them is a file the move already wrote there: a half-moved crate holds target folders beside the
 source folders it has not visited yet, and no row places what stands in one at the name it stands at.

 @param data - the plan's data, whose shelf table gives each target folder's path

 @returns each target folder's path under `src`, and the crate and folder a row of the data names it by

 @example
 ```ts
 const folders = targetFoldersOf({ data });
 ```
 */
function targetFoldersOf(data: PlacementDataWithTheFacts,): ReadonlyMap<string, {
  readonly crate: string;
  readonly folder: string
}> {
  /**
   The folders found, by their paths under `src`.
   */
  const found = new Map<string, {
    readonly crate: string;
    readonly folder: string
  }>();
  /**
   Where each target folder of the data stands after the move, and nothing when the file that names each shelf could not be
   read.
   */
  const { stands, } = data;
  if (stands === undefined) return found;
  for (const row of [
    ...data.placements
      .values(),
    ...data.decided
      .values(),
  ]) {
    if (row.folder === '') continue;
    /**
     The folder the row's target stands in, as a path under the crate's `src` folder.
     */
    const { path, } = targetFolderUnderSource({
      row,
      stands,
    },);
    if (path === undefined) continue;
    if (!found.has(path,)) found.set(
      path,
      {
        crate: row.crate,
        folder: row.folder,
      },
    );
  }
  return found;
}

//endregion

//region The path a reading asks about

/**
 The path a reading asks about, written with forward slashes whatever this machine's separator is.

 A reading of the plan's data compares paths it writes itself, and a path a caller hands in may carry this machine's
 separator, so every path is asked in the one spelling the data uses.

 @param pathUnderSource - the file's path under the crate's `src` folder

 @returns the same path, with `/` as its separator

 @example
 ```ts
 const asked = asTheDataWritesIt({ pathUnderSource: 'native/lock/mod.rs' });
 ```
 */
function asTheDataWritesIt({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): string {
  return pathUnderSource.split(sep,)
    .join('/',);
}

//endregion

//region One file's place

/**
 The placing of every file of one crate, read from the plan's data and, when the caller hands it over, from the tree.

 The tree a caller hands is used; a caller that hands none is read against the facts the data itself holds, which
 `placementDataOf` read from the repository's root. Either way a file that is no row's own is placed by
 `placementRowOfOneFile`, the mover's one rule, so the two readings cannot answer a file differently.

 @param data - the plan's placement data, with the facts a placing is handed when its own reader made it

 @param tree - the tree's facts about the crate, and nothing when the caller hands none

 @returns the reading of one file's placement, and every crate the plan names

 @throws Error when one key of the data names two standing files, which the tree alone can show

 @example
 ```ts
 const placements = placementsIn({ data, tree });
 ```
 */
export function placementsIn({
  data,
  tree,
}: {
  readonly data: PlacementDataWithTheFacts;
  readonly tree?: PlacementTree;
},): Placements {
  /**
   The rows of the data, read once for every file.
   */
  const index: PlacementIndex = placementIndexIn(data,);
  /**
   The tree's facts: the caller's own walk where it handed one, and otherwise the walk the data's reader made.
   */
  const facts = tree ?? data.tree;
  /**
   Each source folder's files, built once for this reading: a sidecar's subject is a file of its folder, and no rule can
   name one without them.
   */
  const filesOf = facts === undefined
    ? undefined
    : filesOfEachFolderOf({
      tree: facts,
      testTargets: data.testTargets ?? new Set<string>(),
    },);
  /**
   Each folder's own files, which a sidecar's subject is looked for in.
   */
  const files = filesOf?.own;
  /**
   Each folder's files and every file below it, which is what the move's walk of that folder reads.
   */
  const filesBelow = filesOf?.below;
  /**
   The mover's own reading of the data, which the one rule of a file's placement is asked with, and nothing when the data
   was made by hand and holds none.
   */
  const { mover, } = data;
  /**
   The folders the plan names as target folders, which a half-moved crate's move has already written.
   */
  const targetFolders = targetFoldersOf(data,);
  /**
   Where one file goes, in the order the placement guide gives, a sidecar by its subject's placement.

   @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

   @returns where the plan puts the file and the rule that placed it, and nothing when none of the four sources places it

   @throws Error when the same path stands both under the data's level and one level up, because a key of the data would
   then name two standing files
   */
  function fileIn(pathUnderSource: string,): {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  } {
    if (tree !== undefined) {
      /**
       The level-bearing path of this file, when the tree holds that file as well.
       */
      const { underTheLevel, } = standingTwiceUnder({
        pathUnderSource,
        level: index.level,
        paths: tree.paths,
      },);
      if (underTheLevel !== undefined)
        throw new Error(
          `'${underTheLevel}' and '${pathUnderSource}' both stand under the crate's sources: a row keyed by the first `
            + 'names the second one level up, so the placing cannot say which file that row places',
        );
    }
    /**
     The roots of the crate's test targets, and no root when the data was handed no manifest.
     */
    const theManifestsRoots: ReadonlySet<string> = data.testTargets
      ?? new Set<string>();
    /**
     Whether the crate's manifest names this file as the root of a test target.
     */
    const namedByTheManifest: boolean = theManifestsRoots.has(pathUnderSource,);
    // An old index file the tree does not hold is no file of one folder: a folder's rules would otherwise answer for a
    // path nothing stands at, and the control that holds an emptied outer index to no placement failed on the moved tree
    // until this line stood.
    if ((tree !== undefined) && isOldIndexFile({ pathUnderSource, },)
      && (!tree.paths
        .has(pathUnderSource)))
      return {};
    /**
     Whether a row of the file's own plans it: every file does but an old index file and a sidecar, and a test target's
     root is no sidecar even though its name ends in `_tests.rs`, so the crate's manifest makes it a file its own row
     plans (`layout-placement/README.md`, the sidecar paragraph).
     */
    const placedByItsOwnRow: boolean = isPlacedByItsOwnRow({ pathUnderSource, },)
      || namedByTheManifest;
    if (!placedByItsOwnRow) {
      /**
       The folder the file stands in, which is the folder a `mod.rs` stands in and the one a sidecar's subject is looked
       for in.
       */
      const folder = folderOf({ pathUnderSource, },);
      /**
       The mover's own answer for a file that is no row's own: an old index file's one target folder, the files it is
       split into, a sidecar's subject's row, the sentence that refuses it, or nothing when the rules of its own module
       decide.
       */
      const answer: OneFilesPlacement = (facts === undefined) || (mover === undefined)
        || (files === undefined)
        ? { byItsOwnRules: true, }
        : placementRowOfOneFile({
          data: mover.data,
          decided: mover.decided,
          folder,
          files: files.get(folder,)
            ?? [],
          declarations: theLastDeclarerOfEachName({ declarers: facts.declarers, },),
          file: {
            path: pathUnderSource,
            module: moduleOfFile({ file: pathUnderSource, },),
            text: facts.sources
              .texts
              .get(join(
                facts.sourceRoot,
                pathUnderSource,
              ),)
              ?? '',
            sidecar: isSidecar({ pathUnderSource, },),
            testTarget: namedByTheManifest,
            declaredBy: facts.declarers
              .get(`${moduleOfFile({ file: pathUnderSource, },)}.rs`,)
              ?? [],
          },
          ...(mover.group === undefined ? {} : { group: mover.group, }),
          programCrate: mover.programCrate,
          sourceFolder: mover.sourceFolder,
          /**
           The command's own order for a sidecar's subject: a file that already stands where a row sends it stands there,
           which is a fact the move never asks about and this reading does.
           */
          placeTheSubject: function placeTheSubject(subject): { readonly row?: PlacementRowAnswer; } {
            /**
             The modules standing in the subject's folder, which the rule of that subject's own module joins through, and
             nothing when the reading is told no tree.
             */
            const standing = facts?.standing
              .get(folderOf({ pathUnderSource: subject.path, },),);
            /**
             The subject's placement, by the rules of its own module.
             */
            const { row, } = placementIn({
              data,
              index,
              pathUnderSource: subject.path,
              ...(standing === undefined ? {} : { standing, }),
            },);
            return row === undefined ? {} : {
              row: {
                row,
                rule: 'the rules of its own module',
              },
            };
          },
        },);
      /**
       A file the mover places nowhere is one the move replaces with several indexes, or refuses by name: no reading of
       one file's place can name it a file of one folder, and the reading says so rather than guessing.
       */
      if ((answer !== undefined) && (('refusal' in answer) || ('splitsInto' in answer))) {
        if ((answer !== undefined) && ('refusal' in answer)
          && targetFolders.has(folder,)) {
          /**
           The row of the target folder the file stands in, when the plan names one there.
           */
          const here = targetFolders.get(folder,);
          if (here !== undefined) {
            return {
              row: {
                crate: here.crate,
                folder: here.folder,
                file: moduleOfFile({ file: pathUnderSource, },),
              },
              rule: 'the folder the move already wrote, where the file stands',
            };
          }
        }
        return wholeFolderOf(pathUnderSource,);
      }
      if ((answer !== undefined) && ('row' in answer)) {
        if (isSplitIntoOtherFolders({ pathUnderSource, },)) return {};
        return {
          row: answer.row,
          rule: isOldIndexFile({ pathUnderSource, },)
            ? 'the one target of its source folder'
            : 'the sidecar rule, following its subject',
        };
      }
      /**
       A sidecar no subject places is placed by the row its own path names, which is the order the rules of its own
       module give.
       */
    }
    /**
     The modules standing in the file's folder, which the split rule joins its sibling through.
     */
    const standing = facts?.standing
      .get(folderOf({ pathUnderSource, },),);
    return placementIn({
      data,
      index,
      pathUnderSource,
      ...(standing === undefined ? {} : { standing, }),
    },);
  }
  /**
   Whether one old index file's own files land in more than the one folder its folder's entry names, which is the move
   splitting the index into several: the command's reader then names no folder for it, as the move writes no one file of
   one folder for it.

   The rule is the move's own (`indexTargetFoldersOf` in `bin/native-source-folder-placement.ts`), asked with the files the
   move's walk of the folder reads: the folder's own files and every file below it. An index's `mod` lines may declare a
   folder below it, and only a file below it says where that index's declarations land.

   @param pathUnderSource - the file's path under the crate's `src` folder

   @returns whether the index is split across several target folders, and so is no file of one folder

   @example
   ```ts
   const split = isSplitIntoOtherFolders({ pathUnderSource: 'safe_file_saving/mod.rs' });
   ```
   */
  function isSplitIntoOtherFolders({ pathUnderSource, }: {
    readonly pathUnderSource: string;
  },): boolean {
    if (!isOldIndexFile({ pathUnderSource, },)) return false;
    if (mover === undefined) return false;
    if (facts === undefined) return false;
    if (filesBelow === undefined) return false;
    /**
     The folder the index stands in.
     */
    const folder = folderOf({ pathUnderSource, },);
    /**
     The index's path on disk, which its text is read from.
     */
    const pathOnDisk: string = join(
      facts.sourceRoot,
      pathUnderSource,
    );
    /**
     Each source's own text, keyed by its path on disk.
     */
    const { texts, } = facts.sources;
    /**
     The index's whole text, which its `mod` lines are read from.
     */
    const text: string = texts.get(pathOnDisk,)
      ?? '';
    /**
     Every target folder the index's own files land in, as the move's own rule answers it.
     */
    const folders: readonly string[] = indexTargetFoldersOf({
      data: mover.data,
      decided: mover.decided,
      files: filesBelow.get(folder,)
        ?? [],
      folder,
      text,
      folderTargets: sourceFolderTargetsOf({
        data: mover.data,
        folder,
      },),
    },);
    return folders.length !== 1;
  }

  /**
   The row of a source folder the data places whole, when one file's folder is the folder that row's one target names:
   a file of a folder the move already wrote stands where its source folder's one target sent it.

   @param pathUnderSource - the file's path under the crate's `src` folder

   @returns the row and its rule, and nothing when no source folder the data places whole names this file's folder
   */
  function wholeFolderOf(pathUnderSource: string,): {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  } {
    /**
     The whole folder this file stands in, and nothing when the data places no whole source folder into it.
     */
    const whole = index.wholeFolderAt
      .get(folderOf({ pathUnderSource, },),);
    if (whole === undefined) return {};
    return {
      row: {
        crate: whole.crate,
        folder: whole.folder,
        file: moduleOfFile({ file: pathUnderSource, },),
      },
      rule: 'the one target of the folder the move already wrote, where the file stands',
    };
  }
  return {
    rowOf: function rowOf(pathUnderSource): {
      readonly row?: PlacementRow;
      readonly rule?: PlacementRule
    } {
      return fileIn(asTheDataWritesIt({ pathUnderSource, },),);
    },
    rowOfTheFileStandingHere: function rowOfTheFileStandingHere(pathUnderSource): {
      readonly row?: PlacementRow;
      readonly rule?: PlacementRule
    } {
      /**
       The path the data spells this file with.
       */
      const asked = asTheDataWritesIt({ pathUnderSource, },);
      /**
       The modules standing in the file's folder: a folder the tree holds and whose files no row places by one of their
       own answers with no module at all, never with every module the plan knows, which is what a reading told no tree
       reads (`the split rule, joining <a module of another folder>` claims a sidecar of a folder that holds only
       sidecars otherwise).
       */
      const standing = tree === undefined
        ? undefined
        : (tree.standing
          .get(folderOf({ pathUnderSource: asked, },),)
          ?? []);
      return placementIn({
        data,
        index,
        pathUnderSource: asked,
        ...(standing === undefined ? {} : { standing, }),
      },);
    },
    ...(data.stands === undefined ? {} : { stands: data.stands, }),
  };
}

//endregion
