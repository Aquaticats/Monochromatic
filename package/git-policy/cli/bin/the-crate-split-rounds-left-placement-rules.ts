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

 The keys a row's folder is found by, and the path under `src` it stands at, are
 `the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts`, which this file re-exports them from.
 */
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { keyOfStandingPath, } from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  folderOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import { standingKeyOf, } from './the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts';
import {
  type PlacementIndex,
  splitFrom,
  oneTargetOf,
} from './the-crate-split-rounds-left-placement-rules-the-placement-index.ts';

export {
  type PlacementIndex,
  placementIndexIn,
} from './the-crate-split-rounds-left-placement-rules-the-placement-index.ts';

export {
  folderNameOf,
  standingKeyOf,
  targetFolderUnderSource,
} from './the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts';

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
  readonly standing?: readonly string[];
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
    ...(standing === undefined ? {} : { standing, }),
  },);
  if ((split.row !== undefined) && (split.name !== undefined)) {
    return {
      row: {
        crate: split.row
          .crate,
        folder: split.row
          .folder,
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
  const whole = index.wholeFolderAt
    .get(place.folder,);
  return whole === undefined ? {} : {
    row: {
      crate: whole.crate,
      folder: whole.folder,
      file: module,
    },
    rule: 'the one target of the folder the move already wrote, where the file stands',
  };
}
