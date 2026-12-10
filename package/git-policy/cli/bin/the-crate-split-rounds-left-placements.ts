/**
 Where each file of the program crate goes, in the order `layout-placement/README.md` gives, in the one place rounds 5 and
 7 both read it.

 The order is: a row of the planning data, a row whose file stands where this one stands, the split rule, the rule of a
 source folder with one target, and last a row the coordinating session decided under `layout-placement/decided/`. A file
 none of the five places has no placement, and a reading that meets one says so rather than guessing where it goes.

 Two kinds of file are no row's own, and where each goes is the mover's own rule and not a second copy of it here:

 - an old folder `mod.rs` goes where the data's folder table sends the folder it stands in, or is split into one index for
   each target folder the data names (`bin/native-source-folder-placement.ts`, `placementRowOfOneFile`).
 - a sidecar, a file whose name ends in `_tests.rs`, follows its subject (`layout-placement/README.md`): the file a
   `#[path]` line of the crate names, then the folder's own index file, then the module its own name begins. A sidecar no
   subject places takes the placement the rules of its own module name.

 Both are decided by `placementRowOfOneFile`, the one function the mover places a file by, so this reading and the move
 cannot name two folders for one file. A file two rows of the data send to one place has no placement: no reading of one
 file's place can say which row it came from, and `the-crate-split-rounds-left-placement-faults.ts` names the place and both
 rows.

 The modules a source folder holds, the `#[path]` lines that declare each module and the file each module stands in are
 facts of the tree and not of the plan's data. This reading is handed them twice over: a caller that walked the crate
 builds them with `placementTreeOf`, and a caller that holds only the repository's root finds the same facts on the data
 itself (`placementDataOf`), which is what the reading `split:loops` makes reads. Whichever it is handed, one file's
 placement is read by one rule.

 A row that names a path spells the file it names with the level the crate's sources stood under when the row was written,
 and that level leaves the crate later; a file standing one level up is placed by the same row
 (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). A caller that hands over the tree makes that check possible,
 and the placing refuses by name when one key names two standing files, rather than picking one of them.
 */
import {
  basename,
  join,
  sep,
} from 'node:path';

