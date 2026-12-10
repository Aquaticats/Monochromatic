/**
 The order `layout-placement/README.md` gives a file's placement in: a row of the planning data, then the split rule, then
 the rule of a source folder with one target, and last a row the coordinating session decided.

 One reading of that order serves every file, so no round carries a copy of it.

 A row is the record of a move and is never rewritten after it: a planning row is keyed by the module a file came from and
 names the folder and the file name it goes to, and a decided row is keyed by the path a file came from and names the same
 two. So a file stands at either end of a row, and a file that stands where a row sends a file is placed by that row as
 surely as one whose own name is the row's key. Reading only the key leaves every file the move already renamed unplaced,
 which is what the twenty-eight release files of 2026-12-07 were.

 A key that names a path is read one level up as well as at the tree's own path: a decided row and a source folder's one
 target both spell the file they name with the level the crate's sources stood under when the row was written, and that
 level leaves the crate later. Which level it is, and how the key spelling a file one level up is built, is
 `the-crate-split-rounds-left-level-a-data-path-carries.ts`; the split rule needs neither, because both of its readings of
 a folder ask the folder's own name.
 */
import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  keyOfStandingPath,
  levelOfDataPaths,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  folderOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';

/**
 The rule of the plan's data a file's placement came from, named so a line or a report can say which one answered.

 The split rule names the module it joined, because the same target folder can be joined by two modules of one folder.
 */
export type RowRule =
  | 'the planning row of its module'
  | 'the planning row whose file stands where this one stands'
  | `the split rule, joining ${string}`
  | 'the one target of its source folder'
  | 'the decided row at its path'
  | 'the decided row whose file stands where this one stands'
  | 'the one target of the folder the move already wrote, where the file stands';

/**
 The rows of the plan's data read one way each file can stand at them, so one file's placement is a lookup rather than a
 walk of every row of the plan.

 A planning row's key is the module a file came from, and its row names the folder and the file name it goes to; a decided
 row's key is the path a file came from, and its row names the same two. Two files of the tree can stand at one row's
 destination only where the data sends two rows to one path, which `the-crate-split-rounds-left-placement-faults.ts`
 counts.
 */
export type PlacementIndex = {
  /**
   Each planning row whose file stands in a folder under a file name, keyed by `<folder>/<file>`.
   */
  readonly plannedAt: ReadonlyMap<string, PlacementRow>;
  /**
   Each decided row whose file stands in a folder under a file name, keyed by `<folder>/<file>`.
   */
  readonly decidedAt: ReadonlyMap<string, PlacementRow>;
  /**
   Each planning row's key, by the target folder its row names: the modules the plan places in that folder.
   */
  readonly plannedInFolder: ReadonlyMap<string, readonly string[]>;
  /**
   The row of each source folder the data places whole, keyed by the folder its one target stands in: a file standing in
   that folder was written there by the move, and the folder it stands in is the one its source folder's one target names.
   A source folder the data sends to several target folders has no row here, because no one folder then stands for it.
   */
  readonly wholeFolderAt: ReadonlyMap<string, PlacementRow>;
  /**
   The level every path key of the data carries above a file's own folder, and the empty text for data that carries none:
   a key spells a file standing one level up with that level in front of its path.
   */
  readonly level: string;
};

/**
 The own name of a folder, which a row names and which a file's path holds below the group above it.

 @param folder - the row's target folder, or the folder path a file stands in

 @returns the last segment of that path

 @example
 ```ts
 const name = folderNameOf('running_every_check_in_order/running_policies_and_settling_their_corrections');
 ```
 */
export function folderNameOf(folder: string,): string {
  return folder.split('/',)
    .at(-1,)
    ?? '';
}

/**
 The key a row's destination is found by, and the key a file's own place is looked up with.

 A row names a folder's own name and a file's name, and a file stands at `<group>/<folder>/<file>.rs` in the program or
 `<crate>/<folder>/<file>.rs` in a library, so the key is the folder's own name and the file's name and never the group
 above them.

 @param folder - the row's target folder, or the folder path a file stands in

 @param file - the row's file name, or a file's own name without the Rust ending

 @returns `<the folder's own name>/<file>`

 @example
 ```ts
 const key = standingKeyOf({ folder: 'running_policies', file: 'events_of_a_policy_pass' });
 ```
 */
export function standingKeyOf({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
},): string {
  return `${folderNameOf(folder,)}/${file}`;
}

/**
 The place a file's own path gives, in the two segments a row's destination is written as.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns the folder it stands in and its name without the Rust ending

 @example
 ```ts
 const place = placeOf({ pathUnderSource: 'native/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs' });
 ```
 */
