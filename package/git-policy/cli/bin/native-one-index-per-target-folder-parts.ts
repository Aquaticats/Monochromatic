/**
 The marker, the reasons and the shapes one old index of a source folder is read into and its target folders' indexes are
 written from.

 Every exported shape here is what the module file `native-one-index-per-target-folder.ts` answers, and it re-exports
 them; the rest are the reading's own working shapes and never leave the tool. The marker's words are the linter's own
 constant, `LIST_MARKER` in `package/linter/monochromatic-lint/src/layout_top_doc.rs:39`, and the rule joins a paragraph's
 words with single spaces before it matches
 (`package/linter/monochromatic-lint/README.md`, section "Index files hold only the index").
 */

//region The marker and the fence

/**
 The linter's marker above an index's file list, written as the two lines every index of this crate writes.
 */
export const MARKER_LINES: readonly string[] = [
  '//! Files in this folder,',
  '//! each using only files listed before it:',
];

/**
 The marker's words, as the linter compares them: one paragraph's words joined with single spaces.
 */
export const MARKER_WORDS: string = 'Files in this folder, each using only files listed before it:';

/**
 The words that open the pseudocode fence an index's top doc ends with, with the plain apostrophe every several-target
 index of this crate writes.
 */
export const FENCE_OPENING: string = 'In TS you\'d write (pseudocode):';

/**
 The same words with the typographic apostrophe 11 of the 79 old indexes of this crate write.
 */
export const FENCE_OPENING_TYPOGRAPHIC: string = 'In TS you’d write (pseudocode):';

//endregion

//region What the caller hands in

/**
 Where the file one `mod` line declares goes after the move.

 The key of the placement map is the module name the index looks the file up by, which is not always the file's own name:
 a `#[path]` line may declare a file named otherwise.
 */
export type DeclaredModulePlacement = {
  /**
   The target folder's name under the crate's `src`, as in `the_words_meant_for_this_wrapper`.
   */
  readonly targetFolder: string;
  /**
   The module name the declared file takes after the move, without `.rs`.
   */
  readonly targetModule: string;
  /**
   The segments that name the module's target folder after the move, joined by `::`, which a `crate::` path a user writes
   carries: a folder under a shelf is named `<shelf>::<folder>`, and a rewrite keyed by the folder's own name alone leaves
   the shelf out.

   Absent where a caller hands no placement of the target folder, and the folder's own name is read as its path then.
   */
  readonly modulePath?: string | undefined;
  /**
   Whether the name a `mod` line declares is a folder of the old index's own folder, whose files land in a target folder
   of that folder's own.

   A folder is declared by the shelf's index or by the crate root, which the same move writes, so the `mod` line that
   declared it is dropped rather than carried into a target folder's index.
   */
  readonly aFolderOfItsOwn?: boolean | undefined;
};

/**
 Everything this reading is given about one old index.

 Nothing is read from disk: the old index's text, the placement of every module it names and each target folder's own
 sentence come from the caller.
 */
export type OneIndexPerTargetFolderOptions = {
  /**
   The old index's whole text, as a caller reads it from the file.
   */
  readonly text: string;
  /**
   The old index's folder, as its path under `src/`, as in `command`.
   */
  readonly folder: string;
  /**
   The placement of every module the index names, keyed by the module name the index looks it up by.

   A `mod` line is looked up by the name it declares, a `use` item by the module it names first, and a list entry by the
   module its file is declared by and then by the file's own name without `.rs`, which is where a sidecar's placement
   stands when the caller places every file of the folder. A name this map does not hold is a line the reading cannot
   split, and its `mod` line is never dropped.
   */
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
  /**
   Each target folder's own top-doc lines, keyed by the target folder's name, already prefixed `//! `.

   A target folder this map does not hold, or holds an empty list for, is reported: this reading invents no sentence.
   */
  readonly preambles: ReadonlyMap<string, readonly string[]>;
};

//endregion

//region What it answers

/**
 Why one line of an old index is no line a new index can hold, and the only three reasons this reading answers.

 - `code in the index`: an item the linter's "Index files hold only the index" does not allow, such as a function, an
   `enum`, an `impl`, a constant or a `use` that is not public.
 - `names no placed module`: a `mod` line, a `use` item or a list entry whose module or file the placement does not name.
 - `cannot be read`: a line this reading cannot parse, such as a `use` item whose braces do not close, a `mod` line with
   no name, or a list entry no marker introduces.
 */
