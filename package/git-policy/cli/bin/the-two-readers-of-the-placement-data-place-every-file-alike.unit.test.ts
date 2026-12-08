/**
 The two readers of the placement data place every source file of this crate in one folder.

 The data is `doc/planning/cli-git-source-layout-groups.json` and the rows under
 `layout-placement/decided/`, and `layout-placement/README.md` gives the order a file's placement is found in: a row of
 the planning data, then the split rule, then the one target of a source folder, and last a decided row. The split's two
 commands and the tool that moves folders follow that order, and `placementsIn` is the one reading of it.

 The crate's source guard `source_guard/no_lifted_library_file_names_a_program_text_helper_tests.rs` reads a decided row
 before any of the four, so a file that has a decided row and an earlier source of the README's order is placed in two
 folders by the two readers, and the decided row is a decision nothing carries out.

 This file holds the two readers together until the Rust guard reads the data in the README's order, which is a change of
 the guard and not of this round. It reads the real data of the checkout it runs in, because the disagreement it refuses
 is a fact of that data and a fixture of its own would hold whatever the case wrote. A reading proved only by this
 checkout could pass by reaching nothing, so one case states what the reading reached.

 In TS you'd write (pseudocode):
 ```ts
 const reading = await disagreements({ shownTheTree: false }); // { where: [], files: 4572, decidedRows: 357 }
 ```
 */
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type PlacementAnswer,
  readEveryDecidedRow,
  readPlacementData,
} from './native-source-folder-placement.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import {
  readLayout,
  readPlacement,
} from './native-source-folder-move.ts';
import {
  foldersHoldingPlacedRust,
  foldersPlaced,
  foldersStanding,
  namedFolders,
  resolvedSourceFolders,
} from './native-move-every-source-folder.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  keyOfStandingPath,
  levelOfDataPaths,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
  targetPathOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  PACKAGE_FOLDER,
  PLACEMENT_DATA,
} from './the-crate-split-rounds-left-reading.ts';
import {
  readCrateSources,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';

/**
 The repository this checkout is, read from the folder this file stands in: `bin` is four folders below its top.
 */
const REPOSITORY = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The word a reader's answer is printed with when it places the file nowhere.
 */
const NOWHERE = '(no placement)';

/**
 One row a reader answered with, as a line prints it.

 @param row - the row a reader placed the file by

 @returns the crate and the folder the row names

 @example
 ```ts
 const written = answerTextOf({ crate: 'cli', folder: 'landing_commits', file: 'service_commit_starts_the_server' });
 ```
 */
function answerTextOf(row: PlacementRow,): string {
  return `${row.crate}/${row.folder}`;
}

/**
 What one reading of the two orders found: each file they place differently, and how many files and decided rows it read.

 @param shownTheTree - whether the README's order is read with the facts of the tree the crate's sources are, which is
 the reading round 5 and the tool that moves folders make, or without them, which is the reading `split:loops` makes and
 the one a caller that hands no tree gets

 @returns the disagreement each reader places differently, as one line naming the file and both answers, and the counts of
 what the reading reached

 @example
 ```ts
 const reading = await disagreements({ shownTheTree: false });
 ```
 */
async function disagreements({ shownTheTree, }: {
  readonly shownTheTree: boolean;
}): Promise<{
  readonly where: readonly string[];
  readonly files: number;
  readonly decidedRows: number;
}> {
  /**
   The plan's placement data and the rows a round decided.
   */
  const data: PlacementData = await placementDataOf({ root: REPOSITORY, },);
  /**
   The level every path key of the data carries, which a decided row is looked up by.
   */
  const level = levelOfDataPaths({ data, },);
  /**
   Every source of the crate, read once, which is how a file's path under `src` is named.
   */
  const sources = await readCrateSources({ root: REPOSITORY, },);
  /**
   The folder the sources stand in.
   */
  const sourceRoot = sourceRootOf({ root: REPOSITORY, },);
  /**
   The README's order, told the tree's facts where this case reads it that way.
   */
  const placements: Placements = shownTheTree
    ? placementsIn(
      data,
      placementTreeOf({
        sources,
        sourceRoot,
      },),
    )
    : placementsIn(data,);
  /**
   Each file the two orders place differently, in the order the walk reads the tree.
   */
  const where: string[] = [];
  for (const source of sources.sources) {
    /**
     This file's path under the crate's `src` folder, which both readers name it by.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: source,
    },);
    /**
     The decided row at this file's path, which the decided-first order answers with before any other source.
     */
    const decided = data.decided.get(keyOfStandingPath({
      pathUnderSource: under,
      level,
    },),);
    if (decided === undefined)
      continue;
    /**
     Where the README's order puts the file: a decided row is its last source, so a file with one is placed, unless two
     rows send their files to one place and the placing answers nothing for either.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined) {
      where.push(
        `\`${under}\`: the README's order says ${NOWHERE}, and the decided-first order says ${answerTextOf(decided,)}`,
      );
      continue;
    }
    if ((row.crate === decided.crate) && (row.folder === decided.folder))
      continue;
    where.push(
      `\`${under}\`: the README's order says ${answerTextOf(row,)}, `
        + `and the decided-first order says ${answerTextOf(decided,)}`,
    );
  }
  return {
    where,
    files: sources.sources.length,
    decidedRows: data.decided.size,
  };
}

/**
 The folder of one file's placement, as a path under the crate's `src` folder, which is the thing every placing here is
 compared by.

 A row of a lifted library's folder names the crate and the folder inside that crate, and the mover writes the library's
 own spelled folder in front of both, so the spelled folder is put back in front of a row of a lifted crate.

 @param options - the row the placement names, and the shelf each target folder stands under

 @returns the folder's path under `src/`, or the key no row of the project's file names
 */
function folderUnderSourceOf({ row, stands, }: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
},): string | { readonly missing: string; } {
  const target = targetPathOf({
    row,
    stands,
  },);
  if (target.missing !== undefined) return { missing: target.missing, };
  /**
   The folder a lifted library's files stand under, which is the library's own spelled folder.
   */
  const spelled = [...stands.crateOfSpelledFolder,]
    .find(function namesTheCrate([, crate]): boolean {
      return crate === row.crate;
    },)?.[0];
  if (spelled === undefined) return target.folder;
  return target.folder === '' ? spelled : `${spelled}/${target.folder}`;
}

/**
 One placing's answer for one file: the folder it names, as a path under `src/`, or the words that say it names none.
 */
type OnePlacingsAnswer = {
  readonly folder: string;
  readonly note?: string;
};

/**
 The mover's own placing of every source file of the crate, read the way its every-folder dry run reads it.

 The folders are the queue that dry run builds, read by the functions that build it, and each queued folder is placed by
 the call the dry run makes for it. A file standing in a folder the queue does not visit already stands at its target: a
 target folder the move wrote, or the crate's own root, which no move touches. A file a queued folder places nowhere is an
 old index file the move splits into one index for each target folder, which no placing names as one file of one folder.

 @returns the answer each file is given, and the counts of what the reading reached
 */
async function theMoversPlacingOfEveryFile(): Promise<{
  readonly answers: ReadonlyMap<string, OnePlacingsAnswer>;
  readonly queuedFolders: number;
  readonly filesInNoQueuedFolder: number;
}> {
  /**
   The crate's own root, and the four files its reading is given.
   */
  const crateRoot = join(
    REPOSITORY,
    PACKAGE_FOLDER,
  );
  const dataPath = join(
    REPOSITORY,
    PLACEMENT_DATA,
  );
  const decidedPath = join(
    crateRoot,
    'layout-placement',
    'decided',
  );
  const groupPath = join(
    crateRoot,
    'layout-placement',
    'the-group-of-each-target-folder.json',
  );
  /**
   Where the crate's own sources start, and every name the move reads the data by.
   */
  const layout = await readLayout({ crateRoot, dataPath, },);
  const data = await readPlacementData({ path: dataPath, },);
  const group: TheGroupOfEachTargetFolder = await readGroupRecord({ path: groupPath, },);
  const decided = await readEveryDecidedRow({ path: decidedPath, },);
  /**
   The folders the dry run's order visits, built the way the dry run builds them.
   */
  const named = namedFolders({
    data,
    group,
    sourceRoot: layout.sourceFolder,
  },);
  const standing = await foldersStanding({
    crateRoot,
    sourceRoot: layout.sourceFolder,
  },);
  const resolved = resolvedSourceFolders({
    keys: [...data.folderPlacement.keys(),],
    standing,
  },);
  const decidedFolders = resolvedSourceFolders({
    keys: [...new Set([...decided.keys(),].map(function folderOf(key): string {
      return dirname(key,);
    },),),],
    standing,
  },).folders;
  const queued = foldersPlaced({
    folders: resolved.folders,
    sourceFolders: [
      ...await foldersHoldingPlacedRust({
        crateRoot,
        sourceRoot: layout.sourceFolder,
        placements: data.placements,
      },),
      ...decidedFolders,
    ],
    targetFolders: named,
  },);
  /**
   Each queued folder's path without the source root's own level, which is how every path here is spelled.
   */
  const queuedFolders = new Set(queued.map(function belowTheLevel(folder): string {
    const prefix = layout.sourceFolder === '' ? '' : `${layout.sourceFolder}/`;
    return folder.startsWith(prefix,) ? folder.slice(prefix.length,) : folder;
  },),);
  /**
   Each file's answer, and the folders the mover refuses whole.
   */
  const answers = new Map<string, OnePlacingsAnswer>();
  const refusedFolders = new Set<string>();
  for (const folder of queued) {
    let answer: PlacementAnswer;
    try {
      // oxlint-disable-next-line no-await-in-loop -- the mover's dry run asks one folder at a time
      answer = await readPlacement({
        crateRoot,
        sourceFolder: folder,
        dataPath,
        decidedPath,
        groupPath,
      },);
    }
    catch (error) {
      refusedFolders.add(folder,);
      console.error(`the mover refuses the folder ${folder}: ${(error as Error).message.slice(0, 200,)}`,);
      continue;
    }
    for (const placement of answer.placements) {
      answers.set(placement.source, {
        folder: placement.target.includes('/',)
          ? placement.target.slice(0, placement.target.lastIndexOf('/',),)
          : '(the crate root)',
      },);
    }
    for (const refused of answer.refused) {
      answers.set(refused.source, { folder: `the mover refuses it: ${refused.message.slice(0, 160,)}`, },);
    }
  }
  /**
   The files of the crate, each answered by the folder it stands in when the queue visits no folder of it.
   */
  const sources = await readCrateSources({ root: REPOSITORY, },);
  const sourceRoot = sourceRootOf({ root: REPOSITORY, },);
  let filesInNoQueuedFolder = 0;
  for (const source of sources.sources) {
    const under = nameInTree({ root: sourceRoot, path: source, },);
    if (answers.has(under,)) continue;
    const folder = dirname(under,) === '.' ? '' : dirname(under,);
    if (refusedFolders.has(folder,)) {
      answers.set(under, { folder: 'the mover refuses the folder it stands in', },);
      continue;
    }
    if (queuedFolders.has(folder,)) continue;
    filesInNoQueuedFolder += 1;
    answers.set(under, { folder: dirname(under,) === '.' ? '(the crate root)' : dirname(under,), },);
  }
  return {
    answers,
    queuedFolders: queued.length,
    filesInNoQueuedFolder,
  };
}

/**
 What the three placings of every source file of the crate answer, and which files they answer differently.

 The three are the command's reader handed no tree, which is the reading `split:loops` makes, the same reader handed the
 tree's facts, and the mover's own placing as its every-folder dry run reads it.

 @returns the files each pair of placings answers with another folder, and the counts of what the reading reached
 */
async function theThreePlacingsOfEveryFile(): Promise<{
  readonly betweenTheReadings: readonly string[];
  readonly theTreeAndTheMover: readonly string[];
  readonly theNoTreeAndTheMover: readonly string[];
  readonly files: number;
  readonly queuedFolders: number;
  readonly filesInNoQueuedFolder: number;
  readonly decidedRows: number;
  readonly placedByTheMover: number;
}> {
  /**
   The data, the tree's facts, and both readings of the command's reader.
   */
  const data: PlacementData = await placementDataOf({ root: REPOSITORY, },);
  const sources = await readCrateSources({ root: REPOSITORY, },);
  const sourceRoot = sourceRootOf({ root: REPOSITORY, },);
  const noTree = placementsIn(data,);
  const withTree = placementsIn(
    data,
    placementTreeOf({
      sources,
      sourceRoot,
    },),
  );
  const mover = await theMoversPlacingOfEveryFile();
  /**
   One reading's answer for one file.
   */
  function answerOf({ placements, under, }: {
    readonly placements: Placements;
    readonly under: string;
  },): OnePlacingsAnswer {
    let row: PlacementRow | undefined;
    try {
      ({ row, } = placements.rowOf(under,));
    }
    catch (error) {
      return { folder: `THREW ${(error as Error).message.slice(0, 200,)}`, };
    }
    if (row === undefined) return { folder: NOWHERE, };
    if (data.stands === undefined) return { folder: `(no group file: ${String(data.standsProblem,)})`, };
    const folder = folderUnderSourceOf({ row, stands: data.stands, },);
    return typeof folder === 'string' ? { folder, } : { folder: `(no shelf row for ${folder.missing})`, };
  }
  const betweenTheReadings: string[] = [];
  const theTreeAndTheMover: string[] = [];
  const theNoTreeAndTheMover: string[] = [];
  let placedByTheMover = 0;
  for (const source of sources.sources) {
    const under = nameInTree({ root: sourceRoot, path: source, },);
    const noTreeAnswer = answerOf({ placements: noTree, under, },);
    const treeAnswer = answerOf({ placements: withTree, under, },);
    const moverAnswer = mover.answers.get(under,)
      ?? { folder: NOWHERE, };
    const moverNamesAFolder = moverAnswer.folder !== NOWHERE
      && !moverAnswer.folder.startsWith('the mover refuses',);
    if (moverNamesAFolder) placedByTheMover += 1;
    const line = `\`${under}\`: no tree ${noTreeAnswer.folder}; tree ${treeAnswer.folder}; mover ${moverAnswer.folder}`;
    if (noTreeAnswer.folder !== treeAnswer.folder) betweenTheReadings.push(line,);
    if (treeAnswer.folder !== moverAnswer.folder) theTreeAndTheMover.push(line,);
    if (noTreeAnswer.folder !== moverAnswer.folder) theNoTreeAndTheMover.push(line,);
  }
  return {
    betweenTheReadings: cappedLines(betweenTheReadings,),
    theTreeAndTheMover: cappedLines(theTreeAndTheMover,),
    theNoTreeAndTheMover: cappedLines(theNoTreeAndTheMover,),
    files: sources.sources.length,
    queuedFolders: mover.queuedFolders,
    filesInNoQueuedFolder: mover.filesInNoQueuedFolder,
    decidedRows: data.decided.size,
    placedByTheMover,
  };
}

/**
 The files that disagree, with one line first saying how many there are, so a failing case's message names the files and
 still ends at a length a reader can take in.

 @param lines - one line for each file the placings answer differently

 @returns no line at all when they agree, and otherwise the count and the first files of the list
 */
function cappedLines(lines: readonly string[],): readonly string[] {
  if (lines.length === 0) return [];
  return [`${String(lines.length,)} files answer differently:`, ...lines.slice(
    0,
    120,
  ),];
}

await describe({
  name: 'the two readers of the placement data',
  children: [
    //region The decision every row is

    it({
      name: 'places every file in one folder by the README order and by the decided-first order, the tree handed over',
      fn: async () => {
        /**
         The reading of the two orders, the README's told the tree's facts.
         */
        const reading = await disagreements({ shownTheTree: true, },);
        expect(reading.where,).toEqual([],);
      },
    },),

    it({
      name: 'places every file in one folder by the README order and by the decided-first order, no tree handed over',
      fn: async () => {
        /**
         The reading of the two orders, the README's told no tree: the reading `split:loops` makes, which knows the
         folder of no file and so lets the split rule join a module of any folder.
         */
        const reading = await disagreements({ shownTheTree: false, },);
        expect(reading.where,).toEqual([],);
      },
    },),

    //endregion

    //region What every row stands on

    it({
      name: 'reads the sources and the decided rows, so a reading that reached neither says so',
      fn: async () => {
        /**
         The reading of the two orders told no tree, whose counts are the walk's own.
         */
        const reading = await disagreements({ shownTheTree: false, },);
        expect(reading.files,).toBeGreaterThan(0,);
        expect(reading.decidedRows,).toBeGreaterThan(0,);
      },
    },),

    //endregion

    //region Every source file, the two readings and the mover

    it({
      name: 'names one folder for every source file of the crate, the reader handed the tree and the mover alike, and the reader handed no tree and the mover alike, and the two readings alike',
      fn: async () => {
        /**
         The three placings of every source file the crate holds.
         */
        const placings = await theThreePlacingsOfEveryFile();
        expect(placings.betweenTheReadings,).toEqual([],);
        expect(placings.theTreeAndTheMover,).toEqual([],);
        expect(placings.theNoTreeAndTheMover,).toEqual([],);
      },
    },),

    it({
      name: 'reads every source file, every queued folder and the mover\'s own placements, so a reading that reached nothing says so',
      fn: async () => {
        /**
         The three placings of every source file the crate holds, whose counts say what the reading reached.
         */
        const placings = await theThreePlacingsOfEveryFile();
        expect(placings.files,).toBeGreaterThan(0,);
        expect(placings.queuedFolders,).toBeGreaterThan(0,);
        expect(placings.decidedRows,).toBeGreaterThan(0,);
        expect(placings.placedByTheMover,).toBeGreaterThan(0,);
      },
    },),

    //endregion
  ],
},);
