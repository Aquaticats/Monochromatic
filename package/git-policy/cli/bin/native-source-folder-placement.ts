/**
 Where each file of one source folder goes, read from the placement data and the rows decided beside it.

 Round 7 of the crate split moves every source file of this crate into a target folder, and the placement of each file is
 data before any file moves (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement
 table and one mover"). The data lives in `doc/planning/cli-git-source-layout-groups.json` under `after_the_reformat`:
 its `placements` map holds one row for each module it knows, and its `folder_placement` map gives a source folder one
 target when all its files go to the same place. A file no row places is placed by the split rule, by the one-target rule
 for its folder, or by a row written into `layout-placement/decided/`
 (`package/git-policy/cli/layout-placement/README.md`, section "Where a file's placement comes from").

 A sidecar, a file whose name ends in `_tests.rs`, has no row: it follows its subject, and the tree names a subject in
 three places. A `#[path]` line of a file of the sidecar's own folder names it, which is how a module declares the controls
 beside it and how a file declares the modules it was split into; a plain `mod` line of the folder's own index names it,
 which is how a folder's index declares the controls of that folder; and the crate's manifest names it where the file is
 the root of a test target, which is no sidecar at all and takes a row of its own. A `#[path]` line is read before a `mod`
 line, and a sidecar whose name begins the name of a module of its folder follows that module when neither declares it. A
 `_tests.rs` file no place finds is refused, and so are two files whose `#[path]` lines each name one sidecar: the reading
 names both rather than picking one, and a `mod` line that stands only inside a body of the index declares a file of that
 body, which is refused with that reason.

 This file is the module's public surface, and it holds the types the readings share. The readings themselves stand in the
 files listed below, each holding one concern. A file imports only the files above it in this list, so the list reads in
 dependency order, and `bin/native-source-folder-move.ts` is what moves the files and rewrites the paths that name them.
 The program crate's name and the crate's source root are handed in by the caller (`bin/native-source-layout.ts` reads them
 from the data, the libraries file and `Cargo.toml`), so no row is placed against a literal the data might stop spelling.

 ## The files this module is split into

 - `native-source-folder-placement-placement-data-error.ts`: the refusal of a data file this reading cannot answer from.
 - `native-source-folder-placement-the-names-of-a-file.ts`: a file's module name, and whether it is a sidecar or an index.
 - `native-source-folder-placement-reading-a-json-object.ts`: the shape a parsed value takes before its fields are read.
 - `native-source-folder-placement-reading-the-planning-data.ts`: the data's placement rows and folder targets.
 - `native-source-folder-placement-reading-the-decided-rows.ts`: the rows the decided folder holds.
 - `native-source-folder-placement-reading-the-crates-manifest.ts`: the roots of the test targets the manifest names.
 - `native-source-folder-placement-reading-the-source-tree.ts`: one folder's files, and every `#[path]` declaration.
 - `native-source-folder-placement-reading-the-mod-lines-of-an-index.ts`: the `mod` lines one index text declares.
 - `native-source-folder-placement-reading-the-subject-of-a-sidecar.ts`: the file one sidecar follows.
 - `native-source-folder-placement-the-path-a-placed-file-takes.ts`: the path and module path one row's file takes.
 - `native-source-folder-placement-reading-where-a-file-stands.ts`: a file's own folder and its decided row.
 - `native-source-folder-placement-the-rows-an-index-reads.ts`: the targets the rows of an index's files name.
 - `native-source-folder-placement-the-target-folders-of-an-index.ts`: the folders one folder's index goes into.
 - `native-source-folder-placement-the-row-of-a-files-own-module.ts`: the row the placement rules name for one file.
 - `native-source-folder-placement-the-row-of-a-subject-sidecar.ts`: a sidecar whose subject is itself a sidecar.
 - `native-source-folder-placement-the-row-of-a-sidecar.ts`: the row one sidecar takes from its subject.
 - `native-source-folder-placement-one-files-placement.ts`: one file's place, as a row, a split or a refusal.
 - `native-source-folder-placement-the-modules-an-old-index-declares.ts`: the placement of every line an old index holds.
 - `native-source-folder-placement-splitting-a-folders-index.ts`: one index per target folder, and the whole index.
 - `native-source-folder-placement-placing-a-folders-files.ts`: every file of one folder placed, and the refusals.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 One row of the planning data's `placements` map: the crate, the target folder and the new file name of one module.
 */