export type UnsplitReason = 'code in the index' | 'names no placed module' | 'cannot be read';

/**
 One item of the old index that no new index can hold, with every line it took.

 Every finding names the item's first line's number, the item's whole text and one of the three reasons, and never one
 more.
 */
export type UnsplitLine = {
  /**
   The item's first line's number in the old index, counting the file's first line as 1.
   */
  readonly line: number;
  /**
   The item's whole text, one line per line as the old index writes it, with no trailing newline.

   A `use` item of several lines and a list entry with continuation lines carry every one of their lines here, not only
   the line the item starts on, so no line of a refused item is lost.
   */
  readonly text: string;
  /**
   Every comment, doc and attribute line that stood above the refused line in the old index, unchanged.

   It is empty for a list entry and for a line the reading placed in no item, so a caller keeps every line an item wrote
   without carrying it.
   */
  readonly block: readonly string[];
  /**
   Why no new index can hold it, which is one of the three reasons this reading answers.
   */
  readonly reason: UnsplitReason;
  /**
   The finding as one sentence, naming the folder, the line, its text and the reason.
   */
  readonly message: string;
};

/**
 What one target folder of the old index did or did not receive.

 A target folder is reported for one of two reasons: the caller handed it no sentence for its top doc, or it receives no
 module the old index declares and so gets no index at all.
 */
export type ReportedTargetFolder = {
  /**
   The target folder's name under the crate's `src`.
   */
  readonly targetFolder: string;
  /**
   Which of the two states the report is about.
   */
  readonly because: 'no preamble' | 'receives no declared module';
  /**
   The report as one sentence, naming the old folder and the target folder.
   */
  readonly message: string;
};

/**
 One target folder's new index, as text and as what a caller counts.

 An index is answered for every target folder that receives a carried `mod` line, `use` item or list entry.
 */
export type TargetFolderIndex = {
  /**
   The target folder's name under the crate's `src`.
   */
  readonly targetFolder: string;
  /**
   The new index's whole text, ending with one newline.
   */
  readonly text: string;
  /**
   How many list entries the new index carries.
   */
  readonly entries: number;
  /**
   How many lines the new index's text holds, the last one included.
   */
  readonly lines: number;
  /**
   Every name a carried `use` item re-exports here, an alias where the item renames the name.

   A caller rewrites a path that names one of them, so the index that now exports it is named in one place.
   */
  readonly reexportedNames: readonly string[];
};

/**
 Everything one old index became.

 The indexes stand in code unit order by target folder, the findings in the old index's line order.
 */
export type OneIndexPerTargetFolderAnswer = {
  /**
   One index for each target folder that receives material, in code unit order by the folder's name.
   */
  readonly indexes: readonly TargetFolderIndex[];
  /**
   Every line of the old index no new index can hold, in the old index's line order.
   */
  readonly unsplit: readonly UnsplitLine[];
  /**
   Every target folder the reading reports, in code unit order by the folder's name.
   */
  readonly reportedTargetFolders: readonly ReportedTargetFolder[];
  /**
   The old index's `What:`/`Why:` paragraph, every line whole and unchanged, and empty when its top doc opens with the
   marker.

   When the top doc holds no marker at all, every top-doc line before the fence is given back here, because no line of
   it can be told from a paragraph of its own.
   */
  readonly oldParagraph: string;
  /**
   The rest of the old top doc that no new index carries: the note some folders write after their list, whole and
   unchanged, and empty when the doc writes none.
   */
  readonly oldNoteAfterTheList: string;
};

//endregion

//region The working shapes the reading and the writing share

/**
 One paragraph of the old top doc: a run of `//!` lines with no blank `//!` line inside.
 */
export type Paragraph = {
  /**
   The paragraph's first line, counting the file's first line as 0.
   */
  readonly start: number;
  /**
   The line after the paragraph's last line.
   */
  readonly end: number;
};

/**
 No paragraph, which a `start` of -1 stands for, because no line of a file has that number.
 */
export const NO_PARAGRAPH: Paragraph = {
  start: -1,
  end: -1,
};

