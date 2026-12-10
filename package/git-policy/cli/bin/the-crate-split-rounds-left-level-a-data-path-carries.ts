/**
 The level the plan's data carries above a file's own folder, and the path one of its rows spells a standing file with.

 A row of the plan is the record of a move and is never rewritten after it: a decided row is keyed by the path a file came
 from, a source folder's one target is keyed by that folder's path, and both paths begin with the level the crate's sources
 stood under, which a later move takes out of the crate. A file that stands one level up, at `<folder>/<file>.rs` under the
 source root, is the file the key `<level>/<folder>/<file>.rs` names, and a reading that looks a key up as the tree spells
 the path finds nothing once the level is gone.

 The level's name is read out of the data and never typed here: it is the leading segment every path key of the data
 carries. Data that keys no path carries no level, and then every path is read exactly as the tree spells it, which is how a
 tree whose files still stand under the level reads as well.

 One key never names two standing files. Where the same path stands both under the level and one level up, the placing
 cannot say which of the two files a row places, so it refuses and names both paths rather than picking one
 (`the-crate-split-rounds-left-placements.ts` asks that refusal of the tree it is handed).
 */
import type { PlacementData, } from './the-crate-split-rounds-left-data-shapes.ts';
import type { ModulesStandingInFolders, } from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';

/**
 The level's name for data that carries none, and for a path that begins with nothing above it.
 */
const NO_LEVEL = '';

/**
 The separator a path under the source root is written with.
 */
const SEPARATOR = '/';

/**
 The level every path key of the plan's data carries, read from the data itself.

 The keys read are the decided rows' paths and the source folders' targets, which are the two places the data names a
 path: a planning row is keyed by a module's name and carries none. Keys that disagree, and data that names no path at all,
 answer the empty text, because then no key names a file one level up.

 @param data - the plan's placement data

 @returns the level's name, and the empty text when the data keys no path or its paths disagree on what stands above

 @example
 ```ts
 const level = levelOfDataPaths({ data });
 ```
 */
export function levelOfDataPaths({ data, }: {
  readonly data: PlacementData;
},): string {
  /**
   The segment each path key of the data begins with.
   */
  const segments = new Set<string>();
  for (const path of data.decided
    .keys()) {
    segments.add(firstSegmentOf({ path, },),);
  }
  for (const folder of data.folderTargets
    .keys()) {
    segments.add(firstSegmentOf({ path: folder, },),);
  }
  if (segments.size !== 1)
    return NO_LEVEL;
  /**
   The one segment every path key begins with, which is the level's name.
   */
  const [level,] = [...segments,];
  return level ?? NO_LEVEL;
}

/**
 The first segment of a path written with forward slashes.

 @param path - the path to read

 @returns its first segment, and the empty text for a path that begins with a separator

 @example
 ```ts
 const first = firstSegmentOf({ path: 'native/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs' });
 ```
 */
function firstSegmentOf({ path, }: {
  readonly path: string;
},): string {
  return path.split(SEPARATOR,)
    .at(0,)
    ?? NO_LEVEL;
}

/**
 The path a key of the plan's data spells a standing file or folder with.

 A path that already begins with the level is spelled as the tree spells it, and a path one level up under the source root
 is spelled with the level in front of it: the file `waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs` is the key
 `native/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs`.

 @param pathUnderSource - the file's or the folder's path under the crate's `src` folder, with forward slashes

 @param level - the level the data's paths carry, and the empty text for data that carries none

 @returns the path a key of the data spells that file or folder with

 @example
 ```ts
 const key = keyOfStandingPath({ pathUnderSource: 'waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs', level: 'native' });
 ```
 */
export function keyOfStandingPath({
  pathUnderSource,
  level,
}: {
  readonly pathUnderSource: string;
  readonly level: string;
},): string {
  if ((level === NO_LEVEL) || pathUnderSource.startsWith(`${level}${SEPARATOR}`,))
    return pathUnderSource;
  return `${level}${SEPARATOR}${pathUnderSource}`;
}

/**
 The level-bearing path that names the same file as a path standing one level up, when the tree holds that file too.

 One key of the data names two standing files then, and no placing of one file can say which of them a row places.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @param level - the level the data's paths carry

 @param paths - every file's path under the crate's `src` folder

 @returns the level-bearing path of the same file, and nothing when the tree holds that file once

 @example
 ```ts
 const twice = standingTwiceUnder({ pathUnderSource: 'waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs', level: 'native', paths });
 ```
 */
export function standingTwiceUnder({
  pathUnderSource,
  level,
  paths,
}: {
  readonly pathUnderSource: string;
  readonly level: string;
  readonly paths: ReadonlySet<string>;
},): { readonly underTheLevel?: string } {
  if ((level === NO_LEVEL) || pathUnderSource.startsWith(`${level}${SEPARATOR}`,))
    return {};
  /**
   The level-bearing path of the same file.
   */
  const underTheLevel = `${level}${SEPARATOR}${pathUnderSource}`;
  return paths.has(underTheLevel,) ? { underTheLevel, } : {};
}
