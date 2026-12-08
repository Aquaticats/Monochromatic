/**
 The plan's placement data, read once for the rounds that need it: the rows of the planning data, the folder each source
 folder becomes, and the rows the coordinating session decided under `layout-placement/decided/`.

 The data is a goal and never a status. It names the crate, the target folder and the file name a finished split has, and
 no row of it says whether a file has moved, so a reading compares the tree with it and never reads an answer out of it.

 `layout-placement/README.md` gives the order a file's placement is found in: a row of the planning data, then the split
 rule, then the rule of a source folder with one target, and last a row under `decided/`. The reading of that order is in
 `the-crate-split-rounds-left-placements.ts`.

 The data's group map is read here too: the program's folders stand in groups one level deep, or directly under `src/`
 when the program has one folder there, and a reading of a path needs the group a folder stands under. A folder the map
 does not name has no group the data gives it, and no reading invents one.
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
 The group each target folder of the program stands under, and the empty text for a folder that stands directly under
 the program's `src`.

 The plan's own sentence is "One level of groups": the program's folders sit in group folders one level deep, and a
 folder that needs no group folder sits directly under `src` by its own name
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "One level of groups in the program"). The map is written
 under `after_adopted_crates.program_groups`, keyed by the entry's working name, and an entry's own name may differ from
 the folder it becomes, so the entry's value is what a folder stands under.

 @param parsed - the plan's whole data, as its file parsed to

 @returns the group folder or the empty text for each folder the data names, and no entry for a folder it does not name

 @example
 ```ts
 const groups = groupsIn({ holder: parsed });
 ```
 */
