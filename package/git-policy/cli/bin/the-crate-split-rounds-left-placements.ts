/**
 Where each file of the program crate goes, in the order `layout-placement/README.md` gives, in the one place rounds 5 and
 7 both read it.

 The order is: a row of the planning data, a row whose file stands where this one stands, the split rule, the rule of a
 source folder with one target, and last a row the coordinating session decided under `layout-placement/decided/`. A file
 none of the five places has no placement, and a reading that meets one says so rather than guessing where it goes.

 Two kinds of file are no row's own, and where each goes is the mover's own rule and not a second copy of it here:

 - an old folder `mod.rs` goes where the data's folder table sends the folder it stands in, or is split into one index for
   each target folder the data names (`bin/native-source-folder-placement.ts`, `placementRowOfOneFile`).
 - a sidecar, a file whose name ends in `_tests.rs`, follows its subject (`layout-placement/README.md`): the file a
   `#[path]` line of the crate names, then the folder's own index file, then the module its own name begins. A sidecar no
   subject places takes the placement the rules of its own module name.

 Both are decided by `placementRowOfOneFile`, the one function the mover places a file by, so this reading and the move
 cannot name two folders for one file. A file two rows of the data send to one place has no placement: no reading of one
 file's place can say which row it came from, and `the-crate-split-rounds-left-placement-faults.ts` names the place and both
 rows.

 The modules a source folder holds, the `#[path]` lines that declare each module and the file each module stands in are
 facts of the tree and not of the plan's data. This reading is handed them twice over: a caller that walked the crate
 builds them with `placementTreeOf`, and a caller that holds only the repository's root finds the same facts on the data
 itself (`placementDataOf`), which is what the reading `split:loops` makes reads. Whichever it is handed, one file's
 placement is read by one rule.

 A row that names a path spells the file it names with the level the crate's sources stood under when the row was written,
 and that level leaves the crate later; a file standing one level up is placed by the same row
 (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). A caller that hands over the tree makes that check possible,
 and the placing refuses by name when one key names two standing files, rather than picking one of them.

 ## The files of this module

 This file is the module's public surface: the header above, the shapes every caller reads, and the re-exports of the code
 below. The code stands in the files beneath it, in the order they are read, and no two of them import each other:

 1. `the-crate-split-rounds-left-placements-the-trees-facts.ts`: the tree's facts, and each source folder's files as the
    mover's own walk reads them.
 2. `the-crate-split-rounds-left-placements-one-files-place.ts`: one file's place in the plan's order, over the tree's
    facts and the plan's rows.
 3. `the-crate-split-rounds-left-placements-where-a-row-puts-a-file.ts`: the path and the crate one row puts a file at.

 Unapproved and non-final: the owner declares completion.
 */
import type {
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import type {
  RowRule,
} from './the-crate-split-rounds-left-placement-rules.ts';

/**
 The rule a file's placement came from: one of the plan's data, the rule of a sidecar that follows its subject, or the
 folder a move already wrote, which a file of a half-moved crate stands in.
 */
export type PlacementRule
  = RowRule
    | 'the sidecar rule, following its subject'
    | 'the folder the move already wrote, where the file stands';

/**
 One file's place inside its crate: its path under the crate's `src` folder, the folder it sits in, and the file name the
 move gives it.
 */
export type TargetPath = {
  /**
   The folder's path inside its crate, and the empty text for a file the row puts at the crate's root.
   */
  readonly folder: string;
  /**
   The file name the move gives it, and the empty text for a row that names none.
   */
  readonly file: string;
  /**
   The `crate/folder` key the file that names each target folder's shelf holds no row for, absent when it holds one.
   */
  readonly missing?: string;
};

/**
 The placing of every file of one crate, as the plan's data and its rules answer it.
 */
export type Placements = {
  /**
   Where one file goes, and the rule that placed it, from its path under the crate's `src` folder.
   */
  readonly rowOf: (pathUnderSource: string,) => {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  };
  /**
   The row that places one file standing where it stands, whatever its name ends in: a row keyed by its own path, or a
   row whose file stands where this one stands. A file that takes a row of its own is read by that row and not by the rule
   its name would otherwise take, which is what round 7 asks of a sidecar the plan's data places.
   */
  readonly rowOfTheFileStandingHere: (pathUnderSource: string,) => {
    readonly row?: PlacementRow;
    readonly rule?: PlacementRule
  };
  /**
   Where each target folder of the plan's data stands after the move, and nothing when the file that names it could not be
   read: a caller that compares a file with the whole path its placement names refuses on that rather than comparing the
   tree with a place no decision gives it.
   */
  readonly stands?: WhereEachTargetFolderStands;
};

export type { PlacementTree, } from './the-crate-split-rounds-left-what-a-placing-is-handed.ts';

export { placementTreeOf, } from './the-crate-split-rounds-left-placements-the-trees-facts.ts';

export { placementsIn, } from './the-crate-split-rounds-left-placements-one-files-place.ts';

export {
  crateOfRow,
  lastNameOf,
  targetPathOf,
} from './the-crate-split-rounds-left-placements-where-a-row-puts-a-file.ts';
