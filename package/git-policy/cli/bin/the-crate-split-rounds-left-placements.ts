/**
 Where each file of the program crate goes, in the order `layout-placement/README.md` gives, in the one place rounds 5 and
 7 both read it.

 The order is: a row of the planning data, a row whose file stands where this one stands, the split rule, the rule of a
 source folder with one target, and last a row the coordinating session decided under `layout-placement/decided/`. A file
 none of the five places has no placement, and a reading that meets one says so rather than guessing where it goes.

 Three file names are not placed by a row of their own, and all three are the plan's own decision rather than a gap this
 reading fills:

 - an old folder `mod.rs` is replaced by a new index file rather than moved
   (`doc/planning/cli-git-source-layout-target-tree.md`,
   "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files"),
   so it has no placement and a reading leaves it out and counts it.
 - a sidecar, a file whose name ends in `_tests.rs`, follows its subject (`layout-placement/README.md`), which is the file
   of its own folder that names it: the subject's placement is the sidecar's, and its new file name carries the subject's
   with `_tests` on it where its own name did. A sidecar whose subject no file of its folder names has no placement, and a
   sidecar whose subject the data places nowhere has none either.
 - a file two rows of the data send to one place has no placement: no reading of one file's place can say which row it
   came from, and `the-crate-split-rounds-left-placement-faults.ts` names the place and both rows.

 The modules a source folder holds are a fact of the tree and not of the plan's data, which keys its rows by a module's own
 name: `the-crate-split-rounds-left-modules-standing-in-each-folder.ts` reads them, and a caller that hands the reading no
 tree gets the reading of a file whose folder it does not know. A sidecar's subject is read by
 `the-crate-split-rounds-left-subjects-of-sidecars.ts`, which round 7 asks as well, so the command finds a subject one way
 and not two, and a file a `#[path]` line declares is placed by a row of its own.

 A row that names a path spells the file it names with the level the crate's sources stood under when the row was written,
 and that level leaves the crate later; a file standing one level up is placed by the same row
 (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). A caller that hands over the tree makes that check possible,
 and the placing refuses by name when one key names two standing files, rather than picking one of them.
 */
import {
  basename,
  sep,
} from 'node:path';

import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { standingTwiceUnder, } from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  type ModulesStandingInFolders,
  modulesStandingInEachFolderOf,
} from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';
import {
  type PlacementIndex,
  type RowRule,
  placementIn,
  placementIndexIn,
} from './the-crate-split-rounds-left-placement-rules.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import {
  PROGRAM_CRATE,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import {
  folderOf,
  isPlacedByItsOwnRow,
  isSidecar,
  moduleOf,
  type Declaration,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  MOST_SUBJECTS_IN_A_CHAIN,
  subjectsOfSidecars,
} from './the-crate-split-rounds-left-subjects-of-sidecars.ts';

/**
 The rule a file's placement came from: one of the plan's data, or the rule of a sidecar that follows its subject.
 */
export type PlacementRule = RowRule | 'the sidecar rule, following its subject';

/**
 One file's place inside its crate: its path under the crate's `src` folder, the folder it sits in, and the file name the
 move gives it.
 */
export type TargetPath = {
  /**
   The folder's path inside its crate, and the empty text for a file the row puts at the crate's root.
   */
  readonly folder: string;
  /**
   The file name the move gives it, and the empty text for a row that names none.
   */
  readonly file: string;
  /**
   The `crate/folder` key the file that names each target folder's shelf holds no row for, absent when it holds one.
   */
  readonly missing?: string;
};

/**
 The placing of every file of one crate, as the plan's data and its rules answer it.
 */
export type Placements = {
  /**
   Where one file goes, and the rule that placed it, from its path under the crate's `src` folder.
   */
  readonly rowOf: (pathUnderSource: string,) => {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  };
  /**
   The row that places one file standing where it stands, whatever its name ends in: a row keyed by its own path, or a
   row whose file stands where this one stands. A file that takes a row of its own is read by that row and not by the rule
   its name would otherwise take, which is what round 7 asks of a sidecar the plan's data places.
   */
  readonly rowOfTheFileStandingHere: (pathUnderSource: string,) => {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  };
  /**
   Where each target folder of the plan's data stands after the move, and nothing when the file that names it could not be
   read: a caller that compares a file with the whole path its placement names refuses on that rather than comparing the
   tree with a place no decision gives it.
   */
  readonly stands?: WhereEachTargetFolderStands;
};

/**
 What a caller hands the reading beside the plan's data: the facts of the tree the data cannot hold.

 A caller that hands over none gets the reading of a file whose folder it does not know: the row of the file's own
 module, the split rule over every module the plan knows, the one target of the file's folder and the decided row at the
 file's own path. That reading cannot say where a file the move already renamed stands, it cannot say which folder a module
 split from another stands in, and it cannot see that one key of the data names two standing files.
 */
