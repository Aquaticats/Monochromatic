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
  placeSourceFiles,
  readEveryDecidedRow,
  readPathDeclarations,
  readPlacementData,
  readSourceFiles,
  targetFolderPath,
} from './native-source-folder-placement.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import { readLayout, } from './native-source-folder-move.ts';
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
import { placeOf, } from './the-crate-split-rounds-left-placement-rules.ts';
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
 The folder the crate's own `lib.rs` and `main.rs` stand in, which no move visits and no row moves.
 */
const CRATE_ROOT = '(the crate root)';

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
    ? placementsIn({
      data,
      tree: placementTreeOf({
        sources,
        sourceRoot,
      },),
    },)
    : placementsIn({ data, },);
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
  if (spelled === undefined) return target.folder === '' ? CRATE_ROOT : target.folder;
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
 One target folder's row, as the suggestion of a decided row names it.
 */
type TargetFolderRow = {
  readonly crate: string;
  readonly folder: string;
  readonly sentence: string;
};

/**
 The decided row a writer adds for a file the readers place differently, word for word with the file it goes in.

 No row is suggested for a sidecar, which follows its subject, or an index, which follows the files its folder holds.

 @param options - the file's path under `src/`, the folder the mover places it in, the target folder rows by their path,
 and the data's level

 @returns the sentence naming the file of `layout-placement/decided/` and the JSON row to add, or nothing for a sidecar,
 an index, or a file the mover placed in no target folder the group file names

 @example
 ```ts
 const suggestion = decidedRowSuggestionOf({ under: 'lock/unknown.rs', folder: 'lock', targetRows, level: 'native' });
 ```
 */
const NO_DECIDED_ROW: unique symbol = Symbol('index or sidecar belongs to no target directory');

/**
 The row a writer adds for a file the readers place differently.

 @param under - the file's path under `src/`

 @param folder - the folder the mover placed the file in

 @param targetRows - the target folder rows by their path

 @param level - the data's level

 @returns the row, or the sentinel when the file needs none
 */
function decidedRowSuggestionOf({ under, folder, targetRows, level }: {
  readonly under: string;
  readonly folder: string;
  readonly targetRows: ReadonlyMap<string, TargetFolderRow>;
  readonly level: string;
},): string | typeof NO_DECIDED_ROW {
  /**
   The file's own name, which says whether it is an index or a sidecar no decided row holds.
   */
  const name = under.split('/',)
    .at(-1,)
    ?? '';
  if ((name === 'mod.rs') || name.endsWith('_tests.rs',)) return NO_DECIDED_ROW;
  /**
   The target folder row the mover's folder names, and nothing when the folder is no target folder of the group file.
   */
  const target = targetRows.get(folder,);
  if (target === undefined) return NO_DECIDED_ROW;
  /**
   The key the decided row is written under, which spells the data's level before the file's path.
   */
  const key = keyOfStandingPath({
    pathUnderSource: under,
    level,
  },);
  /**
   The module name the row gives the file.
   */
  const { file, } = placeOf({ pathUnderSource: under, },);
  return `add to layout-placement/decided/${dirname(key,)
    .split('/',)
    .join('__',)}.json the row ${
    JSON.stringify({
      [key]: {
        crate: target.crate,
        folder: target.folder,
        file,
        why: `It is one of the files the folder holds: ${target.sentence}`,
      },
    },)
  }`;
}

/**
 The mover's own placing of every source file of the crate, read the way its every-folder dry run reads it.

 The folders are the queue the dry run builds - `namedFolders`, `foldersStanding`, `resolvedSourceFolders`,
 `foldersPlaced` and `foldersHoldingPlacedRust` - and each queued folder is read by `readPlacement`, the call the dry run
 makes for it.

 A file standing in a folder the queue visits nowhere is one the move already wrote: a target folder of the plan stands in
 the tree beside the source folders the move has not visited, and a file of one stands where the move put it. The crate's own
 root is no folder a move visits either, and its `lib.rs` and `main.rs` stand there. A file of a folder the move already
 wrote whose own shelf the plan names no target folder for - the index of a group folder - is named by no placing.

 @returns the answer each file is given, the target folder rows by their path, and the counts of what the reading
 reached
 */
