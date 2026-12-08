/**
 Round 7 of the crate split, read out of the plan's placement data and out of where each file stands.

 Step 7 moves every release file of the crate into the folder its placement names, and the plan's own rule is that no
 file is left standing where it was. So the reading takes every release file of the crate, resolves its placement in the
 order `layout-placement/README.md` gives (through `the-crate-split-rounds-left-placements.ts`, the one place rounds 5 and
 7 both read), and asks two things of it: that the folder holding it is the folder its placement names, and that the crate
 it stands in is the crate its placement names.

 Two kinds of file are left out, and both are the plan's decision rather than a gap this reading fills: an old folder
 `mod.rs`, which is replaced by a new index file rather than moved, and a sidecar, which follows its subject and has no row
 of its own. The line prints how many of each it left out, so a reader sees what the count does not cover.

 A file none of the four sources places cannot be shown to stand at its placement, so it stands elsewhere for this
 reading: the line names those separately from the files whose placement it read and which are somewhere else.
 */
import { join, } from 'node:path';

import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { placementsIn, } from './the-crate-split-rounds-left-placements.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type CrateSources,
  PACKAGE_FOLDER,
  PROGRAM_CRATE,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 The crate a file stands in, read from its path under the crate's `src` folder.

 A library's files stand under a folder named for the library; every other path under `src` is the program's.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @param crates - every crate the plan names

 @returns the crate the path puts the file in

 @example
 ```ts
 const crate = crateOfPath({ pathUnderSource: 'parallel-work-within-a-budget/running_jobs/shared.rs', crates: ['cli', 'parallel-work-within-a-budget'] });
 ```
 */
export function crateOfPath({
  pathUnderSource,
  crates,
}: {
  readonly pathUnderSource: string;
  readonly crates: readonly string[];
},): string {
  /**
   The first folder the file stands under, which is a crate's own folder where it names one.
   */
  const [first,] = pathUnderSource.split('/',);
  if ((first !== undefined) && crates.includes(first,)
    && (first !== PROGRAM_CRATE))
    return first;
  return PROGRAM_CRATE;
}

/**
 Round 7, `refactor/git-policy-cli-split-group-into-folders`: step 7's move into the target folders.

 @param root - repository root the data and the sources are read from

 @param sources - every file of the crate's sources, read once for every predicate

 @returns the reading, done when every release file stands in the folder and crate its placement names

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
  const placements = placementsIn(data,);
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   What the reading found: the files it placed, those standing elsewhere, those it could not place, and the two kinds it
   left out.
   */
  const found = {
    read: 0,
    everywhere: [] as string[],
    unplaced: [] as string[],
    indexFiles: 0,
    sidecars: 0,
  };
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    if (under.endsWith('/mod.rs',) || (under === 'mod.rs')) {
      found.indexFiles += 1;
      continue;
    }
    if (under.endsWith('_tests.rs',)) {
      found.sidecars += 1;
      continue;
    }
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
    /**
     The folder holding this file, which is the last segment of its path under `src`: a file of the program may stand in a
     group's folder above its own, and a library's file stands under the library's folder.
     */
    const folder = under.split('/',)
      .at(-2,)
      ?? '';
    /**
     Whether the folder and the crate this file stands in are the two its placement names.
     */
    const inPlace = (folder === row.folder)
      && (crateOfPath({
        pathUnderSource: under,
        crates: placements.crates,
      },) === row.crate);
    if (!inPlace)
      found.everywhere
        .push(under,);
  }
  /**
   What the reason says about the files the reading left out, which a reader needs beside the count.
   */
  const leftOut = `${String(found.indexFiles,)} old index files and ${String(found.sidecars,)} sidecars are left out, `
    + 'the plan replacing the first and the second following its subject';
  return {
    number: 7,
    round: 'split-group-into-folders',
    done: (found.read > 0)
      && (found.unplaced
        .length
        === 0)
      && (found.everywhere
        .length
        === 0),
    read: {
      count: found.read,
      noun: 'files',
    },
    reason: found.read === 0
      ? `no release file stands under ${join(
        PACKAGE_FOLDER,
        'src',
      )}`
      : found.unplaced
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
            .length,)} of ${String(found.read,)} release files stand at another path than `
            + `their placement: ${firstFew(found.everywhere,)}; ${leftOut}`
          : `every one of the ${String(found.read,)} release files stands in the folder and crate its placement names; ${
             leftOut}`,
  };
}
