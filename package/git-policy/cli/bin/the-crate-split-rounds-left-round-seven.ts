/**
 Round 7 of the crate split, read out of the plan's placement data and out of where each file stands.

 Step 7 moves every release file of the crate into the folder its placement names, and the plan's own rule is that no
 file is left standing where it was. So the reading takes every release file of the crate, resolves its placement in the
 order `layout-placement/README.md` gives (through `the-crate-split-rounds-left-placements.ts`, the one place rounds 5 and
 7 both read), and asks whether it stands at the whole path its placement names: the crate, the group above its folder
 where the data gives the folder one, the folder, and the file name the move gives it.

 The plan's own step 7 writes that path in one sentence
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order"): "`src/<folder>/<file>.rs` for the program, or
 `src/<group>/<folder>/<file>.rs` under the owner's one level of groups (a one-folder entry keeps
 `src/<folder>/<file>.rs`), and `src/<crate>/<folder>/<file>.rs` for the eight libraries while they still live inside
 it." A folder the data names no group for is compared with its folder below its crate, and the line says how many such
 folders it compared, so a reader sees what that count does not cover.

 Two kinds of file are read apart from the release files, and the plan decides both:
 `the-crate-split-rounds-left-sidecars-and-old-index-files.ts` reads them, and its doc quotes the sentences that decide
 what a sidecar follows and what an old index file left behind is; the subject a sidecar follows is read in
 `the-crate-split-rounds-left-subjects-of-sidecars.ts`. A file none of the four sources places cannot be
 shown to stand at its placement, so it stands elsewhere for this reading: the line names those separately from the files
 whose placement it read and which are somewhere else.

 The plan's data spells a file's path with the level the crate's sources stood under when the row was written, and that
 level leaves the crate later (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). A file that stands both under
 that level and one level up is read by no row at all, because one key of the data would then name two files, so the line
 names those paths and reads not done.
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
  placementsIn,
  targetPathOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  PACKAGE_FOLDER,
  PROGRAM_CRATE,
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
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 Round 7, `refactor/git-policy-cli-split-group-into-folders`: step 7's move into the target folders.

 @param root - repository root the data and the sources are read from

 @param sources - every file of the crate's sources, read once for every predicate

 @returns the reading, done when every release file stands at the whole path its placement names, every sidecar follows
 a subject that places it, and no old index file stands in a folder the move emptied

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
   The plan's placement data.
   */
  const data = await placementDataOf({ root, },);
  /**
   The placing of one file, in the order the placement README gives.
   */
  const placements: Placements = placementsIn(data,);
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   What the reading found: the files it placed, those standing elsewhere, those it could not place, and the target
   folders of the program the data does not group.
   */
  const found = {
    read: 0,
    everywhere: [] as string[],
    unplaced: [] as string[],
  };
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
   The release files that stand at the whole path their placement names.
   */
  const inPlace = new Set<string>();
  /**
   The target folders of the program the placement data puts under a group.
   */
  const groupedFolders = new Set<string>();
  /**
   The target folders of the program the placement data names no group for.
   */
  const ungroupedFolders = new Set<string>();
  /**
   The level every path key of the plan's data carries above a file's own folder, which is what a key spells a file one
   level up with.
   */
  const level = levelOfDataPaths({ data, },);
  /**
   Every source's path under the crate's `src` folder.
   */
  const underSource = new Set(underOf
    .values(),);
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
  for (const [file, under,] of underOf) {
    if (isOldIndexFile({ pathUnderSource: under, },) || isSidecar({ pathUnderSource: under, },))
      continue;
    found.read += 1;
    /**
     Where the plan puts this file.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined) {
      found.unplaced
        .push(under,);
      continue;
    }
    if (row.crate === PROGRAM_CRATE) {
      if (data.groups
        .has(row.folder,))
        groupedFolders.add(row.folder,);
      else
        ungroupedFolders.add(row.folder,);
    }
    /**
     Where the file stands inside its crate, and the crate itself.
     */
    const own = crateAndPathOf({
      pathUnderSource: under,
      crates: placements.crates,
    },);
    /**
     The folder and file name the placement names.
     */
    const target = targetPathOf({
      row,
      groups: data.groups,
    },);
    /**
     Whether the file stands at the whole path its placement names: the folder it stands in is the folder the placement
     names, and its name is the name the placement gives it where the row names one.
     */
    const stands = (own.crate === row.crate)
      && (folderOf({ pathUnderSource: own.path, },) === target.folder)
      && ((target.file === '') || ((own.path
        .split('/',)
        .at(-1,)
        ?? '') === target.file));
    if (!stands) {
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
   subject the reading cannot follow, or name no subject at all.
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
    } stand at another folder than their subject's placement, and ${
      String(leftovers.testTargets,)
    } stand where the program manifest names them`;
  /**
   How many target folders of the program the data groups.
   */
  const grouped = groupedFolders.size;
  /**
   How many target folders of the program the data names no group for.
   */
  const ungrouped = ungroupedFolders.size;
  /**
   What the line says about the groups, which the placement data names for some program folders and for none of the
   others.
   */
  const groups = grouped === 0
    ? 'the placement data names no group for the program, so a program file was compared with its folder below its '
      + 'crate and with no group above it'
    : `the placement data gives a group to ${String(grouped,)} target folders of the program and names none for ${
      String(ungrouped,)
    }, so a program file in one of those ${String(ungrouped,)} was compared with its folder below its crate and `
      + 'with no group above it';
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
        'src',
      )}`
      : `${releaseFiles}; ${sidecars}; ${indexFiles}; ${groups}${twice}`,
  };
}