export function placeOf({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): {
  readonly folder: string;
  readonly file: string;
} {
  /**
   The file's name without its Rust ending, which is the module name for every file but an old folder index.
   */
  const name = pathUnderSource.split('/',)
    .at(-1,)
    ?? '';
  return {
    folder: folderOf({ pathUnderSource, },),
    file: name.endsWith('.rs',) ? name.slice(
      0,
      -'.rs'.length,
    ) : name,
  };
}

/**
 The rows of the plan's data, read once into the index every file's placement is looked up in.

 @param data - the plan's placement data

 @returns the planning rows and the decided rows by the place a file stands at, and the planning rows by their folder

 @example
 ```ts
 const index = placementIndexIn(data);
 ```
 */
export function placementIndexIn(data: PlacementData,): PlacementIndex {
  /**
   The places two rows name, which no reading of one file's place can answer.
   */
  const doubled = new Set<string>();
  /**
   Each planning row, by the place its file stands at.
   */
  const plannedAt = new Map<string, PlacementRow>();
  /**
   Each planning row's key, by the own name of the target folder it names: a folder may stand under a group, and a row
   names the folder and never the group above it.
   */
  const plannedInFolder = new Map<string, string[]>();
  for (const [key, row] of data.placements) {
    /**
     The place this row's file stands at.
     */
    const at = standingKeyOf({
      folder: row.folder,
      file: row.file,
    },);
    hold({
      at,
      row,
      held: plannedAt,
      doubled,
    },);
    /**
     The keys already read of this row's folder, by the folder's own name.
     */
    const inFolder = plannedInFolder.get(folderNameOf(row.folder,),)
      ?? [];
    inFolder.push(key,);
    plannedInFolder.set(
      folderNameOf(row.folder,),
      inFolder,
    );
  }
  /**
   Each decided row, by the place its file stands at.
   */
  const decidedAt = new Map<string, PlacementRow>();
  for (const row of data.decided.values()) {
    hold({
      at: standingKeyOf({
        folder: row.folder,
        file: row.file,
      },),
      row,
      held: decidedAt,
      doubled,
    },);
  }
  return {
    plannedAt,
    decidedAt,
    plannedInFolder,
    wholeFolderAt: wholeFolderAtOf({ data, },),
    level: levelOfDataPaths({ data, },),
  };
}

/**
 The folder each source folder the data places whole puts its files in, by that folder's path under `src`.

 A source folder the data gives one target sends every file of it to that one folder, so a file standing in that folder
 is a file the move already wrote there: the folder's own path is the whole of what the data says about it. A source
 folder the data sends to several target folders stands for no one folder, and a target the file that names each shelf
 holds no row for has no path a reading can compare, so neither is held here.

 @param data - the plan's placement data, and where each of its target folders stands after the move

 @returns each whole folder's row, keyed by the folder's path under the crate's `src` folder, and no row at all when the
 file that names each shelf could not be read

 @example
 ```ts
 const folders = wholeFolderAtOf({ data });
 ```
 */
function wholeFolderAtOf({ data, }: {
  readonly data: PlacementData;
},): ReadonlyMap<string, PlacementRow> {
  /**
   The folders found, by their paths under the crate's `src` folder.
   */
  const found = new Map<string, PlacementRow>();
  /**
   Where every target folder stands after the move, and nothing when the file that names each shelf could not be read.
   */
  const stands = data.stands;
  if (stands === undefined) return found;
  for (const targets of data.folderTargets.values()) {
    if (targets.length !== 1) continue;
    /**
     The one target this source folder's files stand in, written `crate/folder`.
     */
    const target = targets[0];
    if (target === undefined) continue;
    /**
     Where the crate and the folder meet, which a target written `crate/folder` puts at its first slash.
     */
    const slash = target.indexOf('/',);
    if (slash <= 0) continue;
    /**
     The row the target names, whose file name is each file's own.
     */
    const row: PlacementRow = {
      crate: target.slice(
        0,
        slash,
      ),
      folder: target.slice(slash + 1,),
      file: '',
    };
    /**
     The folder's path under `src`, which the file that names each shelf gives it.
     */
    const path: string | undefined = targetFolderUnderSource({
      row,
      stands,
    },);
    if ((path === undefined) || (path === '')) continue;
    if (!found.has(path,)) found.set(path, row,);
  }
  return found;
}

/**
 The folder one row's target stands in, as a path under the crate's `src` folder.

 A folder of the program stands under its shelf, a one-folder entry stands under its own name, and a lifted library's
 folder stands under the folder its crate name is spelled as, though the group file's own row gives it its own name.

 @param row - the row whose target folder is read

 @param stands - where each target folder stands after the move

 @returns the folder's path under `src`, and nothing when the file that names its shelf holds no row for it

 @example
 ```ts
 const path = targetFolderUnderSource({ row: { crate: 'cli', folder: 'reading_a_command', file: '' }, stands });
 ```
 */
function targetFolderUnderSource({ row, stands, }: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
},): string | undefined {
  /**
   Where the row's target folder stands inside its crate.
   */
  const standing = stands.standingOf(row,);
  if (standing.missing !== undefined) return undefined;
  /**
   The folder the crate name is spelled as, when the split lifts that crate, and nothing for the program.
   */
  const spelled: string | undefined = [...stands.crateOfSpelledFolder,].find(function namesTheCrate([, crate]): boolean {
    return crate === row.crate;
  },)?.[0];
  if (spelled === undefined) return standing.folder;
  return standing.folder === '' ? spelled : `${spelled}/${standing.folder}`;
}

