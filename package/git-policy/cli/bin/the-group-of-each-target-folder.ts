/**
 The shelf each target folder of the placement data stands under, read from the two record files beside it and checked
 whole.

 What the record holds, and why a shelf is a group or an entry of one folder, is
 `layout-placement/the-group-of-each-target-folder.json` and `layout-placement/README.md`. This module reads those two
 files, the placement data and the rows under `layout-placement/decided/`, and answers with every way they disagree:

 - a target folder one of those four sources names and the record has no row for,
 - a row or a child that names a folder none of them holds,
 - a group that holds one folder only,
 - a group one of whose children keeps the group's own name,
 - a name that is not a Rust module name,
 - a row whose shelf is not the shelf that names it,
 - a library crate whose spelled folder or whose own rows disagree with the lifts file,
 - a row whose `what_it_holds` is absent, empty, more than one sentence, a placeholder that begins `To be named`, or
   only the folder's name in other words.

 Nothing here moves a file or reads the tree's sources: the placement data is a goal, and this is the goal's own shape.

 This file is the module's public surface, and the code stands in its siblings, in this order, where no sibling imports
 one that stands after it:

 1.  `the-group-of-each-target-folder-what-the-record-holds.ts`: the four paths, the record's shapes and its refusal,
 2.  `the-group-of-each-target-folder-the-sentence-a-row-holds.ts`: the four rules a row's sentence meets,
 3.  `the-group-of-each-target-folder-reading-the-record.ts`: the group file read into those shapes,
 4.  `the-group-of-each-target-folder-reading-the-row-sources.ts`: the target folders the row sources name, read from
     one repository root,
 5.  `the-group-of-each-target-folder-checking-the-record.ts`: every way the record and the data disagree.

 Unapproved and non-final: the owner declares completion.
 */
export {
  THE_DECIDED_ROWS,
  THE_GROUP_FILE,
  THE_LIFTED_LIBRARIES,
  THE_PLACEMENT_DATA,
  TheGroupOfEachTargetFolderError,
} from './the-group-of-each-target-folder-what-the-record-holds.ts';
export type {
  Library,
  PlacementLists,
  Shelf,
  ShelfKind,
  TargetRow,
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder-what-the-record-holds.ts';
export { readGroupRecord, } from './the-group-of-each-target-folder-reading-the-record.ts';
export {
  decidedTargetFoldersOf,
  readTheGroupOfEachTargetFolder,
  targetFoldersOf,
} from './the-group-of-each-target-folder-reading-the-row-sources.ts';
export {
  checkTheGroupOfThePlacementData,
  findingsOfTheGroup,
} from './the-group-of-each-target-folder-checking-the-record.ts';