export type PlacementRow = {
  /**
   The plan's name for the crate the file goes to, and `cli` for the program.
   */
  readonly crate: string;
  /**
   The target folder, as a name under `src` for the program crate.
   */
  readonly folder: string;
  /**
   The new file name, without `.rs`.
   */
  readonly file: string;
};

/**
 One target a source folder's files go to, as the planning data's `folder_placement` map gives it.
 */
export type FolderTarget = {
  /**
   The target folder, with the crate's name in front of it, as in `cli/the_lock`.
   */
  readonly target: string;
  /**
   How many of the folder's files the row accounts for.
   */
  readonly files: number;
};

/**
 The folder one file of a walk stands in, and the targets the data gives that folder.
 */
export type TheFolderAFileStandsIn = {
  /**
   The folder's path under the crate's `src` folder.
   */
  readonly folder: string;
  /**
   The targets `folder_placement` names for that folder, each written `crate/folder`.
   */
  readonly targets: readonly FolderTarget[];
};

/**
 A caller's own order for a sidecar's subject, which a reading that knows a fact the move never asks hands over.

 The row a caller's order names for the subject, and nothing when that order places the subject nowhere: the mover's own
 rules then place it.
 */
export type TheCallersOrderForASubject = (subject: SourceFile,) => {
  /**
   The row the caller's order names for the subject, absent when that order places it nowhere.
   */
  readonly row?: PlacementRowAnswer;
};

/**
 Everything this module reads from the planning data.
 */
export type PlacementData = {
  /**
   The row for each module the data knows, keyed by module name.
   */
  readonly placements: ReadonlyMap<string, PlacementRow>;
  /**
   The targets each source folder has, keyed by the folder's path under `src/`, as in `lock`.
   */
  readonly folderPlacement: ReadonlyMap<string, readonly FolderTarget[]>;
  /**
   The folder's own job sentence, keyed by the crate and the target folder, as in `cli/the_zfs_kernel_gate`.
   */
  readonly newTargetFolders: ReadonlyMap<string, string>;
  /**
   The rows whose file the tree no longer holds, which the data records rather than places.
   */
  readonly rowsWhoseFileIsGone: readonly string[];
  /**
   The target folder each single item of a module is placed in, keyed as the data writes it, as in
   `index_writer_forward::CoordinatedForward`.

   A target of `(removed)` records an item a named code change takes away, so the row places nothing.
   */
  readonly itemPlacements: ReadonlyMap<string, string>;
};

/**
 One Rust source file of a source folder.
 */
export type SourceFile = {
  /**
   The file's path under `src/`, as in `lock/index_lock.rs`.
   */
  readonly path: string;
  /**
   The module name, which is the file name without `.rs`.
   */
  readonly module: string;
  /**
   The file's text, read once so the mover rewrites the same bytes it placed.
   */
  readonly text: string;
  /**
   Whether the file's name ends in `_tests.rs`.

   A test target's root ends in it too, and the manifest names it where it stands, so this fact alone does not say that a
   subject places the file (`isASidecarThatFollowsASubject` asks both).
   */
  readonly sidecar: boolean;
  /**
   Whether the crate's manifest names the file as a test target's root.

   A test target's root ends in `_tests.rs` like a sidecar and follows no subject: the manifest names where it stands, and
   the row a round of the placement data writes for it plans it.
   */
  readonly testTarget: boolean;
  /**
   The files whose `#[path]` lines name this file, by their paths under `src/`.

   One declaring file is what a sidecar follows. Two are a tree no reading can place: two siblings each name the one file,
   and the reading would have to pick one of them, which it refuses rather than guesses.
   */
  readonly declaredBy: readonly string[];
};

