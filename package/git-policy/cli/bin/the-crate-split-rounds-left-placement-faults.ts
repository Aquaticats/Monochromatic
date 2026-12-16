/**
 The faults of the plan's placement data that no reading of one file's place can answer.

 A row of the data is the record of a move and is never rewritten after it: a planning row is keyed by the module a file
 came from and names the folder and file name it goes to, and a decided row is keyed by the path a file came from and
 names the same two. So every row has two ends, and this reading asks of each row that a file stands at one of them.

 Two faults are read here, and both are the data's to mend rather than a reading's to guess at:

 - a row whose file stands at neither end, which is a row left behind by a move the tree has since made again: the module
   it names was split or renamed, and the row that placed it names a file no longer there.
 - two rows that send a file to one place, which leaves no reading able to say which row placed the file that stands
   there. `the-crate-split-rounds-left-placements.ts` leaves such a file with no placement for that reason.
 */
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { standingKeyOf, } from './the-crate-split-rounds-left-placement-rules.ts';
import { moduleOf, } from './the-crate-split-rounds-left-source-paths.ts';

/**
 One row whose file stands at neither end: the end its key names and the place its row names.

 The key is a module name for a planning row and a path under `src` for a decided row, which is how the plan writes each.
 */
export type RowAtNeitherEnd = {
  /**
   Which of the data's two maps holds the row.
   */
  readonly kind: 'planning' | 'decided';
  /**
   The row's own key, which is its old end.
   */
  readonly key: string;
  /**
   Where the row sends a file, which is its new end.
   */
  readonly row: PlacementRow;
};

/**
 Two rows of the data that send a file to one place.
 */
export type PlaceTwoRowsName = {
  /**
   The place both rows name, written `<folder>/<file>`.
   */
  readonly place: string;
  /**
   The key of each row that names it, in the order the data holds them.
   */
  readonly rows: readonly string[];
};

/**
 What this reading found: the rows at neither end, and the places two rows name.
 */
export type PlacementFaults = {
  readonly rowsAtNeitherEnd: readonly RowAtNeitherEnd[];
  readonly placesTwoRowsName: readonly PlaceTwoRowsName[];
};

/**
 Every old end the tree holds: the module names its files declare, the paths they stand at, and the places they stand in.

 @param pathsUnderSource - every file's path under the crate's `src` folder, with forward slashes

 @returns the module names, the paths and the `<folder>/<file>` places the tree holds

 @example
 ```ts
 const ends = endsIn({ pathsUnderSource: ['native/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs'] });
 ```
 */
function endsIn({ pathsUnderSource, }: {
  readonly pathsUnderSource: readonly string[];
},): {
  readonly modules: ReadonlySet<string>;
  readonly paths: ReadonlySet<string>;
  readonly places: ReadonlySet<string>;
} {
  /**
   The module names the tree's files declare.
   */
  const modules = new Set<string>();
  /**
   The paths the tree holds.
   */
  const paths = new Set<string>();
  /**
   The places the tree's files stand in, written `<folder>/<file>`.
   */
  const places = new Set<string>();
  for (const under of pathsUnderSource) {
    /**
     The file's own name.
     */
    const name = under.split('/',)
      .at(-1,)
      ?? '';
    modules.add(moduleOf({ pathUnderSource: under, },),);
    paths.add(under,);
    places.add(
      standingKeyOf({
        folder: under.split('/',)
          .at(-2,)
          ?? '',
        file: name.endsWith('.rs',) ? name.slice(
          0,
          -'.rs'.length,
        ) : name,
      },),
    );
  }
  return {
    modules,
    paths,
    places,
  };
}

/**
 Read the two faults of the plan's placement data.

 @param data - the plan's placement data

 @param pathsUnderSource - every file of the crate's `src` folder, as a path under it

 @returns the rows whose file stands at neither end, and the places two rows name

 @example
 ```ts
 const faults = faultsOf({ data, pathsUnderSource });
 ```
 */
export function faultsOf({
  data,
  pathsUnderSource,
}: {
  readonly data: PlacementData;
  readonly pathsUnderSource: readonly string[];
},): PlacementFaults {
  /**
   Every end the tree holds.
   */
  const ends = endsIn({ pathsUnderSource, },);
  /**
   The rows whose file stands at neither end, in the order the data holds them.
   */
  const rowsAtNeitherEnd: RowAtNeitherEnd[] = [];
  /**
   The keys of the rows each place is named by.
   */
  const byPlace = new Map<string, string[]>();
  /**
   Record one row: the place it names, and whether a file stands at either of its ends.

   @param kind - which of the data's two maps holds the row

   @param key - the row's own key, which is its old end

   @param row - where the row sends a file

   @param standsAtTheOldEnd - whether the tree holds the module or path the key names
   */
  function record({
    kind,
    key,
    row,
    standsAtTheOldEnd,
  }: {
    readonly kind: 'planning' | 'decided';
    readonly key: string;
    readonly row: PlacementRow;
    readonly standsAtTheOldEnd: boolean;
  },): void {
    /**
     The place the row sends a file to.
     */
    const place = standingKeyOf({
      folder: row.folder,
      file: row.file,
    },);
    if ((!standsAtTheOldEnd) && (!ends.places
      .has(place,)))
      rowsAtNeitherEnd.push({
        kind,
        key,
        row,
      },);
    /**
     The keys already read of that place.
     */
    const keys = byPlace.get(place,)
      ?? [];
    keys.push(`${kind === 'planning' ? 'planning' : 'decided'}:${key}`,);
    byPlace.set(
      place,
      keys,
    );
  }
  for (const [key, row] of data.placements) {
    record({
      kind: 'planning',
      key,
      row,
      standsAtTheOldEnd: ends.modules
        .has(key,),
    },);
  }
  for (const [key, row] of data.decided) {
    record({
      kind: 'decided',
      key,
      row,
      standsAtTheOldEnd: ends.paths
        .has(key,),
    },);
  }
  /**
   The places two rows name, each with the key of both rows, in the order the place sorts.
   */
  const placesTwoRowsName: PlaceTwoRowsName[] = [];
  for (const [place, keys] of byPlace) {
    /**
     The second key of that place, which only two rows naming it give it.
     */
    const [, second,] = keys;
    if (second !== undefined) placesTwoRowsName.push({
      place,
      rows: keys,
    },);
  }
  return {
    rowsAtNeitherEnd,
    placesTwoRowsName: placesTwoRowsName.toSorted(function byThePlace(
      left,
      right,
    ): number {
      return left.place
        .localeCompare(right.place,);
    },),
  };
}
