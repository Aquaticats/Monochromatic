/**
 One old index's lines, each carried to the target folder the placement gives it and renamed to the name it takes there.

 A `mod` line is carried by the module it declares, a `use` item by the module it names first, and a list entry by the
 module its file belongs to. A line whose module or file the placement does not name is refused with the reason that says
 so, and never dropped: its own comment, doc and attribute lines ride beside it in the finding.

 ## What this module's files hold, in dependency order

 `native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts` carries the old index's `mod` lines and `use` items,
 and answers the names those items re-export. `native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts`
 carries the file list's entries, reading the modules those declarations give. Apart from both,
 `native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts` writes each refusal as the one
 sentence a caller reports. This file re-exports all three, so a caller keeps the name and the import path it used before
 the split.
 */
export {
  carriedItemsOf,
  reexportedItemsOf,
} from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';
export {
  carriedEntriesOf,
  moduleOfFileOf,
} from './native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts';
export {
  findingsOf,
  unsplitLine,
} from './native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts';