/**
 One file's placement: where it stands today, where it goes, and the rule of the data that put it there.
 */
export type FilePlacement = {
  /**
   The file's path under `src/`.
   */
  readonly source: string;
  /**
   Its module name today.
   */
  readonly module: string;
  /**
   Its path under `src/` after the move.
   */
  readonly target: string;
  /**
   The module name after the move, which differs from today's only where a row renames the file.
   */
  readonly targetModule: string;
  /**
   The target folder's name under `src`.
   */
  readonly targetFolder: string;
  /**
   The segments that name the file's folder after the move, as a `crate::` path writes them.

   A file of a group's folder takes the shelf's segment (`a_group::the_lock`), and a file of an entry or of the crate's
   root takes one (`the_lock`) or none. The source root is no part of it: no module path names `native`.
   */
  readonly modulePath: string;
  /**
   The shelf the file's target folder stands under, or nothing when the file stands in a folder of the source root itself.

   A group's shelf adds one segment to the module path (`crate::<shelf>::<folder>::<module>`), an entry adds none, and a
   file at the crate's root adds none either. The property is absent for those two, which is how this type says so.
   */
  readonly shelf?: string;
  /**
   The crate the file goes to, which this tool moves only while it is the program's own `cli`.
   */
  readonly crate: string;
  /**
   One sentence naming the rule that placed the file, for the dry run's own line.
   */
  readonly rule: string;
};

/**
 One file the data places nothing for, with the sentence that says what is wrong with it.
 */
export type RefusedFile = {
  /**
   The file's path under `src/`.
   */
  readonly source: string;
  /**
   The refusal, naming the file and what is wrong.
   */
  readonly message: string;
};

/**
 One index a folder's own index was split into, for one target folder that receives a module of it.

 A folder whose files go to several target folders holds one `mod.rs` and owes one index to each of them, and no one
 placement can name several targets. So the reading answers each new index here, with the whole text the splitting module
 gave, and the move writes it.
 */
export type SplitIndexPlacement = {
  /**
   The old index's path under `src/`, which the move removes.
   */
  readonly source: string;
  /**
   The target folder's name under `src`, as in `the_words_meant_for_this_wrapper`.
   */
  readonly targetFolder: string;
  /**
   The new index's path under `src/`, as in `the_words_meant_for_this_wrapper/mod.rs`.
   */
  readonly target: string;
  /**
   The segments that name the target folder as a `crate::` path writes them, as in `a_group::the_lock`.

   A path that named an item through the old index's re-exports takes these in the old folder's place.
   */
  readonly modulePath: string;
  /**
   The new index's whole text, as the splitting module answered it.
   */
  readonly text: string;
  /**
   Every `mod` line and `use` item the text carries, each with the lines above it, in the old body's order.
   */
  readonly carried: readonly string[];
  /**
   Every name the old index re-exported into this folder, an alias where the item renamed one.
   */
  readonly reexportedNames: readonly string[];
  /**
   The old index's `What:`/`Why:` paragraph, every line whole and unchanged, which no new index carries.

   The move appends it, under the old index's path, to the page that keeps the top docs the move replaced, so no sentence
   of an old index is lost.
   */
  readonly oldParagraph: string;
  /**
   The rest of the old top doc that no new index carries: the note some folders write after their list.
   */
  readonly oldNoteAfterTheList: string;
};

/**
 One old index a move retires, with the path it stood at and the whole top doc it held.

 A retired index carries no line into any target folder, so no new index holds its top doc: the paragraph, the note after
 its list and its pseudocode fence stand on the page of replaced top docs, under the path the index stood at.
 */
export type RetiredIndexTopDoc = {
  /**
   The index's path under the crate's `src/` before the move, as in `lock/mod.rs`, the spelling the page's other records take.
   */
  readonly source: string;
  /**
   The folder the index stood in, under `src/`, which each of its child folders' names follow.
   */
  readonly folder: string;
  /**
   The child folders its `mod` lines declared, each read as a folder of its own.

   The mover confirms against the tree that each of them left before it retires the index: a child folder that still stands
   would lose the module its parent's index declared.
   */
  readonly children: readonly string[];
  /**
   Its paragraph, note and pseudocode fence, each whole, one blank line between any two.
   */
  readonly topDoc: string;
};

