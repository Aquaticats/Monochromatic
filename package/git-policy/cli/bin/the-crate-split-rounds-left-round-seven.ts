/**
 Round 7 of the crate split, read out of where each target folder stands and out of where each file stands.

 Step 7 moves every release file of the crate into the folder its placement names, and the plan's own rule is that no
 file is left standing where it was. So the reading takes every release file of the crate, resolves its placement in the
 order `layout-placement/README.md` gives (through `the-crate-split-rounds-left-placements.ts`, the one place rounds 5 and
 7 both read), and asks whether it stands at the whole path its placement names: the crate, the group above its folder,
 the folder, and the file name the move gives it.

 The whole path is read from the project's own file, `layout-placement/the-group-of-each-target-folder.json`, through
 `the-crate-split-rounds-left-where-each-target-folder-stands.ts`, and from nothing else. That file names the shelf of
 every target folder the four row sources name, spells each library's folder as a module name, and gives a folder of a
 folded library no interim place, so the tree the tool that moves folders writes is the tree this line reads. A target
 folder a row names that the file holds no row for has no place to compare, and the line names it rather than inventing
 one. A file that cannot be read, is not valid JSON, or lacks a key this reading needs makes the line read not done with
 that reason, and the command still prints all thirteen lines and exits nonzero.

 The plan's own step 7 writes that path in one sentence
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order"): "`src/<folder>/<file>.rs` for the program, or
 `src/<group>/<folder>/<file>.rs` under the owner's one level of groups (a one-folder entry keeps
 `src/<folder>/<file>.rs`), and `src/<crate>/<folder>/<file>.rs` for the eight libraries while they still live inside
 it."

 The plan's data spells a file's path with the level the crate's sources stood under when the row was written, and that
 level leaves the crate later (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). A file that stands under that
 level is compared with the path one level up, so the line says how many such files it read; a file that stands both
 under that level and one level up is read by no row at all, because one key of the data would then name two files, so
 the line names those paths and reads not done.

 Two kinds of file are read apart from the release files, and the plan decides both:
 `the-crate-split-rounds-left-sidecars-and-old-index-files.ts` reads them, and its doc quotes the sentences that decide
 what a sidecar follows and what an old index file left behind is; the subject a sidecar follows is read in
 `the-crate-split-rounds-left-subjects-of-sidecars.ts`. A file none of the four sources places cannot be
 shown to stand at its placement, so it stands elsewhere for this reading: the line names those separately from the files
 whose placement it read and which are somewhere else.
 */
import { join, } from 'node:path';

