/**
 The records, the options and the plan shape the source-folder mover reads, writes and reports.

 Every type here is the module's own vocabulary, shared by the siblings that read a placement, plan a move, rewrite a path
 and report what a move did; the module file `native-source-folder-move.ts` re-exports the ones it has always answered.
 */

import {
  rename,
} from 'node:fs/promises';
import type {
  FilePlacement,
  RefusedFile,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';

/**
 The two ends of one moved path, each relative to the crate's root.
 */
export type MovedPath = {
  /**
   The path the file stood at, as in `src/lock/mod.rs`.
   */
  readonly from: string;
  /**
   The path the file stands at now.
   */
  readonly to: string;
};

/**
 One file whose text the move rewrote, with the lines it changed.
 */
export type RewrittenFile = {
  /**
   The path under the crate's root, after the move where the file moved.
   */
  readonly path: string;
  /**
   The one-based numbers of the lines whose text changed.
   */
  readonly lines: readonly number[];
};

/**
 One line the move added to the folder rule's allow list, with the proof the decision at 2026-12-07T20:28:39-05:00 owes.
 */
export type AddedAllowLine = {
  /**
   The line as it now stands.
   */
  readonly line: string;
  /**
   The files that make the use, named as the tree held them before the move.
   */
  readonly usedBy: readonly string[];
  /**
   Where the same use stood before the move.
   */
  readonly stoodBefore: readonly string[];
};

/**
 What the move did to `layout-allow-list/folder-rule.txt`.
 */
export type AllowListReport = {
  /**
   The file the report is about.
   */
  readonly path: string;
  /**
   The line count before the move.
   */
  readonly beforeLines: number;
  /**
   The line count after the move.
   */
  readonly afterLines: number;
  /**
   The count of each first word before the move.
   */
  readonly beforeByFirstWord: Readonly<Record<string, number>>;
  /**
   The count of each first word after the move.
   */
  readonly afterByFirstWord: Readonly<Record<string, number>>;
  /**
   Each line whose key named the moved folder, with the keys it stands under now.
   */
  readonly renamed: readonly {
    readonly from: string;
    readonly to: readonly string[]
  }[];
  /**
   Each line the move emptied, whose finding the move's own link or rename answered.
   */
  readonly deleted: readonly string[];
  /**
   Each line the move wrote with the file pair that proves its use stood before it; a `uses` line's first replacement
   is reported under `renamed` instead.
   */
  readonly added: readonly AddedAllowLine[];
};

/**
 One field a move widens, with the type whose visibility it takes.
 */
export type WidenedField = {
  /**
   The declaring file's path under the crate's root before the move.
   */
  readonly file: string;
  /**
   The one-based line the field stands on.
   */
  readonly line: number;
  /**
   The type the field belongs to.
   */
  readonly type: string;
};

/**
 One item a move widens from `pub(super)` or `pub(in ...)` to `pub(crate)`, with the user that reaches it from another
 target folder after the move.
 */
export type Widened = {
  /**
   The declaring file's path under the crate's root before the move.
   */
  readonly file: string;
  /**
   The one-based line the declaration stands on.
   */
  readonly line: number;
  /**
   The item's name.
   */
  readonly item: string;
  /**
   The user's path under the crate's root, as the proof read it.
   */
  readonly usedBy: string;
  /**
   The folder the user stands in after the move.
   */
  readonly folder: string;
};

/**
 What one target folder's index carries, and the order the block and the index give.
 */
export type IndexReport = {
  /**
   The index file, under the crate's root.
   */
  readonly path: string;
  /**
   The files the target tree's block lists, in the block's order.
   */
  readonly blockOrder: readonly string[];
  /**
   The files the index lists, in the order it lists them.
   */
  readonly writtenOrder: readonly string[];
  /**
   Whether the move wrote the file list, which it does only when the moved list was wrong.
   */
  readonly wroteList: boolean;
  /**
   The folder's job sentence, as the target tree's block gives it.
   */
  readonly jobSentence?: string;
  /**
   The block's `uses/` row, or nothing when the block has none.
   */
  readonly usesRow?: readonly string[];
};

/**
 What one move did, for the caller to print.
 */
export type MoveReport = {
  /**
   Whether this was a dry run, which writes nothing and commits nothing.
   */
  readonly dryRun: boolean;
  /**
   What the move does with the crate's source root's own level, or nothing when it leaves the level where it is.

   A move that places a file under a shelf takes the level once, and every entry of the source root's folder moves up with
   it, so a person reading a dry run is told how many entries that is before anything moves.
   */
  readonly levelTake?: { readonly entries: number; };
  /**
   Whether every file of the folder already stands at the whole path its row gives it, so nothing moved.
   */
  readonly nothingToMove: boolean;
  /**
   The source folder's path under `src/`.
   */
  readonly sourceFolder: string;
  /**
   The target folders the moved files went to.
   */
  readonly targetFolders: readonly string[];
  /**
   Every placed file, with the rule that placed it.
   */
  readonly placements: readonly FilePlacement[];
  /**
   Every file the data placed nothing for.
   */
  readonly refused: readonly RefusedFile[];
  /**
   Every path the move renamed, each old path beside the new one.
   */
  readonly moved: readonly MovedPath[];
  /**
   Every file outside the moved folder whose text the move rewrote.
   */
  readonly rewritten: readonly RewrittenFile[];
  /**
   What the folder rule's allow list did.
   */
  readonly allowList?: AllowListReport;
  /**
   The published-name list's line count and the keys the move renamed in it.
   */
  readonly itemList?: {
    readonly path: string;
    readonly lines: number;
    readonly renamed: number
  };
  /**
   What each target folder's index carries.
   */
  readonly index: readonly IndexReport[];
  /**
   Every target folder an index's splitting reported without refusing the folder, in the module's own words.

   A target folder whose sentence no record holds refuses the folder instead, and its sentence stands in `refused`.
   */
  readonly reportedTargetFolders: readonly string[];
  /**
   Each index one source folder's index was split into, with the path the move writes it at and the lines it carries.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /**
   Every path the move removes, which is the old index each split replaced.
   */
  readonly removed: readonly string[];
  /**
   Every Rust file the move formatted after rewriting it and before the check command, in code unit order.
   */
  readonly formatted: readonly string[];
  /**
   Every item the move widened, each with the proof that a user reaches it from another target folder.
   */
  readonly widened: readonly Widened[];
  /**
   Every field the move widened, each with the type whose visibility it takes: an upper bound, because a field's users
   are reached through the value of its type and no path names a field.
   */
  readonly widenedFields: readonly WidenedField[];
  /**
   What the widening adds: the lines it writes, how many of them stand in files only tests compile, and the fields it
   widens, which is an upper bound.
   */
  readonly widening: {
    readonly lines: number;
    readonly outsideTests: number;
    readonly fields: number
  };
  /**
   The commit the move started from, which every path it writes is put back to when it stops.
   */
  readonly startCommit?: string;
  /**
   The check the move ran after writing and before committing, and its exit status.
   */
  readonly check?: {
    readonly command: string;
    readonly exitCode: number
  };
  /**
   The commit the move made, its message, its pathspecs and the hash the wrapper answered.
   */
  readonly commit?: {
    readonly message: string;
    readonly paths: readonly string[];
    readonly hash: string
  };
};

/**
 What the mover refuses on, which no later step of the same run mends.
 */
export class SourceFolderMoveRefusalError extends Error {
  /**
   Names the file or the line the move refused, and what is wrong with it.

 @param message - the refusal, naming the file and what is wrong
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'SourceFolderMoveRefusalError';
  }
}

/**
 What the move was told to do.
 */
export type MoveOptions = {
  /**
   The crate's root, which is `package/git-policy/cli`.
   */
  readonly crateRoot: string;
  /**
   The repository's root, which is the folder `git` runs in and the commit's paths are relative to.
   */
  readonly repositoryRoot: string;
  /**
   The source folder's path under `src/`, as in `lock`.
   */
  readonly sourceFolder: string;
  /**
   The files of that folder the move takes out of it, each a path under `src/`, and nothing to take the whole folder.

   A move of some files leaves the rest of the folder standing where it is, so its index keeps its top doc, its links keep
   the folders its remaining files use, and a folder left with no file at all goes with its index.
   */
  readonly files?: readonly string[];
  /**
   The planning data's file.
   */
  readonly dataPath: string;
  /**
   The folder of decided rows.
   */
  readonly decidedPath: string;
  /**
   The target tree's file-by-file page, whose block gives each index's sentence and the block's order.
   */
  readonly targetTreeFilesPath: string;
  /**
   Whether to print what the move would do and write nothing.
   */
  readonly dryRun: boolean;
  /**
   The command to run after writing and before committing, or nothing to run none.
   */
  readonly checkCommand?: string;
  /**
   The commit message, which a real run owes and a dry run ignores.
   */
  readonly message?: string;
  /**
   The file naming the crates the split lifts and the ones that fold into the program.
   */
  readonly liftsPath?: string;
  /**
   The file naming the shelf each target folder stands under, which the move places a folder by.
   */
  readonly groupPath?: string;
  /**
   Folders beside the crate whose TypeScript and `mise.toml` name source paths, each read for rewrites.
   */
  readonly besideTheCrate?: readonly string[];
  /**
   The environment each `git` command of the move runs with, which a fixture names and a real move leaves alone.
   */
  readonly gitEnvironment?: NodeJS.ProcessEnv;
};

/**
 One file of a target folder after the move: its name, the module it declares and its rewritten text.
 */
export type TargetFolderFile = {
  /**
   The file's own name, as the folder's list spells it.
   */
  readonly name: string;
  /**
   The module the file declares after the move.
   */
  readonly module: string;
  /**
   The file's text after the move, which the dependency order reads.
   */
  readonly text: string;
};

/**
 One target folder's block in `cli-git-source-layout-target-tree-files.md`.
 */
export type TargetBlock = {
  /**
   The folder's job sentence, as the block's `(new folder of this round: ...)` line writes it.
   */
  readonly jobSentence?: string;
  /**
   The folders the block's `uses/` row names, or nothing when the block has none.
   */
  readonly usesRow?: readonly string[];
  /**
   The files the block lists, in the block's own order, each with the sentence its row carries.
   */
  readonly files: readonly {
    readonly name: string;
    readonly sentence: string
  }[];
};

/**
 One textual rewrite of a path that names a moved file or the moved folder.
 */
export type PathRewrite = {
  /**
   The old path as a line writes it.
   */
  readonly from: string;
  /**
   The new path it stands for.
   */
  readonly to: string;
  /**
   Whether the old path is a folder's own path, which stands only where the path ends.

   A longer path beneath the folder names another folder, which this move may carry nowhere: a line naming
   `src/merge/word_merge_corpus/` names a folder that stays when `merge/`'s own files leave, so rewriting it there
   writes a path nothing stands at.
   */
  readonly aWholePath?: boolean;
  /**
   Whether the new path is every target folder the folder's files stand in, which is a reader's sentence and no
   program's.

   A page says where a reader finds a folder's files, so it names each of them. A program's own source, a task's file and
   a ledger name a folder as a place, and a list of them is no path a program or a person can use, so each keeps the path
   it wrote.
   */
  readonly aListOfEveryTargetFolder?: boolean;
};

/**
 One folder a move carries away, and the paths its files' folders stand at after the move.

 A folder's own name is what a file writes as a path segment (`testing/`), as a module segment (`crate::testing::x`) or as
 a quoted word (`'testing'`), and a move rewrites the paths it knows. A file that writes two of those spellings names two
 places for one folder, which the move refuses rather than half rewrites (`spellingsThatDisagree`).
 */
export type CarriedFolder = {
  /**
   The folder's own name before the move, as in `lock`.
   */
  readonly from: string;
  /**
   The folder's own path under the crate's `src/` before the move, as in
   `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`, which a `crate::` path spells it by.
   */
  readonly pathUnderSrc: string;
  /**
   Every path its files' folders stand at after the move, each from the crate's root, as in `src/locks/lock_index/`.
   */
  readonly to: readonly string[];
  /**
   Every old path the move rewrites that stands under this folder, which is how a file is read as naming it.
   */
  readonly under: readonly string[];
};

/**
 One `uses/` link a move writes at a path no link stood at, pointing at one folder of the crate.
 */
export type MadeLink = {
  /**
   The link's own path under the crate's root, as in `src/native/the_lock/uses/testing`.
   */
  readonly path: string;
  /**
   The folder it points at, as its path under `src/`, as in `native/testing`.
   */
  readonly to: string;
};

/**
 Every text the move writes, worked out before anything on disk changes.
 */
export type WritePlan = {
  /**
   The crate's source root under `src/`, which every path the plan holds stands under.
   */
  readonly sourceRoot: string;
  /**
   Whether this plan also takes the source root's own level, which every link's target follows.
   */
  readonly levelTake: boolean;
  /**
   The path under `src/` each target folder has after the move, which a link's new name names.
   */
  readonly folderPaths: ReadonlyMap<string, string>;
  /**
   Every path the move renames, both ends, files and links.
   */
  readonly moved: readonly MovedPath[];
  /**
   Every file outside the moved folder whose text was rewritten, with the lines that changed.
   */
  readonly rewritten: readonly RewrittenFile[];
  /**
   Every file's new text, keyed by the path under the crate's root after the move.
   */
  readonly texts: ReadonlyMap<string, string>;
  /**
   The allow list's new text and what it reports.
   */
  readonly allowList?: {
    readonly path: string;
    readonly text: string;
    readonly report: AllowListReport
  };
  /**
   The published-name list's new text and what it reports.
   */
  readonly itemList?: {
    readonly path: string;
    readonly text: string;
    readonly lines: number;
    readonly renamed: number
  };
  /**
   What each target folder's index carries.
   */
  readonly index: readonly IndexReport[];
  /**
   Each index one source folder's index was split into, with the target path the level take leaves it and the lines it
   carries, so a person reads every target folder before anything moves.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /**
   Every path the move removes, which is the old index a split replaced.
   */
  readonly removed: readonly string[];
  /**
   Every `uses/` link the move writes beside the links it renames, each at a path no link stood at.

   A move of some files out of a folder that keeps standing writes the target folder's links beside the links the folder
   keeps, where a folder's move renames its links away because its folder goes.
   */
  readonly linksMade: readonly MadeLink[];
  /**
   Every `uses/` link the move removes, because no file of the folder that keeps standing uses it any more.
   */
  readonly removedLinks: readonly string[];
  /**
   Every item the move widened, each with the proof that a user reaches it from another target folder.
   */
  readonly widened: readonly Widened[];
  /**
   Every field the move widened, each with the type whose visibility it takes: an upper bound, because a field's users
   are reached through the value of its type and no path names a field.
   */
  readonly widenedFields: readonly WidenedField[];
  /**
   What the widening adds: the lines it writes, how many of them stand in files only tests compile, and the fields it
   widens, which is an upper bound.
   */
  readonly widening: {
    readonly lines: number;
    readonly outsideTests: number;
    readonly fields: number
  };
  /**
   The page the top docs of the indexes a split replaced are appended to, with its new text and what it reports, and
   nothing when this move replaces no index.
   */
  readonly oldTopDocs?: {
    readonly path: string;
    readonly text: string;
    readonly paragraphs: number
  };
  /**
   Every folder this move carries away, which every file it writes is asked about before the write: a file that names
   one of them two ways is refused rather than written half rewritten.
   */
  readonly carried: readonly CarriedFolder[];
  /**
   The path pairs this move rewrites, which a file that writes one of them another way is refused over.
   */
  readonly rewrites: readonly PathRewrite[];
  /**
   The names of the source folders that stand inside the moved folder, which a `crate::` path names rather than the folder
   itself and which this move carries no part of, so no file is refused for keeping one of them.
   */
  readonly childFolders: ReadonlySet<string>;
};

/**
 One step of a move that a stop must undo, recorded as the step is made.
 */
export type UndoStep =
  | {
    /**
     A file the move renamed, which a stop renames back.
     */
    readonly kind: 'rename';
    /**
     The path the file stood at.
     */
    readonly from: string;
    /**
     The path the file stands at now.
     */
    readonly to: string;
  }
    | {
    /**
     A file's text the move wrote, which a stop writes back.
     */
      readonly kind: 'write';
    /**
     The path the move wrote.
     */
      readonly path: string;
    /**
     The text the path held before the write.
     */
      readonly before: string;
    }
    | {
    /**
     A file the move created, which a stop removes.
     */
      readonly kind: 'write-created';
    /**
     The path the move created.
     */
      readonly path: string;
    }
    | {
    /**
     A `uses/` link the move made under a new name, which a stop recreates under the old one.
     */
      readonly kind: 'link';
    /**
     The path the link stood at.
     */
      readonly from: string;
    /**
     The path the link stands at now.
     */
      readonly to: string;
    /**
     The folder the link pointed at before the move.
     */
      readonly target: string;
    }
    | {
    /**
     A folder the move made, which a stop removes when it holds nothing.
     */
      readonly kind: 'folder-made';
    /**
     The folder's path under the crate's root.
     */
      readonly path: string;
    }
    | {
    /**
     A folder the move emptied and removed, which a stop makes again.
     */
      readonly kind: 'folder-removed';
    /**
     The folder's path under the crate's root.
     */
      readonly path: string;
    }
    | {
    /**
     A `uses/` link the move wrote where no link stood, which a stop removes.
     */
      readonly kind: 'link-made';
    /**
     The link's path under the crate's root.
     */
      readonly path: string;
    }
    | {
    /**
     A `uses/` link the move removed, which a stop writes again with the target it held.
     */
      readonly kind: 'link-removed';
    /**
     The link's path under the crate's root.
     */
      readonly path: string;
    /**
     The target the link held, as the link itself spells it.
     */
      readonly target: string;
    };

/**
 The sentinel of a step Git answered nothing for, which no caller reads as an answer.
 */
export const NO_GIT_ANSWER: unique symbol = Symbol('git command that answered nothing at all');

/**
 What a stop put back.
 */
export type UndoAnswer = {
  /**
   Every path the stop put back, in the order it put them back.
   */
  readonly paths: readonly string[];
  /**
   What Git answered for the index, or the sentinel `NO_GIT_ANSWER` when nothing was staged.
   */
  readonly index: string | typeof NO_GIT_ANSWER;
};

/**
 The page that keeps the top docs of the folder indexes the move replaced, under the crate's root.
 */
export const OLD_TOP_DOCS_PAGE = 'doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md';

/**
 The marker the planning data writes as a target for an item a named code change takes away, which places nothing.
 */
export const THE_REMOVED_ITEM_MARKER = '(removed)';

/**
 The stem of this tool's own files under the crate's `bin` folder, which a move of the crate's folders reads and rewrites no
 path in.

 The tool is one module split across the siblings named `native-source-folder-move-<what it holds>.ts`, and its unit test
 file stands beside them: every file of that family holds sentences about the crate that are the tool's own rather than a
 program's references to it. Its source spells the paths a move met as its TSDoc examples, and its unit test file spells
 the folders and crate paths of the made-up crates its controls build. A folder name any of them holds is fixture text or
 an example, and a move rewrites no path in one, so every file the stem names stands exactly as it is.
 */
export const THIS_TOOLS_OWN_FILE_STEM = 'native-source-folder-move';

/**
 The file-keyed mover's own unit test file under `bin`, which a move of the crate's folders also leaves unrewritten.

 Like the folder-keyed mover's unit test file, its fixture strings spell the folders and `crate::` paths of made-up crates
 rather than references to this crate, so a sweep must not rewrite paths inside it.
 */
export const THE_FILE_KEYED_MOVERS_TEST_FILE = 'native-source-file-move.unit.test.ts';

/**
 How many paths a refusal names before it counts the rest.
 */
export const PATHS_NAMED_IN_A_REFUSAL = 5;

/**
 The suffixes of the files a move reads, which end the path a run of quoted segments writes.

 `filesToRewrite` reads the crate's `.rs` and `.txt` sources, its `.json` data, and the `.toml` and `.md` files beside
 them; a run whose last segment ends at one of these writes a file.
 */
export const THE_FILE_SUFFIXES_A_MOVE_READS = [
  '.json',
  '.md',
  '.rs',
  '.toml',
  '.txt',
] as const;

/**
 The characters one `///` line may carry between its marker and its end, so the whole line stays under 120.

 The marker is `/// `, three slashes and the space the doc form needs, so the text a line carries is 116 characters.
 */
export const DOC_LINE_TEXT_LIMIT = 116;

/**
 What one line of the folder rule's allow list is rewritten with: the line itself, the move's records, and the two readings of
 the sources.
 */
export type AllowLineOptions = {
  /**
   The line as the list writes it, one of the words the rule reads.
   */
  readonly line: string;
  /**
   The old folder's name, which is the last segment of its path under \`src/\`.
   */
  readonly oldFolder: string;
  /**
   The source folder's path under \`src/\`, as in \`lock\`.
   */
  readonly sourceFolder: string;
  /**
   Every placed file, with the rule that placed it.
   */
  readonly placements: readonly FilePlacement[];
  /**
   Every \`uses/\` link the move renames.
   */
  readonly links: readonly MovedPath[];
  /**
   Every source file's text before the move, keyed by the path under the crate's root.
   */
  readonly oldSourceText: ReadonlyMap<string, string>;
  /**
   Every source file's text after the move, keyed by the path under the crate's root before the move.
   */
  readonly newSourceText: ReadonlyMap<string, string>;
  /**
   The path under \`src/\` each target folder has after the move.
   */
  readonly folderPaths: ReadonlyMap<string, string>;
  /**
   The segments each target folder is named by after the move.
   */
  readonly modulePaths: ReadonlyMap<string, string>;
  /**
   The crate's root, which is \`package/git-policy/cli\`.
   */
  readonly crateRoot: string;
  /**
   The crate's source root under \`src/\`.
   */
  readonly sourceRoot: string;
  /**
   The group record: the shelf each target folder stands under.
   */
  readonly group: TheGroupOfEachTargetFolder;
  /**
   Each index the folder's own index was split into.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /**
   Whether this move also takes the source root's own level.
   */
  readonly levelTake: boolean;
};

/**
 What one branch of the allow list's reading is handed: the line's own words, the old folder's path as the list spells it, and
 the folders the move writes.
 */
export type AllowLineContext = AllowLineOptions & {
  /**
   The line's words, split on single spaces.
   */
  readonly words: readonly string[];
  /**
   The old folder's path as the allow list spells it, which is \`src/\` and the folder's path under \`src/\`.
   */
  readonly oldPath: string;
  /**
   The line's second word, which each kind of line reads as its folder or its file.
   */
  readonly second: string;
  /**
   The target folders this move writes, each once.
   */
  readonly eachTarget: readonly string[];
  /**
   The folders each target folder's moved files use after the move.
   */
  readonly usedByTarget: ReadonlyMap<string, ReadonlySet<string>>;
};

/**
 The lines one allow-list line becomes.
 */
export type AllowLineAnswer = {
  /**
   The lines the list keeps.
   */
  readonly lines: readonly string[];
  /**
   Each line the fan-out adds, with the file pair that proves it.
   */
  readonly added: readonly AddedAllowLine[];
};

/**
 The sentinel of a line no branch of the allow list's reading answers, which the list keeps as it stands.
 */
export const NO_ALLOW_LINE_ANSWER: unique symbol = Symbol('every reading of the line answered none');

/**
 The sentinel of a path no file of the crate stands at when a move reads it.
 */
export const NO_FILE_AT_THE_PATH: unique symbol = Symbol('the read found nothing there');
