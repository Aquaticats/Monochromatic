/**
 What rounds 5 and 11 read out of the plan's own placement data: the crate each module goes to, the crate each source
 folder goes to, and the libraries the lifts create.

 The data is a goal and never a status. It names the crates, the target folders and the source folders a finished split
 has, and no row of it says whether a file has moved, so a reading compares the tree with it and never reads an answer out
 of it.
 */
import { join, } from 'node:path';

import {
  type ReadingContext,
  PROGRAM_CRATE,
  PLACEMENT_DATA,
} from './the-crate-split-rounds-left-reading.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

/**
 The plan's placement maps, as the crate lookup every placement reading needs.
 */
export type CratePlacement = {
  /**
   Each placed module's crate, keyed by the module name the plan knows.
   */
  readonly byModule: ReadonlyMap<string, string>;
  /**
   Each source folder's one crate, where all of that folder's targets agree on it.
   */
  readonly byFolder: ReadonlyMap<string, string>;
  /**
   Every source folder the plan places, by its path under `src`.
   */
  readonly folders: readonly string[];
};

/**
 Whether a value the plan's file parsed to is an object a reading may look into.

 @param value - the value to ask about

 @returns true when the value is an object and not nothing

 @example
 ```ts
 const held = isAnObject(JSON.parse('{}'));
 ```
 */
function isAnObject(value: unknown,): value is object {
  if ((typeof value) !== 'object')
    return false;
  return value !== null;
}

/**
 The plan's data as an object, or nothing when the file does not hold one.

 @param context - repository root the data is read from

 @returns the one object the plan's data is

 @throws Error when the file cannot be read or holds no object

 @example
 ```ts
 const after = await afterTheReformatOf({ root: '/repo' });
 ```
 */
export async function afterTheReformatOf(context: ReadingContext,): Promise<object> {
  /**
   What the file's text parsed to, which is an object only where the plan wrote one.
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
  return after;
}

/**
 The one member of an object, when the object holds it and it is an object itself.

 @param holder - the object to read

 @param name - the member's name

 @returns the member, and nothing when the object holds no such member or it is no object

 @example
 ```ts
 const placements = memberOf({ holder: after, name: 'placements' });
 ```
 */
function memberOf({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): { readonly member?: object } {
  /**
   Whether the object holds a member of that name at all.
   */
  const held = Object.entries(holder,)
    .find(function named(entry) {
      return entry[0] === name;
    },);
  if (held === undefined)
    return {};
  /**
   The member's value, which a reading uses only when it is an object itself.
   */
  /**
   This member's value, which is one value of the entry the search found.
   */
  const value: unknown = held.at(1,);
  return isAnObject(value,) ? { member: value, } : {};
}

/**
 Each placed module's crate, as the plan's `placements` map spells them.

 @param after - the plan's `after_the_reformat` object

 @returns each module's crate, keyed by the module name

 @throws Error when the plan holds no placements map

 @example
 ```ts
 const byModule = moduleCratesOf(after);
 ```
 */
function moduleCratesOf(after: object,): ReadonlyMap<string, string> {
  /**
   The placements map, which is where each module's row stands.
   */
  const { member: placements, } = memberOf({
    holder: after,
    name: 'placements',
  },);
  if (placements === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no placements map`,);
  /**
   Each module's crate, filled row by row as the map is read.
   */
  const byModule = new Map<string, string>();
  for (const [module, row] of Object.entries(placements,)) {
    if (!Array.isArray(row))
      continue;
    /**
     The crate the row names first.
     */
    const [crate,] = row as readonly unknown[];
    if ((typeof crate) === 'string')
      byModule.set(
        module,
        crate,
      );
  }
  return byModule;
}

/**
 The crate each source folder's targets agree on, and the folders the plan places.

 @param after - the plan's `after_the_reformat` object

 @returns each folder's one crate where its targets agree, and every folder the plan places

 @throws Error when the plan holds no folder placement map

 @example
 ```ts
 const folders = folderCratesOf(after);
 ```
 */
function folderCratesOf(after: object,): {
  readonly byFolder: ReadonlyMap<string, string>;
  readonly folders: readonly string[];
} {
  /**
   The folder placement map, which is where each source folder's targets stand.
   */
  const { member: placement, } = memberOf({
    holder: after,
    name: 'folder_placement',
  },);
  if (placement === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no folder_placement map`,);
  /**
   Each folder's one crate where its targets agree, and the folders themselves.
   */
  const read = {
    byFolder: new Map<string, string>(),
    folders: [] as string[],
  };
  for (const [folder, targets] of Object.entries(placement,)) {
    read.folders
      .push(folder,);
    if (!Array.isArray(targets))
      continue;
    /**
     The crates this folder's targets name.
     */
    const crates = new Set<string>();
    for (const target of targets as readonly unknown[]) {
      if (!isAnObject(target,))
        continue;
      if (!('target' in target))
        continue;
      /**
       The target folder this row names, when it names one.
       */
      const named: unknown = target.target;
      if ((typeof named) !== 'string')
        continue;
      /**
       The first path segment of that target, which is its crate.
       */
      const [crate,] = named.split('/',);
      if (crate !== undefined)
        crates.add(crate,);
    }
    if (crates.size !== 1)
      continue;
    /**
     The one crate every target of this folder names.
     */
    const [only,] = [...crates,];
    if (only !== undefined)
      read.byFolder
        .set(
        folder,
        only,
        );
  }
  return read;
}

/**
 Read the plan's placement maps as the crate lookup the readings need.

 @param context - repository root the data is read from

 @returns each module's crate, each source folder's one crate, and the folders the plan places

 @throws Error when the data cannot be read or does not hold the maps the plan describes

 @example
 ```ts
 const placement = await cratePlacementOf({ root: '/repo' });
 ```
 */
export async function cratePlacementOf(context: ReadingContext,): Promise<CratePlacement> {
  /**
   The plan's own `after_the_reformat` object.
   */
  const after = await afterTheReformatOf(context,);
  /**
   The folder map and the folders it places.
   */
  const folders = folderCratesOf(after,);
  return {
    byModule: moduleCratesOf(after,),
    byFolder: folders.byFolder,
    folders: folders.folders,
  };
}

/**
 The crates the plan places files in, minus the program crate, which is every library the lifts create.

 @param context - repository root the data is read from

 @returns the library crate names, sorted

 @throws Error when the data holds no placements at all

 @example
 ```ts
 const libraries = await libraryCratesOf({ root: '/repo' });
 ```
 */
export async function libraryCratesOf(context: ReadingContext,): Promise<readonly string[]> {
  /**
   The plan's own `after_the_reformat` object.
   */
  const after = await afterTheReformatOf(context,);
  /**
   Every crate the plan's rows name, taken from each module's row.
   */
  const crates = new Set(moduleCratesOf(after,)
    .values(),);
  crates.delete(PROGRAM_CRATE,);
  return [...crates,].toSorted();
}