/**
 Hold one row at the place its file stands at, and forget a place two rows name.

 @param held - the rows held so far, by the place their file stands at

 @param at - the place this row's file stands at

 @param row - the row to hold

 @param doubled - the places two rows have named, which a reading of one file cannot answer
 */
function hold({
  at,
  row,
  held,
  doubled,
}: {
  readonly at: string;
  readonly row: PlacementRow;
  readonly held: Map<string, PlacementRow>;
  readonly doubled: Set<string>;
},): void {
  if (doubled.has(at,))
    return;
  if (!held.has(at,)) {
    held.set(
      at,
      row,
    );
    return;
  }
  held.delete(at,);
  doubled.add(at,);
}

/**
 The placed module one module splits from: the module the plan places in the file's own source folder whose name is the
 longest start of the new module's name that ends on an underscore.

 A module the plan places stands in the file's own source folder when it stands there under the name the tree gives it, or
 when its row sends a file to that folder, which is where it stands once the move has renamed it. The second reading is
 what places a file split from a module the plan's folder move renamed: on 2026-12-07 `policy_events_kinds.rs` stands
 beside `events_of_a_policy_pass.rs`, whose row is keyed `policy_events`.

 A reading that is told nothing of the tree takes every module the plan knows, which is the reading of a file whose folder
 is unknown to it: `the-crate-split-rounds-left-placements.ts` says what a caller owes it.

 @param data - the plan's placement data

 @param index - the rows of that data, read once

 @param module - the module to place

 @param folder - the source folder the module stands in

 @param standing - the modules that stand in that folder, and nothing when the reading is told no tree

 @returns the placed module it splits from and that module's row, and nothing when no placed module is such a start

 @example
 ```ts
 const from = splitFrom({ data, index, module: 'candidate_store_lifecycle', folder: 'native/candidate', standing });
 ```
 */
function splitFrom({
  data,
  index,
  module,
  folder,
  standing,
}: {
  readonly data: PlacementData;
  readonly index: PlacementIndex;
  readonly module: string;
  readonly folder: string;
  readonly standing: readonly string[] | undefined;
},): {
  readonly name?: string;
  readonly row?: PlacementRow;
} {
  /**
   The modules this rule may join: the ones standing in the file's own folder as the tree names them, the ones the plan
   places in it, and every module the plan knows when the reading is told no tree.
   */
  const names = standing === undefined
    ? [...data.placements.keys(),]
    : [
      ...standing,
      ...index.plannedInFolder.get(folderNameOf(folder,),)
        ?? [],
    ];
  /**
   The longest of them whose name is a start of this module's, ending on an underscore.
   */
  const longest = { name: '', };
  for (const placed of names) {
    if (placed.length >= module.length)
      continue;
    if (!module.startsWith(`${placed}_`,))
      continue;
    if (!data.placements.has(placed,))
      continue;
    if (placed.length
      > longest.name
        .length)
      longest.name = placed;
  }
  if (longest.name === '')
    return {};
  /**
   The module it joined and that module's row.
   */
  const row = data.placements.get(longest.name,);
  return row === undefined ? {} : {
    name: longest.name,
    row,
  };
}

/**
 The one target of a source folder, when every target that folder holds names one crate.

 @param data - the plan's placement data

 @param folder - the folder's path under the crate's `src` folder

 @param level - the level the data's paths carry above the source root

 @returns the folder a file of that source folder goes to, and nothing when the folder is unknown or its targets disagree

 @example
 ```ts
 const target = oneTargetOf({ data, folder: 'lock', level: 'native' });
 ```
 */