export type PlacementTree = {
  /**
   The modules that stand in each source folder, keyed by the folder's path under the crate's `src` folder.
   */
  readonly standing: ModulesStandingInFolders;
  /**
   The file that declares each module of the crate, keyed by the declared file's path under the crate's `src` folder.
   */
  readonly subjects: ReadonlyMap<string, Declaration>;
  /**
   Every source's path under the crate's `src` folder, which tells whether the same file stands under the data's level as
   well as one level up.
   */
  readonly paths: ReadonlySet<string>;
};

/**
 The tree's facts about a crate, read from the sources a round has already walked.

 @param sources - every file of the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the modules standing in each folder, each declared file's declaring file and module name by its path under
 `src`, and every source's path under that root

 @example
 ```ts
 const tree = placementTreeOf({ sources, sourceRoot });
 ```
 */
export function placementTreeOf({
  sources,
  sourceRoot,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): PlacementTree {
  /**
   Each source's path under the crate's `src` folder, keyed by the source's absolute path.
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
   Each declared file's declaring file, by the same reading round 7 asks, keyed by the path under `src` a placement names
   both of them with.
   */
  const subjects = new Map<string, Declaration>();
  for (const [declared, declaration] of subjectsOfSidecars({
    sources,
    underOf,
  },)) {
    /**
     The declared file's own path under `src`.
     */
    const under = underOf.get(declared,);
    if (under !== undefined) {
      subjects.set(
        under,
        declaration.module === undefined
          ? { declaringFile: underOf.get(declaration.declaringFile,)
            ?? '', }
          : {
            declaringFile: underOf.get(declaration.declaringFile,)
              ?? '',
            module: declaration.module,
          },
      );
    }
  }
  return {
    standing: modulesStandingInEachFolderOf({
      sources,
      sourceRoot,
    },),
    subjects,
    paths: new Set(underOf.values(),),
  };
}

/**
 The path a sidecar follows its subject to, when the chain of subjects ends at a file that stands on its own.

 Only a sidecar follows a subject: a file a `#[path]` line declares is placed by a row of its own, as any other file is,
 and an old index file is replaced rather than moved. A chain of subjects is followed only through sidecars, which is the
 one place a subject of its own is read from.

 @param tree - the tree's two facts, which hold each declared file's declaring file

 @param pathUnderSource - the sidecar's path under the crate's `src` folder

 @returns the path under `src` of the file whose placement the sidecar takes, and nothing when no file declares the
 sidecar or its chain of subjects is a circle

 @example
 ```ts
 const subject = subjectPathOf({ tree, pathUnderSource: 'native/testing/run_progress_tests.rs' });
 ```
 */
function subjectPathOf({
  tree,
  pathUnderSource,
}: {
  readonly tree: PlacementTree;
  readonly pathUnderSource: string;
},): { readonly subject?: string } {
  if (!isSidecar({ pathUnderSource, },))
    return {};
  /**
   The file that declares the sidecar, when one does.
   */
  const declaring = tree.subjects
    .get(pathUnderSource,)
    ?.declaringFile;
  if (declaring === undefined)
    return {};
  return subjectAtTheEndOf({
    tree,
    at: declaring,
    chain: new Set([
      pathUnderSource,
      declaring,
    ],),
  },);
}

/**
 The file one chain of sidecars ends at, which is the file whose placement a sidecar takes.

 @param tree - the tree's two facts, which hold each declared file's declaring file

 @param at - the subject this chain has reached

 @param chain - the files this chain has followed, which a circle would repeat

 @returns the subject at the end of the chain, and nothing when the chain is a circle or runs past the length the
 reading follows

 @example
 ```ts
 const end = subjectAtTheEndOf({ tree, at: 'native/testing/run_progress.rs', chain: new Set(['native/testing/run_progress_tests.rs']) });
 ```
 */
function subjectAtTheEndOf({
  tree,
  at,
  chain,
}: {
  readonly tree: PlacementTree;
  readonly at: string;
  readonly chain: ReadonlySet<string>;
},): { readonly subject?: string } {
  /**
   The subject of that file, and nothing when that file stands on its own: only a sidecar has a subject to follow.
   */
  const next = isSidecar({ pathUnderSource: at, },)
    ? tree.subjects
      .get(at,)
      ?.declaringFile
    : undefined;
  if (next === undefined)
    return { subject: at, };
  if (chain.has(next,) || (chain.size > MOST_SUBJECTS_IN_A_CHAIN))
    return {};
  return subjectAtTheEndOf({
    tree,
    at: next,
    chain: new Set([
      ...chain,
      next,
    ],),
  },);
}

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

/**
 The placing of every file of one crate, read from the plan's data and, when the caller hands it over, from the tree.

 @param data - the plan's placement data

 @param tree - the tree's facts about the crate, and nothing when the caller knows no tree

 @returns the reading of one file's placement, and every crate the plan names

 @throws Error when one key of the data names two standing files, which the tree alone can show

 @example
 ```ts
 const placements = placementsIn(data, tree);
 ```
 */
export function placementsIn(data: PlacementData, tree?: PlacementTree,): Placements {
  /**
   The rows of the data, read once for every file.
   */
  const index: PlacementIndex = placementIndexIn(data,);
  /**
   Where one file goes, in the order the placement guide gives, a sidecar by its subject's placement.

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
    /**
     Whether a row of the file's own plans it: every file does but an old index file and a sidecar, and a test target's
     root is no sidecar even though its name ends in `_tests.rs`, so the crate's manifest makes it a file its own row
     plans (`layout-placement/README.md`, the sidecar paragraph).
     */
    const placedByItsOwnRow: boolean = isPlacedByItsOwnRow({ pathUnderSource, },)
      || namedByTheManifest;
    if (!placedByItsOwnRow) {
      /**
       The file its subject's placement puts a sidecar, and nothing when the sidecar stands on no subject.
       */
      const { subject, } = tree === undefined
        ? {}
        : subjectPathOf({
          tree,
          pathUnderSource,
        },);
      /**
       Where the subject goes, and nothing when the sidecar stands on no subject.
       */
      const placed = subject === undefined
        ? {}
        : placementIn({
          data,
          index,
          pathUnderSource: subject,
          standing: tree?.standing
            .get(folderOf({ pathUnderSource: subject, },),),
        },);
      if ((subject !== undefined) && (placed.row !== undefined) && (placed.rule !== undefined)) {
        /**
         The sidecar's own module and its subject's, which decide the file name the sidecar takes: a sidecar named after
         its subject carries the subject's new name with `_tests` on it, and one whose name its own `#[path]` line gives
         keeps that name.
         */
        const own = moduleOf({ pathUnderSource, },);
        const follows = own === `${moduleOf({ pathUnderSource: subject, },)}_tests`;
        return {
          row: {
            crate: placed.row.crate,
            folder: placed.row.folder,
            file: follows ? `${placed.row.file}_tests` : own,
          },
          rule: 'the sidecar rule, following its subject',
        };
      }
      /**
       A sidecar no subject places is placed by the row its own path names, as the mover places it, and a sidecar nothing
       names has no placement.
       */
    }
    return placementIn({
      data,
      index,
      pathUnderSource,
      standing: tree?.standing
        .get(folderOf({ pathUnderSource, },),),
    },);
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
      return placementIn({
        data,
        index,
        pathUnderSource: asked,
        standing: tree?.standing
          .get(folderOf({ pathUnderSource: asked, },),),
      },);
    },
    ...(data.stands === undefined ? {} : { stands: data.stands, }),
  };
}