async function theMoversPlacingOfEveryFile(): Promise<{
  readonly answers: ReadonlyMap<string, OnePlacingsAnswer>;
  readonly targetRows: ReadonlyMap<string, TargetFolderRow>;
  readonly queuedFolders: number;
  readonly targetFolders: number;
}> {
  /**
   The crate's own root, and the four files the dry run reads.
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
   Each target folder row by the path under `src/` its folder stands at, which a suggested row names.
   */
  const targetRows = new Map<string, TargetFolderRow>();
  for (const row of group.rows.values()) {
    const at = targetFolderPath({
      group,
      crate: row.crate,
      folder: row.folder,
      sourceFolder: layout.sourceFolder,
    },);
    if (at.missing !== undefined) continue;
    targetRows.set(at.path, {
      crate: row.crate,
      folder: row.folder,
      sentence: row.what_it_holds ?? row.why,
    },);
  }
  /**
   The folders the dry run's order visits, built the way the dry run builds them.
   */
  const named = namedFolders({
    data,
    group,
    sourceRoot: layout.sourceFolder,
    decided,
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
   Each target folder's path under the source root, which a file of a half-moved crate stands in.

   The plan names a target folder in a row of the planning data and in a folder's own place in the data's table, and a
   folder the data places whole stands with its files where its one target sent them, so both kinds are held here.
   */
  const targetFolders = new Set<string>();
  for (const row of data.placements.values()) {
    if (row.folder === '') continue;
    const at = targetFolderPath({
      group,
      crate: row.crate,
      folder: row.folder,
      sourceFolder: layout.sourceFolder,
    },);
    if (at.missing !== undefined) continue;
    targetFolders.add(belowTheLevel({
      folder: at.path,
      sourceFolder: layout.sourceFolder,
    },),);
  }
  for (const list of data.folderPlacement.values()) {
    for (const target of list) {
      /**
       Where the crate and the folder of one `crate/folder` target meet.
       */
      const slash = target.target.indexOf('/',);
      if (slash <= 0) continue;
      const at = targetFolderPath({
        group,
        crate: target.target.slice(
          0,
          slash,
        ),
        folder: target.target.slice(slash + 1,),
        sourceFolder: layout.sourceFolder,
      },);
      if (at.missing !== undefined) continue;
      targetFolders.add(belowTheLevel({
        folder: at.path,
        sourceFolder: layout.sourceFolder,
      },),);
    }
  }
  for (const row of decided.values()) {
    if (row.folder === '') continue;
    const at = targetFolderPath({
      group,
      crate: row.crate,
      folder: row.folder,
      sourceFolder: layout.sourceFolder,
    },);
    if (at.missing !== undefined) continue;
    targetFolders.add(belowTheLevel({
      folder: at.path,
      sourceFolder: layout.sourceFolder,
    },),);
  }
  /**
   Each file's answer.
   */
  const answers = new Map<string, OnePlacingsAnswer>();
  /**
   Every `#[path]` line of the crate's sources, which the mover's rule names a sidecar's subject by.
   */
  const declarations = theLastDeclarerOfEachName(await readPathDeclarations({ crateRoot, },),);
  for (const folder of queued) {
    let answer: PlacementAnswer;
    try {
      /**
       The folder's files, read by the mover's own walk of one folder.
       */
      // oxlint-disable-next-line no-await-in-loop -- the mover's dry run asks one folder at a time, and that folder's files are read before the folder beside it is asked
      const read = await readSourceFiles({
        crateRoot,
        folder,
      },);
      answer = placeSourceFiles({
        data,
        decided,
        folder,
        files: read.files,
        declarations,
        group,
        programCrate: layout.programCrate,
        sourceFolder: layout.sourceFolder,
      },);
    }
    catch (error) {
      console.error(`the mover refuses the folder ${folder}: ${(error as Error).message.slice(0, 200,)}`,);
      continue;
    }
    for (const placement of answer.placements) {
      answers.set(placement.source, {
        folder: placement.target.includes('/',)
          ? placement.target.slice(0, placement.target.lastIndexOf('/',),)
          : CRATE_ROOT,
      },);
    }
    for (const refused of answer.refused) {
      answers.set(refused.source, { folder: `the mover refuses it: ${refused.message.slice(0, 160,)}`, },);
    }
  }
  /**
   The files the dry run names nothing for, each answered by the folder the move already wrote when the plan names one.
   */
  const sources = await readCrateSources({ root: REPOSITORY, },);
  const sourceRoot = sourceRootOf({ root: REPOSITORY, },);
  for (const source of sources.sources) {
    const under = nameInTree({ root: sourceRoot, path: source, },);
    if (answers.has(under,)) continue;
    const folder = dirname(under,) === '.' ? '' : dirname(under,);
    if (folder === '') {
      answers.set(under, { folder: CRATE_ROOT, },);
      continue;
    }
    if (targetFolders.has(folder,)) answers.set(under, { folder, },);
  }
  return {
    answers: new Map([...answers,].map(function belowTheLevelOfTheLock([under, answer]): [string, OnePlacingsAnswer] {
      return [
        belowTheLevel({ folder: under, sourceFolder: layout.sourceFolder, },),
        answer,
      ];
    },),),
    targetRows: new Map([...targetRows,].map(function belowTheLevelOfTheRow([folder, row]): [string, TargetFolderRow] {
      return [
        belowTheLevel({ folder, sourceFolder: layout.sourceFolder, },),
        row,
      ];
    },),),
    queuedFolders: queued.length,
    targetFolders: targetFolders.size,
  };
}

/**
 The file that declares each name, by that name, which is the last of the files that declare it.

 The reading is the mover's own, `theLastDeclarerOfEachName` in `bin/native-source-folder-placement.ts`, written here so
 this file reads the mover's rule through functions that stood before it: a case of this file then runs against a tree
 whose mover has no such export, and its red names the files rather than the import.

 @param declarers - every file whose `#[path]` line names each name, in the tree's walk order

 @returns the declaring file of each name

 @example
 ```ts
 const declarations = theLastDeclarerOfEachName(new Map([['a_tests.rs', ['lock/a.rs']]]));
 ```
 */
function theLastDeclarerOfEachName(declarers: ReadonlyMap<string, readonly string[]>,): ReadonlyMap<string, string> {
  return new Map([...declarers,].map(function theLastOf([name, declaring]): [string, string] {
    return [
      name,
      declaring.at(-1,)
        ?? '',
    ];
  },),);
}

/**
 One path under the source root, with the source root's own level cut off it.

 @param options - the path, and the source root's path under the crate's `src` folder

 @returns the path the reading compares, which is spelled from the source root

 @example
 ```ts
 belowTheLevel({ folder: 'native/lock', sourceFolder: 'native' }); // 'lock'
 ```
 */
function belowTheLevel({ folder, sourceFolder, }: {
  readonly folder: string;
  readonly sourceFolder: string;
},): string {
  const prefix = sourceFolder === '' ? '' : `${sourceFolder}/`;
  return folder.startsWith(prefix,) ? folder.slice(prefix.length,) : folder;
}

/**
 One reading's row for one file, and the sentence that reading threw instead.

 @param placements - the placing one reading answers

 @param under - the file's path under the crate's `src` folder

 @returns the row that placed the file, and the first of a thrown refusal's words

 @example
 ```ts
 const read = rowOfOneFile({ placements, under: 'native/lock/mod.rs' });
 ```
 */
function rowOfOneFile({ placements, under, }: {
  readonly placements: Placements;
  readonly under: string;
},): { readonly row?: PlacementRow; readonly threw?: string } {
  try {
    /**
     The row that placed the file, absent when the reading places it nowhere.
     */
    const { row, } = placements.rowOf(under,);
    return row === undefined ? {} : { row, };
  }
  catch (error) {
    return { threw: (error as Error).message.slice(0, 200,), };
  }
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
  readonly targetFolders: number;
  readonly decidedRows: number;
  readonly placedByTheMover: number;
}> {
  /**
   The data, the tree's facts, and both readings of the command's reader.
   */
  const data: PlacementData = await placementDataOf({ root: REPOSITORY, },);
  const sources = await readCrateSources({ root: REPOSITORY, },);
  const sourceRoot = sourceRootOf({ root: REPOSITORY, },);
  const noTree = placementsIn({ data, },);
  const withTree = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  const mover = await theMoversPlacingOfEveryFile();
  /**
   One reading's answer for one file.
   */
  function answerOf({ placements, under, }: {
    readonly placements: Placements;
    readonly under: string;
  },): OnePlacingsAnswer {
    /**
     The row that placed the file, and the sentence the reading threw instead.
     */
    const read = rowOfOneFile({
      placements,
      under,
    },);
    if (read.threw !== undefined) return { folder: `THREW ${read.threw}`, };
    /**
     The row the reading answered, absent when it places the file nowhere.
     */
    const { row, } = read;
    if (row === undefined) return { folder: NOWHERE, };
    if (data.stands === undefined) return { folder: `(no group file: ${String(data.standsProblem,)})`, };
    const folder = folderUnderSourceOf({ row, stands: data.stands, },);
    return (typeof folder) === 'string' ? { folder, } : { folder: `(no shelf row for ${folder.missing})`, };
  }
  const betweenTheReadings: string[] = [];
  const theTreeAndTheMover: string[] = [];
  const theNoTreeAndTheMover: string[] = [];
  /**
   The folder the mover's own placing names for each file, which the count of placed files is read from.
   */
  const moverFolders: string[] = [];
  /**
   The data's level, which a decided row's key spells before its file's path.
   */
  const level = levelOfDataPaths({ data, },);
  for (const source of sources.sources) {
    const under = nameInTree({ root: sourceRoot, path: source, },);
    const noTreeAnswer = answerOf({ placements: noTree, under, },);
    const treeAnswer = answerOf({ placements: withTree, under, },);
    const armAnswer = mover.answers.get(under,)
      ?? { folder: NOWHERE, };
    /**
     The folder the arm names, and nothing for a file the mover refuses by name: a refusal is a placing that names no
     folder, as the readers' own word for it is.
     */
    const moverFolder = armAnswer.folder.startsWith('the mover refuses',)
      ? NOWHERE
      : armAnswer.folder;
    if (moverFolder !== NOWHERE) moverFolders.push(moverFolder,);
    if (
      (noTreeAnswer.folder === treeAnswer.folder)
        && (treeAnswer.folder === moverFolder)
    ) continue;
    /**
     The sentence that prints the row a writer adds to place the file where the mover placed it, when the mover's
     folder is one target folder.
     */
    const suggestion = decidedRowSuggestionOf({
      under,
      folder: moverFolder,
      targetRows: mover.targetRows,
      level,
    },);
    const line = `\`${under}\`: no tree ${noTreeAnswer.folder}; tree ${treeAnswer.folder}; mover ${armAnswer.folder}${
      suggestion === NO_DECIDED_ROW ? '' : `; ${suggestion}`
    }`;
    if (noTreeAnswer.folder !== treeAnswer.folder) betweenTheReadings.push(line,);
    if (treeAnswer.folder !== moverFolder) theTreeAndTheMover.push(line,);
    if (noTreeAnswer.folder !== moverFolder) theNoTreeAndTheMover.push(line,);
  }
  return {
    betweenTheReadings: cappedLines(betweenTheReadings,),
    theTreeAndTheMover: cappedLines(theTreeAndTheMover,),
    theNoTreeAndTheMover: cappedLines(theNoTreeAndTheMover,),
    files: sources.sources.length,
    queuedFolders: mover.queuedFolders,
    targetFolders: mover.targetFolders,
    decidedRows: data.decided.size,
    placedByTheMover: moverFolders.length,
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
      name: 'agrees that an outer index whose held files all land in another target folder is no file of one folder, the tree reader and the mover alike',
      fn: async () => {
        /**
         The outer index of the folder whose own `mod` line declares the one folder below it, and whose file lands in
         another target folder: the move drops the folder's declaration and removes the index, so no folder is its place.
         */
        const emptiedOuterIndex = 'safe_file_saving/mod.rs';
        /**
         The command's reader, handed the tree's facts.
         */
        const data: PlacementData = await placementDataOf({ root: REPOSITORY, },);
        const sources = await readCrateSources({ root: REPOSITORY, },);
        const treeReader = placementsIn({
          data,
          tree: placementTreeOf({
            sources,
            sourceRoot: sourceRootOf({ root: REPOSITORY, },),
          },),
        },);
        const { row, } = treeReader.rowOf(emptiedOuterIndex,);
        expect(row,).toBeUndefined();
        /**
         The mover's own placing of that file, whose walk names no folder for an index it splits: the indexes it writes are
         no one file of one folder.
         */
        const mover = await theMoversPlacingOfEveryFile();
        const answered = mover.answers.get(emptiedOuterIndex,)
          ?? { folder: NOWHERE, };
        /**
         The folder the mover's walk names, and nothing for a file it refuses by name: a refusal is a placing that names no
         folder, as the case below counts it.
         */
        const moverFolder = answered.folder.startsWith('the mover refuses',)
          ? NOWHERE
          : answered.folder;
        expect(moverFolder,).toBe(NOWHERE,);
        /**
         Every other file the crate holds is compared by the case below, so a disagreement of any other shape still fails.
         */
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
        expect(placings.targetFolders,).toBeGreaterThan(0,);
        expect(placings.decidedRows,).toBeGreaterThan(0,);
        expect(placings.placedByTheMover,).toBeGreaterThan(0,);
      },
    },),

    //endregion

    //region The row a writer adds

    it({
      name: 'prints the decided row a writer adds for a file the mover placed in a target folder, word for word',
      fn: async () => {
        const line = decidedRowSuggestionOf({
          under: 'lock/unknown.rs',
          folder: 'lock',
          targetRows: new Map([['lock', { crate: 'cli', folder: 'lock', sentence: 'The lock facts.' },],],),
          level: 'native',
        },);
        expect(line,).toBe('add to layout-placement/decided/native__lock.json the row {"native/lock/unknown.rs":{"crate":"cli","folder":"lock","file":"unknown","why":"It is one of the files the folder holds: The lock facts."}}',);
      },
    },),

    it({
      name: 'names no row for a sidecar or an index, and none when the mover placed the file in no target folder the group file names',
      fn: async () => {
        const targetRows: ReadonlyMap<string, TargetFolderRow> = new Map([['lock', { crate: 'cli', folder: 'lock', sentence: 'The lock facts.' },],],);
        expect(decidedRowSuggestionOf({
          under: 'lock/unknown_tests.rs',
          folder: 'lock',
          targetRows,
          level: 'native',
        },),).toBe(NO_DECIDED_ROW);
        expect(decidedRowSuggestionOf({
          under: 'lock/mod.rs',
          folder: 'lock',
          targetRows,
          level: 'native',
        },),).toBe(NO_DECIDED_ROW);
        expect(decidedRowSuggestionOf({
          under: 'lock/unknown.rs',
          folder: 'elsewhere',
          targetRows,
          level: 'native',
        },),).toBe(NO_DECIDED_ROW);
      },
    },),

    //endregion
  ],
},);
