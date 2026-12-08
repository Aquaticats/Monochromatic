/**
 The plan's placement data, read once for the rounds that need it: the rows of the planning data, the folder each source
 folder becomes, and the rows the coordinating session decided under `layout-placement/decided/`.

 The data is a goal and never a status. It names the crate, the target folder and the file name a finished split has, and
 no row of it says whether a file has moved, so a reading compares the tree with it and never reads an answer out of it.

 `layout-placement/README.md` gives the order a file's placement is found in: a row of the planning data, then the split
 rule, then the rule of a source folder with one target, and last a row under `decided/`. The reading of that order is in
 `the-crate-split-rounds-left-placements.ts`.
 */
import { join, } from 'node:path';

import { decidedRowsOf, } from './the-crate-split-rounds-left-decided-rows.ts';
import {
  type PlacementData,
  type PlacementRow,
  isAnObject,
  memberOf,
  rowOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  PLACEMENT_DATA,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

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
 The folder the session's decision about the lifted libraries sits in, relative to the package.
 */
const LIFTED_LIBRARIES = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The texts one named member of an object holds, when the member is an array of strings.

 @param holder - the object to read

 @param name - the member's name

 @returns the texts the member holds, and an empty list when the object holds no such member or it is no array

 @example
 ```ts
 const lifted = textsIn({ holder: written, name: 'lifted, in the order of the lifts' });
 ```
 */
function textsIn({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): readonly string[] {
  /**
   The member's value, when the object holds one.
   */
  const { member, } = memberOf({
    holder,
    name,
  },);
  if (member === undefined)
    return [];
  /**
   The texts the member holds, one per element, read from the member's own values.
   */
  const texts: string[] = [];
  for (const value of Object.values(member,)) {
    if ((typeof value) !== 'string')
      continue;
    texts.push(value,);
  }
  return texts;
}

/**
 Read which libraries the plan lifts, in the order it lifts them, and which crate names fold into the program.

 @param context - repository root the decision is read from

 @returns the lifted libraries in their order, and the folded crate names

 @throws Error when the decision cannot be read or does not hold its two lists

 @example
 ```ts
 const lists = await liftedLibrariesOf({ root: '/repo' });
 ```
 */
export async function liftedLibrariesOf(context: ReadingContext,): Promise<{
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
}> {
  /**
   What the decision's file parsed to.
   */
  const parsed: unknown = JSON.parse(await readText({ path: join(
    context.root,
    LIFTED_LIBRARIES,
  ), },),);
  if (!isAnObject(parsed,))
    throw new Error(`${LIFTED_LIBRARIES} holds no object`,);
  return {
    lifted: textsIn({
      holder: parsed,
      name: 'lifted, in the order of the lifts',
    },),
    folded: textsIn({
      holder: parsed,
      name: 'folded into the program',
    },),
  };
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
  return {
    placements: rowsIn({
      holder: after,
      name: 'placements',
    },),
    folderTargets: folderTargetsIn(after,),
    decided: await decidedRowsOf(context,),
    ...await liftedLibrariesOf(context,),
  };
}