/**
 What placing one source folder's files answered.
 */
export type PlacementAnswer = {
  /**
   Every file of the folder that a row or a rule places, in the order the walk listed them.
   */
  readonly placements: readonly FilePlacement[];
  /**
   Every file of the folder that nothing places.
   */
  readonly refused: readonly RefusedFile[];
  /**
   The target folders the placed files go to, in code unit order.
   */
  readonly targetFolders: readonly string[];
  /**
   Each index the folder's own index was split into, in code unit order by target folder, and nothing when the folder
   holds no index or its index goes to one target folder as a file of its own.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /**
   Every old index a split replaced, whose removal the move stages beside its writes.
   */
  readonly removedIndexes: readonly string[];
  /**
   Each old index a move retires without carrying a line of it into any target folder, with the path it stood at.

   No new index holds such an index's paragraph, note or pseudocode fence, so the move keeps them on the page of replaced
   top docs rather than lose a sentence of the old index, and the path is what the page's record names the index by.
   */
  readonly retiredIndexTopDocs: readonly RetiredIndexTopDoc[];
  /**
   Every target folder a split reported without refusing the folder, in the module's own words.

   A target folder whose sentence no record holds refuses the folder, and its sentence stands in `refused` instead.
   */
  readonly reportedTargetFolders: readonly string[];
};

/**
 One file's placement as the row of the plan it goes by, and the sentence naming the rule that placed it.

 A row is the whole of what the plan says about a file: its crate, its target folder and its new file name. Where that row
 stands under `src/` is the group file's answer, which `targetOf` gives, so a caller that names a folder and writes no file
 reads the row alone.
 */
export type PlacementRowAnswer = {
  readonly row: PlacementRow;
  readonly rule: string;
};

/**
 Where the mover places one file, as one row, as several, or as the sentence that refuses it.

 `splitsInto` is an old folder index of a folder the data places into several target folders: the move replaces it with one
 index for each of them, so no reading of one file's place can name it as one file of one folder.

 `byItsOwnRules` is a sidecar no subject places, and a file that is no index, no test target's root and no sidecar: those
 take the placement their own module's rules name, which every caller reads with the order
 `layout-placement/README.md` gives.
 */
export type OneFilesPlacement =
  | PlacementRowAnswer
    | { readonly refusal: string; }
    | { readonly splitsInto: readonly string[]; }
    | { readonly byItsOwnRules: true; };

export { PlacementDataError, } from './native-source-folder-placement-placement-data-error.ts';
export {
  isIndex,
  isSidecar,
  moduleOfFile,
} from './native-source-folder-placement-the-names-of-a-file.ts';
export { readPlacementData, } from './native-source-folder-placement-reading-the-planning-data.ts';
export {
  readDecidedRows,
  readEveryDecidedRow,
} from './native-source-folder-placement-reading-the-decided-rows.ts';
export {
  pathDeclarationsIn,
  readPathDeclarations,
  readSourceFiles,
  theLastDeclarerOfEachName,
} from './native-source-folder-placement-reading-the-source-tree.ts';
export {
  targetFolderPath,
  targetPath,
} from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
export { sourceFolderTargetsOf, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
export { indexTargetFoldersOf, } from './native-source-folder-placement-the-target-folders-of-an-index.ts';
export { placementRowOfOneFile, } from './native-source-folder-placement-one-files-placement.ts';
export {
  carriedLinesOf,
  preamblesOf,
} from './native-source-folder-placement-the-modules-an-old-index-declares.ts';
export { splitIndex, } from './native-source-folder-placement-splitting-a-folders-index.ts';
export { placeSourceFiles, } from './native-source-folder-placement-placing-a-folders-files.ts';