function oneTargetOf({
  data,
  folder,
  level,
}: {
  readonly data: PlacementData;
  readonly folder: string;
  readonly level: string;
},): { readonly row?: PlacementRow } {
  /**
   The targets this folder holds, each written `crate/folder`, keyed by the path the data spells the folder with.
   */
  const targets = data.folderTargets
    .get(keyOfStandingPath({
      pathUnderSource: folder,
      level,
    },),);
  if ((targets === undefined) || (targets.length === 0))
    return {};
  /**
   The crates those targets name.
   */
  const crates = new Set<string>();
  for (const target of targets) {
    /**
     The crate a target names first, which is its crate.
     */
    const [crate,] = target.split('/',);
    if (crate !== undefined)
      crates.add(crate,);
  }
  if (crates.size !== 1)
    return {};
  /**
   The one crate every target of this folder names.
   */
  const [crate,] = [...crates,];
  /**
   The one folder those targets name, when they name one folder.
   */
  const folders = new Set<string>();
  for (const target of targets) {
    /**
     The folder a target names second, which is its target folder.
     */
    const [, into,] = target.split('/',);
    folders.add(into ?? '',);
  }
  if ((crate === undefined) || (folders.size !== 1))
    return {};
  /**
   The folder every target of this source folder names.
   */
  const [into,] = [...folders,];
  return {
    row: {
      crate,
      folder: into ?? '',
      file: '',
    },
  };
}

/**
 Read one file's placement in the order `layout-placement/README.md` gives.

 @param data - the plan's placement data

 @param index - the rows of that data, read once for every file

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @param standing - the modules that stand in the file's own source folder, and nothing when the reading is told no tree

 @returns where the plan puts the file and the rule that placed it, and nothing when none of the four sources places it

 @example
 ```ts
 const { row } = placementIn({ data, index, pathUnderSource: 'waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs', standing });
 ```
 */
export function placementIn({
  data,
  index,
  pathUnderSource,
  standing,
}: {
  readonly data: PlacementData;
  readonly index: PlacementIndex;
  readonly pathUnderSource: string;
  readonly standing: readonly string[] | undefined;
},): {
  readonly row?: PlacementRow;
  readonly rule?: RowRule;
} {
  /**
   The module this file declares.
   */
  const module = moduleOf({ pathUnderSource, },);
  /**
   The folder it stands in.
   */
  const folder = folderOf({ pathUnderSource, },);
  /**
   The place it stands at, in the two segments a row's destination is written as.
   */
  const place = placeOf({ pathUnderSource, },);
  /**
   A row of the planning data for this module, which is the first source the README names.
   */
  const planned = data.placements
    .get(module,);
  if (planned !== undefined)
    return {
      row: planned,
      rule: 'the planning row of its module',
    };
  /**
   A row of the planning data whose file stands where this one stands: the file the row renamed and the move already
   placed.
   */
  const plannedHere = index.plannedAt
    .get(standingKeyOf(place,),);
  if (plannedHere !== undefined) {
    return {
      row: plannedHere,
      rule: 'the planning row whose file stands where this one stands',
    };
  }
  /**
   The split rule, which gives the module its own name in the target its sibling's row names.
   */
  const split = splitFrom({
    data,
    index,
    module,
    folder,
    standing,
  },);
  if ((split.row !== undefined) && (split.name !== undefined)) {
    return {
      row: {
        crate: split.row.crate,
        folder: split.row.folder,
        file: module,
      },
      rule: `the split rule, joining ${split.name}`,
    };
  }
  /**
   The rule of a source folder with one target.
   */
  const { row: target, } = oneTargetOf({
    data,
    folder,
    level: index.level,
  },);
  if (target !== undefined) {
    return {
      row: {
        crate: target.crate,
        folder: target.folder,
        file: module,
      },
      rule: 'the one target of its source folder',
    };
  }
  /**
   The last source the placement README names: a row the coordinating session decided, keyed by the path the file came
   from, which spells a file standing one level up with the level in front of the path.
   */
  const decided = data.decided
    .get(keyOfStandingPath({
      pathUnderSource,
      level: index.level,
    },),);
  if (decided !== undefined) {
    return {
      row: decided,
      rule: 'the decided row at its path',
    };
  }
  /**
   A decided row whose file stands where this one stands: the row the move already carried out, keyed by the path the
   file had before it.
   */
  const decidedHere = index.decidedAt
    .get(standingKeyOf(place,),);
  if (decidedHere !== undefined) {
    return {
      row: decidedHere,
      rule: 'the decided row whose file stands where this one stands',
    };
  }
  /**
   The row of a source folder the data places whole, when this file stands in the folder that row's one target names: a
   file of a folder the move already wrote stands where its source folder's one target sent it, and the data says that
   folder is the whole of where the source folder's files go.
   */
  const whole = index.wholeFolderAt.get(place.folder,);
  return whole === undefined ? {} : {
    row: {
      crate: whole.crate,
      folder: whole.folder,
      file: module,
    },
    rule: 'the one target of the folder the move already wrote, where the file stands',
  };
}
