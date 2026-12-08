/**
 The plan's placement data, read once for the rounds that need it: the rows of the planning data, the folder each source
 folder becomes, the rows the coordinating session decided under `layout-placement/decided/`, and the roots of the crate's
 test targets, which the program's own manifest names.

 The data is a goal and never a status. It names the crate, the target folder and the file name a finished split has, and
 no row of it says whether a file has moved, so a reading compares the tree with it and never reads an answer out of it.

 `layout-placement/README.md` gives the order a file's placement is found in: a row of the planning data, then the split
 rule, then the rule of a source folder with one target, and last a row under `decided/`. The reading of that order is in
 `the-crate-split-rounds-left-placements.ts`.

 The two parts of the goal a reading of a path needs beside a row are read by modules of their own, which this file
 joins into the one answer the rounds share: the shelf each target folder stands under after the move, read from the file
 the project decides it in (`the-crate-split-rounds-left-where-each-target-folder-stands.ts`), and the decision about
 which libraries the split lifts (`the-crate-split-rounds-left-lifted-libraries.ts`).

 The shelf is read from the project's own file and from nowhere else. The older group map
 `after_adopted_crates.program_groups` of the planning data names a group for some program folders and for no library,
 spells no crate name as a folder, and gives no interim place to a folder of a folded library, so a tree the tool that
 moves folders has moved by the newer file cannot be read as done by it. That map still stands in the planning data as
 the record of the move the project made, and no reading of this command asks it anything.
 */
import { join, } from 'node:path';

import { decidedRowsOf, } from './the-crate-split-rounds-left-decided-rows.ts';
import {
  type PlacementData,
  type PlacementRow,
  type WhereEachTargetFolderStands,
  isAnObject,
  memberOf,
  rowOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { liftedLibrariesIn, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import { testTargetsOf, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import { whereEachTargetFolderStandsOf, } from './the-crate-split-rounds-left-where-each-target-folder-stands.ts';
import {
  PLACEMENT_DATA,
  PROGRAM_MANIFEST,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  exists,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

/**
 One map of the plan's data, read into the rows it holds.

 @param holder - the object a map is written under

 @param name - the map's own name, which a refusal prints

 @returns every row of the map, keyed the way the map keys them

 @throws Error when the plan holds no such map

 @example
 ```ts
 const placements = rowsIn({ holder: after, name: 'placements' });
 ```
 */
function rowsIn({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): ReadonlyMap<string, PlacementRow> {
  /**
   The map itself.
   */
  const { member, } = memberOf({
    holder,
    name,
  },);
  if (member === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no ${name} map`,);
  /**
   Each row of the map, by its own key, with a row this reading cannot read left out.
   */
  const rows = new Map<string, PlacementRow>();
  for (const [key, value] of Object.entries(member,)) {
    /**
     This row as a reading uses it.
     */
    const { row: placed, } = rowOf(value,);
    if (placed !== undefined)
      rows.set(
        key,
        placed,
      );
  }
  return rows;
}

/**
 Each source folder's targets, as the planning data writes them.

 @param holder - the plan's `after_the_reformat` object

 @returns the targets of every source folder, keyed by its path under `src`

 @throws Error when the plan holds no folder placement map

 @example
 ```ts
 const targets = folderTargetsIn(after);
 ```
 */
function folderTargetsIn(holder: object,): ReadonlyMap<string, readonly string[]> {
  /**
   The folder placement map.
   */
  const { member, } = memberOf({
    holder,
    name: 'folder_placement',
  },);
  if (member === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no folder_placement map`,);
  /**
   Each folder's targets, which are written `crate/folder` one by one.
   */
  const targets = new Map<string, readonly string[]>();
  for (const [folder, written] of Object.entries(member,)) {
    if (!Array.isArray(written))
      continue;
    /**
     The target of each row this folder holds.
     */
    const named: string[] = [];
    for (const row of written as readonly unknown[]) {
      if (!isAnObject(row,))
        continue;
      if (!('target' in row))
        continue;
      /**
       The target folder this row names, when it names one.
       */
      const target: unknown = row.target;
      if ((typeof target) === 'string')
        named.push(target,);
    }
    targets.set(
      folder,
      named,
    );
  }
  return targets;
}

/**
 The roots of the crate's test targets, as their paths under `src/`, and none when the tree holds no program manifest.

 A reading is handed the repository root, and a fixture tree of a reading's own holds the placement data it needs and no
 manifest of the program: such a tree has no test target either, so the reading goes on without one rather than refusing the
 whole tree.

 @param context - repository root whose program manifest is read

 @returns the path under `src/` of each test target's root, and no path when the tree holds no manifest

 @example
 ```ts
 const targets = await testTargetsIn({ root: '/repo' });
 ```
 */
async function testTargetsIn(context: ReadingContext,): Promise<ReadonlySet<string>> {
  /**
   Whether the program's manifest stands in that tree.
   */
  const stands: boolean = await exists({ path: join(
    context.root,
    PROGRAM_MANIFEST,
  ), },);
  if (!stands) return new Set();
  return testTargetsOf({ root: context.root, },);
}

/**
 Read the plan's placement data and the decided rows as the maps a reading of one file needs.

 @param context - repository root the data is read from

 @returns the planning rows, the folder targets and the decided rows

 @throws Error when the data cannot be read or does not hold the maps the plan describes

 @example
 ```ts
 const data = await placementDataOf({ root: '/repo' });
 ```
 */
export async function placementDataOf(context: ReadingContext,): Promise<PlacementData> {
  /**
   What the planning file's text parsed to.
   */
  const parsed: unknown = JSON.parse(await readText({ path: join(
    context.root,
    PLACEMENT_DATA,
  ), },),);
  if (!isAnObject(parsed,))
    throw new Error(`${PLACEMENT_DATA} holds no object`,);
  if (!('after_the_reformat' in parsed))
    throw new Error(`${PLACEMENT_DATA} holds no after_the_reformat object`,);
  /**
   The map of placements and source folders the plan writes under that name.
   */
  const after = parsed.after_the_reformat;
  if (!isAnObject(after,))
    throw new Error(`${PLACEMENT_DATA} holds no after_the_reformat object`,);
  /**
   Where each target folder stands after the move, and the refusal when the file that names it could not be read.
   */
  const stands: {
    readonly stands?: WhereEachTargetFolderStands;
    readonly problem?: string
  } = await whereEachTargetFolderStandsOf(context,);
  return {
    placements: rowsIn({
      holder: after,
      name: 'placements',
    },),
    folderTargets: folderTargetsIn(after,),
    ...(stands.stands === undefined ? {} : { stands: stands.stands, }),
    ...(stands.problem === undefined ? {} : { standsProblem: stands.problem, }),
    decided: await decidedRowsOf(context,),
    testTargets: await testTargetsIn(context,),
    ...await liftedLibrariesIn(context,),
  };
}
