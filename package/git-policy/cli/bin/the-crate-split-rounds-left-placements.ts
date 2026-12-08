/**
 Where each file of the program crate goes, in the order `layout-placement/README.md` gives, in the one place rounds 5 and
 7 both read it.

 The order is: a row of the planning data, then the split rule, then the rule of a source folder with one target, and last
 a row the coordinating session decided under `layout-placement/decided/`. A file none of the four places has no placement,
 and a reading that meets one says so rather than guessing where it goes.

 Two file names are not placed here, and both are the plan's own decision rather than a gap this reading fills:

 - an old folder `mod.rs` is replaced by a new index file rather than moved
   (`doc/planning/cli-git-source-layout-target-tree.md`,
   "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files"),
   so it has no placement and a reading leaves it out and counts it.
 - a sidecar, a file whose name ends in `_tests.rs`, has no row of its own and follows its subject
   (`layout-placement/README.md`), so a reading leaves it out too.
 */
import {
  basename,
  sep,
} from 'node:path';

import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { placementIn, } from './the-crate-split-rounds-left-placement-rules.ts';

/**
 The placing of every file of one crate, as the plan's data and its rules answer it.
 */
export type Placements = {
  /**
   Where one file goes, from its path under the crate's `src` folder.
   */
  readonly rowOf: (pathUnderSource: string,) => { readonly row?: PlacementRow };
  /**
   Every crate the plan names, the program included.
   */
  readonly crates: readonly string[];
};

/**
 The placing of every file of one crate, read from the plan's data.

 @param data - the plan's placement data

 @returns the reading of one file's placement, and every crate the plan names

 @example
 ```ts
 const placements = placementsIn(data);
 ```
 */
export function placementsIn(data: PlacementData,): Placements {
  /**
   Every crate the planning rows name, which is the program's and each library's.
   */
  const crates = new Set<string>();
  for (const row of data.placements
    .values())
    crates.add(row.crate,);
  for (const row of data.decided
    .values())
    crates.add(row.crate,);
  return {
    rowOf: function rowOf(pathUnderSource): { readonly row?: PlacementRow } {
      return placementIn({
        data,
        pathUnderSource: pathUnderSource.split(sep,)
          .join('/',),
      },);
    },
    crates: [...crates,].toSorted(),
  };
}

/**
 The last name of a path, which a reading prints instead of the path itself.

 @param path - the path to name

 @returns its last segment

 @example
 ```ts
 const name = lastNameOf('/repo/package/git-policy/cli/src/native/lock/mod.rs');
 ```
 */
export function lastNameOf(path: string,): string {
  return basename(path,);
}