/**
 One `mod` line of the old index, with every comment and attribute line above it.
 */
export type OldModItem = {
  /**
   Which of the two carried items this is.
   */
  readonly kind: 'mod';
  /**
   The declaration's line number in the old index, counting its first line as 1.
   */
  readonly line: number;
  /**
   The declaration as the old index writes it, one line.
   */
  readonly declaration: string;
  /**
   Every comment, doc and attribute line above the declaration, in order, unchanged.
   */
  readonly block: readonly string[];
  /**
   The module name the declaration gives.
   */
  readonly name: string;
};

/**
 One `use` item of the old index, with every comment, doc and attribute line above it.
 */
export type OldUseItem = {
  /**
   Which of the two carried items this is.
   */
  readonly kind: 'use';
  /**
   The item's first line number in the old index, counting its first line as 1.
   */
  readonly line: number;
  /**
   Every comment, doc and attribute line above the item, in order, unchanged.
   */
  readonly block: readonly string[];
  /**
   Every line of the item itself, its first included, over as many lines as the item takes.
   */
  readonly lines: readonly string[];
  /**
   The module the item names first, which is the name right after `use`.
   */
  readonly module: string;
};

/**
 One item of the old index's body that a target folder's index could carry.
 */
export type OldItem = OldModItem | OldUseItem;

/**
 One entry of the old top doc's file list, with its continuation lines.
 */
export type OldEntry = {
  /**
   The entry's line number in the old index, counting its first line as 1.
   */
  readonly line: number;
  /**
   The entry's line and every indented line under it, unchanged.
   */
  readonly lines: readonly string[];
  /**
   The file name between the entry's backticks, as the entry writes it, and absent when it writes none.
   */
  readonly file?: string;
};

/**
 One item of the old index this reading refuses, before the folder and the reason are put into its sentence.
 */
export type LineFinding = {
  /**
   The item's first line's number in the old index, counting the file's first line as 1.
   */
  readonly line: number;
  /**
   The item's whole text, one line per line as the old index writes it.
   */
  readonly text: string;
  /**
   Every comment, doc and attribute line that stood above this line, unchanged.
   */
  readonly block: readonly string[];
  /**
   Why no new index can hold it.
   */
  readonly reason: UnsplitReason;
};

/**
 One old index read into the parts a new index is built from.
 */
export type ParsedOldIndex = {
  /**
   The top-doc lines before the marker paragraph, unchanged, with no trailing blank `//!` line.
   */
  readonly paragraph: readonly string[];
  /**
   The top-doc lines after the list and before the fence, unchanged, with no blank `//!` line at either end.
   */
  readonly noteAfterTheList: readonly string[];
  /**
   The fence paragraph's lines, unchanged, or nothing when the top doc holds none.
   */
  readonly fence: readonly string[];
  /**
   The list's entries in the order the old top doc writes them.
   */
  readonly entries: readonly OldEntry[];
  /**
   The body's carried items in the old order.
   */
  readonly items: readonly OldItem[];
  /**
   Every line this reading refuses, in line order.
   */
  readonly findings: readonly LineFinding[];
};

/**
 One carried `mod` line, ready for its target folder.
 */
export type CarriedMod = {
  /**
   The target folder's name.
   */
  readonly targetFolder: string;
  /**
   The declaration's own order among the old body's items.
   */
  readonly order: number;
  /**
   The lines the new index holds for it: its block and its renamed declaration.
   */
  readonly lines: readonly string[];
};

/**
 One carried `use` item, ready for its target folder.
 */
export type CarriedUse = {
  /**
   The target folder's name.
   */
  readonly targetFolder: string;
  /**
   The item's own order among the old body's items.
   */
  readonly order: number;
  /**
   The lines the new index holds for it: its block and its renamed item.
   */
  readonly lines: readonly string[];
  /**
   Every name the item re-exports in its target folder.
   */
  readonly reexportedNames: readonly string[];
};

/**
 One carried list entry, ready for its target folder.
 */
export type CarriedEntry = {
  /**
   The target folder's name.
   */
  readonly targetFolder: string;
  /**
   The entry's own order among the old list's entries.
   */
  readonly order: number;
  /**
   The lines the new index holds for it: the renamed entry line and its continuation lines.
   */
  readonly lines: readonly string[];
};

//endregion