function groupsIn({ holder, }: {
  readonly holder: object;
},): ReadonlyMap<string, string> {
  /**
   The group each folder stands under, as the data names it.
   */
  const groups = new Map<string, string>();
  /**
   The plan's section about the crates adopted before the reformat, when it holds one.
   */
  const { member: adopted, } = memberOf({
    holder,
    name: 'after_adopted_crates',
  },);
  if (adopted === undefined)
    return groups;
  /**
   The group map itself, when the plan holds one.
   */
  const { member: programGroups, } = memberOf({
    holder: adopted,
    name: 'program_groups',
  },);
  if (programGroups === undefined)
    return groups;
  /**
   The folder each entry's working name becomes, which the group's own folder is read from.
   */
  const entries = new Map<string, string>();
  /**
   The entries map, whose values are the folder names.
   */
  const { member: writtenEntries, } = memberOf({
    holder: programGroups,
    name: 'entries',
  },);
  if (writtenEntries !== undefined) {
    for (const [name, value] of Object.entries(writtenEntries,)) {
      if ((typeof value) === 'string')
        entries.set(
          name,
          value,
        );
    }
  }
  /**
   The groups and the folders each holds.
   */
  const { member: writtenGroups, } = memberOf({
    holder: programGroups,
    name: 'groups',
  },);
  if (writtenGroups !== undefined) {
    for (const [group, children] of Object.entries(writtenGroups,)) {
      if (!Array.isArray(children,))
        continue;
      /**
       The child folders the group holds, as the data writes them.
       */
      const folders = children.filter(function isAFolder(child): child is string {
        return (typeof child) === 'string';
      },);
      if (folders.length === 0)
        continue;
      if (folders.length === 1) {
        groups.set(
          folders[0]!,
          '',
        );
        continue;
      }
      /**
       The folder the group's own entry becomes.
       */
      const folder = entries.get(group,)
        ?? group;
      for (const child of folders)
        groups.set(
          child,
          folder,
        );
    }
  }
  for (const folder of entries.values()) {
    if (!groups.has(folder,))
      groups.set(
        folder,
        '',
      );
  }
  return groups;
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
 What the decision about the lifted libraries answers: the two lists, and why the reading could take no list from the
 file when it could not.

 A refusal is an answer here rather than a thrown error, because the rounds that read this decision say in their own line
 why they read not done, and a thrown error would leave the command's line saying only that a predicate threw.
 */
export type LiftedLibrariesReading = {
  /**
   The libraries that become packages of their own, in the order the plan lifts them.
   */
  readonly lifted: readonly string[];
  /**
   The crate names whose files fold into the program.
   */
  readonly folded: readonly string[];
  /**
   Why no list of lifted libraries could be read, absent when one was.
   */
  readonly problem?: string;
};

/**
 Read which libraries the plan lifts, in the order it lifts them, and which crate names fold into the program.

 @param context - repository root the decision is read from

 @returns the lifted libraries in their order, the folded crate names, and the refusal when no list could be read

 @example
 ```ts
 const lists = await liftedLibrariesReadingOf({ root: '/repo' });
 ```
 */
export async function liftedLibrariesReadingOf(context: ReadingContext,): Promise<LiftedLibrariesReading> {
  /**
   The decision's own path, which every refusal names.
   */
  const document = join(
    context.root,
    LIFTED_LIBRARIES,
  );
  if (!await exists({ path: document, },)) {
    return {
      lifted: [],
      folded: [],
      problem: `no list of lifted libraries stands at ${LIFTED_LIBRARIES}`,
    };
  }
  /**
   The decision's text.
   */
  const written = await readText({ path: document, },);
  try {
    /**
     What the decision's file parsed to.
     */
    const parsed: unknown = JSON.parse(written,);
    if (!isAnObject(parsed,)) {
      return {
        lifted: [],
        folded: [],
        problem: `${LIFTED_LIBRARIES} is not a JSON object`,
      };
    }
    /**
     The two lists the decision holds.
     */
    const lists = {
      lifted: textsIn({
        holder: parsed,
        name: 'lifted, in the order of the lifts',
      },),
      folded: textsIn({
        holder: parsed,
        name: 'folded into the program',
      },),
    };
    if (lists.lifted.length === 0)
      return {
        ...lists,
        problem: `${LIFTED_LIBRARIES} names no lifted library`,
      };
    return lists;
  }
  catch (error) {
    return {
      lifted: [],
      folded: [],
      problem: `${LIFTED_LIBRARIES} is not valid JSON: ${Error.isError(error,) ? error.message : String(error)}`,
    };
  }
}

/**
 Read which libraries the plan lifts, and refuse when the decision holds no list to read.

 @param context - repository root the decision is read from

 @returns the lifted libraries in their order, and the folded crate names

 @throws Error when the decision cannot be read or does not hold a lifted library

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
   What the decision answered, which a refusal ends the reading with.
   */
  const reading = await liftedLibrariesReadingOf(context,);
  if (reading.problem !== undefined)
    throw new Error(reading.problem,);
  return {
    lifted: reading.lifted,
    folded: reading.folded,
  };
}

/**
 The lists of lifted libraries as a placement reading carries them, which a round that needs the order refuses on.

 A round that reads only a file's place, as round 7 does, reads the order and needs none of it: the whole command is red
 while the list cannot be read, and that round's own line says why it is not done when its reading is taken.

 @param context - repository root the decision is read from

 @returns the two lists, and why no list could be read when none could

 @example
 ```ts
 const lists = await liftedLibrariesIn({ root: '/repo' });
 ```
 */
async function liftedLibrariesIn(context: ReadingContext,): Promise<{
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
  readonly liftedLibrariesProblem?: string;
}> {
  /**
   What the decision answered.
   */
  const reading = await liftedLibrariesReadingOf(context,);
  return reading.problem === undefined
    ? {
      lifted: reading.lifted,
      folded: reading.folded,
    }
    : {
      lifted: reading.lifted,
      folded: reading.folded,
      liftedLibrariesProblem: reading.problem,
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
    groups: groupsIn({ holder: parsed, },),
    decided: await decidedRowsOf(context,),
    ...await liftedLibrariesIn(context,),
  };
}