/**
 Where one file's placement puts it: the folder path inside its crate, and the file name the move gives it.

 The path is the whole one the plan's own step 7 writes
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order"): `<group>/<folder>/<file>.rs` under the owner's one
 level of groups for a program folder that has a group, `<folder>/<file>.rs` for a program folder the data puts directly
 under `src`, and, for a folder of a library the split lifts, the folder's own name inside the library's spelled folder. A
 row that names no file name keeps the tree's own, so its target ends at the folder.

 @param row - where the plan puts the file

 @param stands - where each target folder of the plan's data stands after the move

 @returns the folder's path inside the crate and the file name the move gives it, or the folder's key when the file that
 names each target folder's shelf holds no row for it

 @example
 ```ts
 const target = targetPathOf({ row: { crate: 'cli', folder: 'reading_the_command', file: 'one_module' }, stands });
 ```
 */
export function targetPathOf({
  row,
  stands,
}: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
},): TargetPath {
  /**
   Where the row's target folder stands inside its crate.
   */
  const standing = stands.standingOf(row,);
  return {
    folder: standing.folder,
    file: row.file === '' ? '' : `${row.file}.rs`,
    ...(standing.missing === undefined ? {} : { missing: standing.missing, }),
  };
}

/**
 The crate a row's file stands in after the move: the program for the program's own rows and for a library whose files fold
 into it, and the library itself for a library the split lifts.

 @param row - where the plan puts the file

 @param folded - the crate names the plan folds into the program

 @returns the crate the file stands in, named as the rows of the plan's data name it

 @example
 ```ts
 const crate = crateOfRow({ row: { crate: 'safe-file-saving', folder: 'saving_a_file', file: 'saving_a_file' }, folded: new Set(['safe-file-saving']) });
 ```
 */
export function crateOfRow({
  row,
  folded,
}: {
  readonly row: PlacementRow;
  readonly folded: ReadonlySet<string>;
},): string {
  if ((row.crate === PROGRAM_CRATE) || folded.has(row.crate,))
    return PROGRAM_CRATE;
  return row.crate;
}

/**
 The last name of a path, which a reading prints instead of the path itself.

 @param path - the path to name

 @returns its last segment

 @example
 ```ts
 const name = lastNameOf('/repo/package/git-policy/cli/src/native/lock/mod.rs');
 ```
 */
export function lastNameOf(path: string,): string {
  return basename(path,);
}
