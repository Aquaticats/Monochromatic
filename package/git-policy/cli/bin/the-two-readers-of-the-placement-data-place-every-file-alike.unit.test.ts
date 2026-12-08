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
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type {
  PlacementData,
  PlacementRow,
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
} from './the-crate-split-rounds-left-placements.ts';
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
  ],
},);