import {
  levelOfDataPaths,
  standingTwiceUnder,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type Placements,
  crateOfRow,
  placementTreeOf,
  placementsIn,
  targetPathOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  PACKAGE_FOLDER,
  type CrateSources,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { leftoversRead, } from './the-crate-split-rounds-left-sidecars-and-old-index-files.ts';
import {
  crateAndPathOf,
  folderOf,
  isOldIndexFile,
  isSidecar,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  SOURCE_FOLDER,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import { THE_GROUP_OF_EACH_TARGET_FOLDER, } from './the-crate-split-rounds-left-where-each-target-folder-stands.ts';

/**
 Whether a file is one the move places by a row of its own: not an old index file and not a sidecar.

 @param pathUnderSource - the file's path under the crate's `src` folder

 @returns true when the file is compared with the whole path its placement names

 @example
 ```ts
 const release = isReleaseFile({ pathUnderSource: 'native/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs' });
 ```
 */
function isReleaseFile({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): boolean {
  return (!isOldIndexFile({ pathUnderSource, },)) && (!isSidecar({ pathUnderSource, },));
}

/**
 Round 7, `refactor/git-policy-cli-split-group-into-folders`: step 7's move into the target folders.

 @param root - repository root the data and the sources are read from

 @param sources - every file of the crate's sources, read once for every predicate

 @returns the reading, done when every release file stands at the whole path its placement names, every target folder a
 row names has its shelf in the project's own file, every sidecar follows a subject that places it, and no old index file
 stands in a folder the move emptied

 @example
 ```ts
 const reading = await roundSeven({ root: '/repo', sources });
 ```
 */
export async function roundSeven({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's placement data, and the shelves the project's own file names for its target folders.
   */
  const data = await placementDataOf({ root, },);
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   Each source's path under the crate's `src` folder, which every path this round prints and compares is, read before the
   walk so the walk can ask whether the tree holds the path a key of the data spells as well as the one it reads.
   */
  const underOf = new Map<string, string>();
  for (const file of sources.sources) {
    underOf.set(
      file,
      nameInTree({
        root: sourceRoot,
        path: file,
      },),
    );
  }
  /**
   Every source's path under the crate's `src` folder.
   */
  const underSource = new Set(underOf
    .values(),);
  /**
   The level every path key of the plan's data carries above a file's own folder, which is what a key spells a file one
   level up with.
   */
  const level = levelOfDataPaths({ data, },);
  /**
   The paths that stand both under that level and one level up, which a row keyed by one of them would name twice.
   */
  const standingTwice: string[] = [];
  for (const under of underSource) {
    /**
     The level-bearing path of the same file, when the tree holds it too.
     */
    const { underTheLevel, } = standingTwiceUnder({
      pathUnderSource: under,
      level,
      paths: underSource,
    },);
    if (underTheLevel !== undefined)
      standingTwice.push(under,);
  }
  /**
   The placing of one file, in the order the placement README gives.

   The tree is handed over so a file the move already renamed is placed by the row that sent it there, a sidecar by its
   subject, and a file split from a module by a module of its own source folder. A tree where one path stands both under
   the data's level and one level up is read without it, because the placing refuses that tree by name and this line says
   it in a sentence of its own.
   */
  const placements: Placements = placementsIn({
    data,
    ...(standingTwice.length === 0
      ? { tree: placementTreeOf({
        sources,
        sourceRoot,
      },), }
      : {}),
  },);
  /**
   Where each target folder of the plan's data stands after the move, and nothing when the file that names them could not
   be read.
   */
  const { stands, } = placements;
  /**
   The crate names the plan folds into the program, whose files stand in the program crate after the move.
   */
  const folded = new Set(data.folded,);
  /**
   Every release file's path under the crate's `src` folder: the files the move places by a row of their own.
   */
  const releaseUnder = [...underSource,].filter(function isRelease(under) {
    return isReleaseFile({ pathUnderSource: under, },);
  },);
  /**
   The release files that stand under the level the plan's data spells its paths with, which are compared with the path
   one level up.
   */
  const underTheLevel = level === ''
    ? []
    : releaseUnder.filter(function isUnderTheLevel(under) {
      return under.startsWith(`${level}/`,);
    },);
  /**
   What the reading found: the files it placed, those standing elsewhere, those it could not place, and the target
   folders of the program the project's own file holds no row for.
   */
  const found = {
    read: releaseUnder.length,
    everywhere: [] as string[],
    unplaced: [] as string[],
    missingTargetFolders: new Set<string>(),
    missingTargetFiles: 0,
  };
  /**
   What the line says about the files that stand both under the level the plan's data spells a path with and one level up,
   which no row can be read against.
   */
  const twice = standingTwice.length === 0
    ? ''
    : `; ${String(standingTwice.length,)} source files stand both under the level the plan's data spells a path with and `
      + `one level up, so a row keyed by that path names two files and the placing cannot say which it places: ${
        firstFew(standingTwice,)
      }`;
  if (stands === undefined) {
    return {
      number: 7,
      round: 'split-group-into-folders',
      done: false,
      read: {
        count: found.read,
        noun: 'files',
      },
      reason: `no target folder's shelf could be read, so no file's whole path after the move is known: ${
        String(data.standsProblem,)
      }${twice}`,
    };
  }
  /**
   The release files that stand at the whole path their placement names.
   */
  const inPlace = new Set<string>();
  for (const under of releaseUnder) {
    /**
     Where the plan puts this file.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined) {
      found.unplaced
        .push(under,);
      continue;
    }
    /**
     The folder and file name the placement names, and the folder's key when the project's own file holds no row for it.
     */
    const target = targetPathOf({
      row,
      stands,
    },);
    if (target.missing !== undefined) {
      found.missingTargetFolders
        .add(target.missing,);
      found.missingTargetFiles += 1;
      continue;
    }
    /**
     Where the file stands inside its crate, and the crate itself.
     */
    const own = crateAndPathOf({
      pathUnderSource: under,
      crateOfSpelledFolder: stands.crateOfSpelledFolder,
    },);
    /**
     Whether the file stands at the whole path its placement names: the crate it stands in is the crate the row's file
     belongs to after the move, the folder it stands in is the folder the placement names, and its name is the name the
     placement gives it where the row names one.
     */
    const standsAtItsRow = (own.crate === crateOfRow({
      row,
      folded,
    },))
      && (folderOf({ pathUnderSource: own.path, },) === target.folder)
      && ((target.file === '') || ((own.path
        .split('/',)
        .at(-1,)
        ?? '') === target.file));
    if (!standsAtItsRow) {
      found.everywhere
        .push(under,);
      continue;
    }
    inPlace.add(under,);
  }
  /**
   The two kinds of file the move does not place by a row of its own: the sidecars, which follow their subject, and the
   old index files, which the plan's new index files replace.
   */
  const leftovers = await leftoversRead({
    root,
    sources,
    data,
    placements,
    stands,
    folded,
    underOf,
    inPlace,
  },);
  /**
   What the line says about the old index files, which either stand in a folder that still holds a file in place or are
   the ones the move left behind.
   */
  const indexFiles = leftovers.oldIndexFiles === 0
    ? 'no old index file stands under the crate'
    : leftovers.oldIndexFilesLeftBehind
      .length
      === 0
      ? `${String(leftovers.oldIndexFiles,)} old index files were read, and none stands in a folder the move has `
        + 'emptied'
      : `${String(leftovers.oldIndexFilesLeftBehind
        .length,)} of the ${
        String(leftovers.oldIndexFiles,)
      } old index files stand in a folder the move has emptied: ${
        firstFew(leftovers.oldIndexFilesLeftBehind,)
      }`;
  /**
   What the line says about the sidecars, which either follow a subject that places them, stand elsewhere, follow a
   subject the reading cannot follow, name no subject at all, or are a test target root whose row places it.
   */
  const sidecars = leftovers.sidecars === 0
    ? 'no sidecar stands under the crate'
    : `${String(leftovers.sidecars,)} sidecars were read: ${
      String(leftovers.sidecarsWithoutSubject
        .length,)
    } name no subject a file of their folder names, ${
      String(leftovers.sidecarsUnfollowed
        .length,)
    } follow a subject whose own place the reading cannot follow, ${
      String(leftovers.sidecarsElsewhere
        .length,)
    } stand at another folder than the one their placement names, and ${
      String(leftovers.testTargets,)
    } have no row that places them and stand where the program manifest names them`;
  /**
   What the line says about the target folders the project's own file names, which is where every whole path is read.
   */
  const groups = found.missingTargetFolders
    .size
    === 0
    ? `every target folder a row names has its shelf in ${THE_GROUP_OF_EACH_TARGET_FOLDER}, which holds ${
      String(stands.rows,)
    } of them`
    : `${String(found.missingTargetFolders
      .size,)} target folders a row names have no row in ${THE_GROUP_OF_EACH_TARGET_FOLDER}: ${
      firstFew([...found.missingTargetFolders,],)
    }`;
  /**
   What the line says about the level the plan's data spells its paths with, which no file stands under after the move.
   */
  const atTheLevel = level === ''
    ? 'the plan\'s data spells no level above a file\'s own folder, so every path was compared as the tree spells it'
    : underTheLevel.length === 0
      ? `no release file stands under the level ${level}/ the plan's data spells its paths with`
      : `${String(underTheLevel.length,)} of them stand under the level ${level}/ the plan's data spells its paths `
        + 'with, and were compared with the path one level up';
  /**
   What the reason says about the release files, which is the sentence the rounds before this one printed.
   */
  const releaseFiles = found.unplaced
    .length
    > 0
    ? `${String(found.unplaced
      .length,)} of ${String(found.read,)} release files have no placement: ${
      firstFew(found.unplaced,)
    }; ${String(found.everywhere
      .length,)} stand at another path than the one they do have`
    : found.everywhere
      .length
      > 0
      ? `${String(found.everywhere
        .length,)} of ${String(found.read,)} release files stand at another path than the whole path `
        + `their placement names: ${firstFew(found.everywhere,)}`
      : found.missingTargetFiles
        > 0
        ? `${String(found.missingTargetFiles,)} of ${String(found.read,)} release files have a target folder the file `
          + 'that names each shelf holds no row for, and every one of the others stands at the whole path its placement names'
        : `every one of the ${String(found.read,)} release files stands at the whole path its placement names`;
  return {
    number: 7,
    round: 'split-group-into-folders',
    done: (found.read > 0)
      && (found.unplaced
        .length
        === 0)
      && (found.everywhere
        .length
        === 0)
      && (found.missingTargetFolders
        .size
        === 0)
      && (leftovers.sidecarsWithoutSubject
        .length
        === 0)
      && (leftovers.sidecarsUnfollowed
        .length
        === 0)
      && (leftovers.sidecarsElsewhere
        .length
        === 0)
      && (leftovers.oldIndexFilesLeftBehind
        .length
        === 0)
      && (standingTwice.length === 0),
    read: {
      count: found.read,
      noun: 'files',
    },
    reason: found.read === 0
      ? `no release file stands under ${join(
        PACKAGE_FOLDER,
        SOURCE_FOLDER,
      )}`
      : `${releaseFiles}; ${sidecars}; ${indexFiles}; ${groups}; ${atTheLevel}${twice}`,
  };
}