import {
  type OneFilesPlacement,
  type PlacementRowAnswer,
  type SourceFile,
  indexTargetFoldersOf,
  moduleOfFile,
  placementRowOfOneFile,
  sourceFolderTargetsOf,
  theLastDeclarerOfEachName,
  pathDeclarationsIn,
} from './native-source-folder-placement.ts';
import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { standingTwiceUnder, } from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import { modulesStandingInEachFolderOf, } from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';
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
  type PlacementDataWithTheFacts,
  type PlacementTree,
} from './the-crate-split-rounds-left-what-a-placing-is-handed.ts';
import {
  folderOf,
  isOldIndexFile,
  isPlacedByItsOwnRow,
  isSidecar,
  moduleOf,
  type Declaration,
} from './the-crate-split-rounds-left-source-paths.ts';
import { subjectsOfSidecars, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';

/**
 The rule a file's placement came from: one of the plan's data, the rule of a sidecar that follows its subject, or the
 folder a move already wrote, which a file of a half-moved crate stands in.
 */
export type PlacementRule
  = RowRule
    | 'the sidecar rule, following its subject'
    | 'the folder the move already wrote, where the file stands';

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

export type { PlacementTree, } from './the-crate-split-rounds-left-what-a-placing-is-handed.ts';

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
  /**
   Every `#[path]` line of the crate's sources, read from the texts this walk has already read: the mover names a
   sidecar's subject by this map, and one parser serves the tree and the move.
   */
  const declarers: ReadonlyMap<string, readonly string[]> = pathDeclarationsIn({
    files: sources.sources.map(function oneSource(source: string): { readonly path: string; readonly text: string; } {
      return {
        path: underOf.get(source,) ?? '',
        text: sources.texts.get(source,)
          ?? '',
      };
    },),
  },);
  return {
    standing: modulesStandingInEachFolderOf({
      sources,
      sourceRoot,
    },),
    subjects,
    paths: new Set(underOf.values(),),
    sources,
    sourceRoot,
    declarers,
  };
}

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
function targetFoldersOf(data: PlacementDataWithTheFacts,): ReadonlyMap<string, { readonly crate: string; readonly folder: string; }> {
  /**
   The folders found, by their paths under `src`.
   */
  const found = new Map<string, { readonly crate: string; readonly folder: string; }>();
  if (data.stands === undefined) return found;
  for (const row of [...data.placements.values(), ...data.decided.values(),]) {
    if (row.folder === '') continue;
    const standing = data.stands.standingOf(row,);
    if (standing.missing !== undefined) continue;
    /**
     The folder a lifted library's files stand under, which is the library's own spelled folder.
     */
    const spelled = [...data.stands.crateOfSpelledFolder,]
      .find(function namesTheCrate([, crate]): boolean {
        return crate === row.crate;
      },)?.[0];
    const path = spelled === undefined
      ? standing.folder
      : (standing.folder === '' ? spelled : `${spelled}/${standing.folder}`);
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

/**
 Each source folder's files, as the mover's rule reads them: its path under `src`, its module, its text, whether it is a
 sidecar and whether the crate's manifest names it a test target's root.

 The walk is the tree's own, so no file is read twice, and the manifest's roots are the data's own reading of the crate's
 `Cargo.toml`.

 Two lists are answered, keyed the same way. The first holds a folder's own files, which is what a sidecar's subject is
 looked for in. The second holds the folder's own files and every file below it, which is what the move's own walk of that
 folder reads (`readSourceFiles` in `bin/native-source-folder-placement.ts`): an index's `mod` lines may declare a folder
 below it, and only a file below it says where that index's declarations land.

 @param tree - the tree's facts, whose walk and declarations the files are built from

 @param testTargets - the roots of the crate's test targets, as their paths under `src/`

 @returns each folder's own files and the files of it and every folder below it, keyed by the folder's path under `src`,
 the crate's root being the empty text

 @example
 ```ts
 const files = filesOfEachFolderOf({ tree, testTargets: data.testTargets });
 ```
 */
function filesOfEachFolderOf({ tree, testTargets, }: {
  readonly tree: PlacementTree;
  readonly testTargets?: ReadonlySet<string> | undefined;
},): {
  readonly own: ReadonlyMap<string, readonly SourceFile[]>;
  readonly below: ReadonlyMap<string, readonly SourceFile[]>;
} {
  /**
   Each folder's files.
   */
  const files = new Map<string, SourceFile[]>();
  for (const source of tree.sources.sources) {
    /**
     The file's path under the crate's `src` folder, which the mover names it by.
     */
    const under = nameInTree({
      root: tree.sourceRoot,
      path: source,
    },);
    const module = moduleOfFile({ file: source, },);
    const named = under.includes('/',) ? under.slice(0, under.lastIndexOf('/',),) : '';
    const one: SourceFile = {
      path: under,
      module,
      text: tree.sources.texts.get(source,)
        ?? '',
      sidecar: isSidecar({ pathUnderSource: under, },),
      testTarget: testTargets?.has(under,)
        ?? false,
      declaredBy: tree.declarers.get(`${module}.rs`,)
        ?? [],
    };
    const held: SourceFile[] = files.get(named,)
      ?? [];
    held.push(one,);
    files.set(
      named,
      held,
    );
  }
  /**
   Each folder, and every folder above it, which the mover's walk of that folder reads its files from. Every list is a list
   of its own: the folder's own files are the reading a sidecar's subject is looked for in, and a folder's list must not
   grow with the files below it.
   */
  const heldByEveryAncestor = new Map<string, SourceFile[]>();
  for (const [folder, held] of files) {
    heldByEveryAncestor.set(
      folder,
      [...held,],
    );
  }
  for (const [folder, own] of files) {
    /**
     The folder the walk would read this folder's files from, built one segment at a time: every folder above this one
     stands at the segments before its last, and the crate's own root stands above the first.
     */
    let above = '';
    for (const segment of folder === '' ? [] : folder.split('/',)) {
      /**
       The files that folder holds, this folder's own among them.
       */
      const withBelow: SourceFile[] = heldByEveryAncestor.get(above,)
        ?? [];
      withBelow.push(...own,);
      heldByEveryAncestor.set(
        above,
        withBelow,
      );
      above = above === '' ? segment : `${above}/${segment}`;
    }
  }
  return {
    own: filesInTheWalksOrder({ lists: files, },),
    below: filesInTheWalksOrder({ lists: heldByEveryAncestor, },),
  };
}

/**
 One set of file lists, each in the order the tree's walk reads it.

 The order is the tree's own and not the order a map was built in, so a reading that walks a folder reads its files as the
 move's walk of that folder does.

 @param lists - the lists, keyed by the folder's path under `src`

 @returns the lists, each sorted by the file's path

 @example
 ```ts
 const lists = filesInTheWalksOrder({ lists });
 ```
 */
function filesInTheWalksOrder({ lists, }: {
  readonly lists: ReadonlyMap<string, readonly SourceFile[]>;
},): ReadonlyMap<string, readonly SourceFile[]> {
  /**
   The lists in the walk's order.
   */
  const ordered = new Map<string, readonly SourceFile[]>();
  for (const [folder, held] of lists) {
    ordered.set(
      folder,
      sortedByPath({ files: held, },),
    );
  }
  return ordered;
}

/**
 One folder's files, in the order the tree's walk reads them.

 @param files - the folder's files

 @returns the same files, sorted by the path each stands at

 @example
 ```ts
 const sorted = sortedByPath({ files });
 ```
 */
function sortedByPath({ files, }: {
  readonly files: readonly SourceFile[];
},): readonly SourceFile[] {
  return files.toSorted(function byPath(
    left,
    right,
  ): number {
    return left.path < right.path ? -1 : (left.path > right.path ? 1 : 0);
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

 The tree a caller hands is used; a caller that hands none is read against the facts the data itself holds, which
 `placementDataOf` read from the repository's root. Either way a file that is no row's own is placed by
 `placementRowOfOneFile`, the mover's one rule, so the two readings cannot answer a file differently.

 @param data - the plan's placement data, with the facts a placing is handed when its own reader made it

 @param tree - the tree's facts about the crate, and nothing when the caller hands none

 @returns the reading of one file's placement, and every crate the plan names

 @throws Error when one key of the data names two standing files, which the tree alone can show

 @example
 ```ts
 const placements = placementsIn(data, tree);
 ```
 */
export function placementsIn(data: PlacementDataWithTheFacts, tree?: PlacementTree,): Placements {
  /**
   The rows of the data, read once for every file.
   */
  const index: PlacementIndex = placementIndexIn(data,);
  /**
   The tree's facts: the caller's own walk where it handed one, and otherwise the walk the data's reader made.
   */
  const facts: PlacementTree | undefined = tree ?? data.tree;
  /**
   Each source folder's files, built once for this reading: a sidecar's subject is a file of its folder, and no rule can
   name one without them.
   */
  const filesOf = facts === undefined
    ? undefined
    : filesOfEachFolderOf({
      tree: facts,
      testTargets: data.testTargets,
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
  const mover = data.mover;
  /**
   The folders the plan names as target folders, which a half-moved crate's move has already written.
   */
  const targetFolders = targetFoldersOf(data,);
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
    // An old index file the tree does not hold is no file of one folder: a folder's rules would otherwise answer for a
    // path nothing stands at, and the control that holds an emptied outer index to no placement failed on the moved tree
    // until this line stood.
    if ((tree !== undefined) && isOldIndexFile({ pathUnderSource, },) && !tree.paths.has(pathUnderSource))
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
      const answer: OneFilesPlacement = facts === undefined || mover === undefined || files === undefined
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
            text: facts.sources.texts.get(join(
              facts.sourceRoot,
              pathUnderSource,
            ),)
              ?? '',
            sidecar: isSidecar({ pathUnderSource, },),
            testTarget: namedByTheManifest,
            declaredBy: facts.declarers.get(`${moduleOfFile({ file: pathUnderSource, },)}.rs`,)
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
            const { row, } = placementIn({
              data,
              index,
              pathUnderSource: subject.path,
              standing: facts?.standing
                .get(folderOf({ pathUnderSource: subject.path, },),),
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
      if ((answer !== undefined) && ('refusal' in answer || 'splitsInto' in answer)) {
        if ((answer !== undefined) && ('refusal' in answer) && targetFolders.has(folder,)) {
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
        return wholeFolderOf(pathUnderSource,) ?? {};
      }
      if (answer !== undefined && 'row' in answer) {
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
    return placementIn({
      data,
      index,
      pathUnderSource,
      standing: facts?.standing
        .get(folderOf({ pathUnderSource, },),),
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
    readonly row: PlacementRow;
    readonly rule: RowRule
  } | undefined {
    /**
     The whole folder this file stands in, and nothing when the data places no whole source folder into it.
     */
    const whole = index.wholeFolderAt.get(folderOf({ pathUnderSource, },),);
    if (whole === undefined) return undefined;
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
      return placementIn({
        data,
        index,
        pathUnderSource: asked,
        /**
         The modules standing in the file's folder: a folder the tree holds and whose files no row places by one of their
         own answers with no module at all, never with every module the plan knows, which is what a reading told no tree
         reads (`the split rule, joining <a module of another folder>` claims a sidecar of a folder that holds only
         sidecars otherwise).
         */
        standing: tree === undefined
          ? undefined
          : (tree.standing
              .get(folderOf({ pathUnderSource: asked, },),) ?? []),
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
