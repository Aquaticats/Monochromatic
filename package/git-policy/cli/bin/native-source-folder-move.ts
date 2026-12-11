/**
 Move one source folder of this crate into the target folders the placement data names, and bring every path with it.

 Round 7 of the crate split moves every source file of `src` into a target folder, and the project decided on
 2026-12-07T19:51:43-05:00 that a tool makes each move rather than a person
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement table and one mover").
 This module is that tool's writing half: `bin/native-source-folder-placement.ts` decides where each file goes, and this
 one moves the files, rewrites every path that names the folder, writes the target folders' indexes, rewrites the two
 lists the layout rules and the published surface read, and makes the folder's one commit.

 The ten kinds of change a move makes are the ten the hand move of `src/native/zfs_compatibility_gate/` into
 `src/the_zfs_kernel_gate/` measured (`1a3fe5a33e` against `0ee04cbb5a`): the moved files and their sidecars, the
 folder's index, `src/lib.rs`, every `crate::<folder>::<module>` path in `use` trees and bodies, the `super::`
 paths between files that end in different folders, the `uses/` links, the two lists under `layout-allow-list/`, the
 published-name list, the planted-control tables and the paths in `mise.toml` and `e2e/`, and the two release documents.

 What the tool refuses, and the sentence it refuses with: a file no row and no rule places, a target path that already
 holds a file, two source files that would end at one target name, a line of a folder's index that the splitting module
 cannot split, a target folder no record gives a sentence for, an allow-list line the move would add without the file
 pair that proves the use stood before, and a file that writes one moved path two ways, whose refusals name the file and
 both spellings (`spellingsThatDisagree`).

 The tool writes an index's file list only where the moved list names a file the folder no longer holds, leaves a file
 out, or lists a file before a file it uses. The order it writes is then the dependency order the top-doc rule reads,
 and the block's own order is reported beside it. The block's folder job sentence is reported too; the index keeps the
 hand-written top doc that says the same job at greater length.

 A folder whose files go to several target folders keeps no index of its own: the splitting module
 (`bin/native-one-index-per-target-folder.ts`) answers one index for each target folder that receives a module of it, and
 the move writes each one where its folder holds none, merges the carried `mod` lines, `use` items and list entries into
 an index that already stands, and removes the old `mod.rs` in the same commit. A path that named an item through the old
 index's re-exports takes the folder that now carries it. The old index's `What:`/`Why:` paragraph is carried into no new
 index, and the move appends it, under the old folder's path and the commit, to
 `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md`, so no sentence of an old index is lost
 (`doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`).

 A move is whole or undone: before its first write it refuses, naming them, the paths Git reports an uncommitted change
 in; it records every write it makes, and a stop after the first write puts exactly those paths back to the commit it
 started from, says how many and which, and leaves every other path as it stands (`UndoLog`). After it rewrites a file's
 paths and before the check command, it formats every Rust file it wrote with `rustfmt`, so no move leaves an import out
 of order. The program crate's name, the crate's source root and its edition are read from the planning data, the
 libraries file and `Cargo.toml` (`bin/native-source-layout.ts`), never typed here. The two commands that start it are
 `bin/native-move-source-folder.ts` for one folder and `bin/native-move-every-source-folder.ts` for every folder the data
 places.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  existsSync,
  statSync,
} from 'node:fs';
import type {
  Dirent,
} from 'node:fs';
import {
  mkdir,
  readdir,
  readFile,
  readlink,
  rename,
  rmdir,
  symlink,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  carriedItemsOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import type {
  DeclaredModulePlacement,
} from './native-one-index-per-target-folder-parts.ts';
import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import {
  reexportedNamesOf,
} from './native-one-index-per-target-folder-reading-the-reexports.ts';
import {
  oneIndexPerTargetFolder,
} from './native-one-index-per-target-folder.ts';
import {
  type FilePlacement,
  type FolderTarget,
  type PlacementAnswer,
  type PlacementData,
  type PlacementRow,
  type RefusedFile,
  type RetiredIndexTopDoc,
  type SourceFile,
  type SplitIndexPlacement,
  placeSourceFiles,
  carriedLinesOf,
  preamblesOf,
  readEveryDecidedRow,
  readPlacementData,
  readSourceFiles,
  splitIndex,
} from './native-source-folder-placement.ts';
import {
  type SourceLayout,
  readSourceLayout,
} from './native-source-layout.ts';
import { underSourceRoot, } from './source-root-paths.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';

export type { SourceLayout, } from './native-source-layout.ts';
import { reexportedItemsOf, } from './native-one-index-per-target-folder-carrying-the-lines.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 Every item and field a move widens, and the counts the dry run prints for them.

 @param options - the crate's root and the files the move places

 @returns the items widened, the fields widened and the three counts

 @example
 ```ts
 const widening = await wideningOfTheMove({ crateRoot, placements });
 ```
 */
async function wideningOfTheMove({ crateRoot, placements, movedSources, }: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly movedSources?: ReadonlySet<string> | undefined;
},): Promise<{
  readonly widened: readonly Widened[];
  readonly widenedFields: readonly WidenedField[];
  readonly widening: { readonly lines: number; readonly outsideTests: number; readonly fields: number; };
}> {
  const answer: { readonly widened: readonly Widened[]; readonly fields: readonly WidenedField[]; } = await wideningsOf({
    crateRoot,
    placements,
    ...(movedSources === undefined ? {} : { movedSources, }),
  },);
  return {
    widened: answer.widened,
    widenedFields: answer.fields,
    widening: wideningSummaryOf({
      widened: answer.widened,
      widenedFields: answer.fields,
    },),
  };
}

/**
 What a move's widening adds, counted: its lines, how many stand in files only tests compile, and its fields.

 A file only tests compile is read by the crate's own names for one: a file whose name ends in `_tests.rs` or `_test.rs`,
 or one standing in a folder named `tests`.

 @param options - the items and fields widened

 @returns the three counts the run prints

 @example
 ```ts
 const summary = wideningSummaryOf({ widened, widenedFields });
 ```
 */
function wideningSummaryOf({ widened, widenedFields, }: {
  readonly widened: readonly Widened[];
  readonly widenedFields: readonly WidenedField[];
},): { readonly lines: number; readonly outsideTests: number; readonly fields: number; } {
  return {
    lines: widened.length,
    outsideTests: widened.filter(function outsideTests(one): boolean {
      const at: readonly string[] = one.file.split('/',);
      const name: string = at.at(-1,) ?? '';
      return !(name.endsWith('_tests.rs',) || name.endsWith('_test.rs',) || at.includes('tests',));
    },).length,
    fields: widenedFields.length,
  };
}

/**
 The page that keeps the top docs of the folder indexes the move replaced, under the crate's root.
 */
const OLD_TOP_DOCS_PAGE = 'doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md';

/**
 The marker the planning data writes as a target for an item a named code change takes away, which places nothing.
 */
const THE_REMOVED_ITEM_MARKER = '(removed)';

/**
 This tool's own files under the crate's `bin` folder, which a move of the crate's folders reads and rewrites no path in.

 The three files hold sentences about the crate that are the tool's own rather than a program's references to it: its
 source spells the paths a move met as its TSDoc examples, and each unit test file spells the folders and crate paths of
 the made-up crates its controls build. A folder name one of them holds is fixture text or an example, and a move rewrites
 no path in any of them, so all three stand exactly as they are.

 The file-keyed move's own test file is here for the same reason as the folder-keyed one: a sweep of 2026-12-10 moved a
 folder of this crate and rewrote that fixture's `crate::testing::test_support` path, which named the fixture's own folder
 rather than this crate's, and left the fixture's controls reading a folder its data never placed.
 */
const THIS_TOOLS_OWN_FILES: readonly string[] = [
  'native-source-folder-move.ts',
  'native-source-folder-move.unit.test.ts',
  'native-source-file-move.unit.test.ts',
];

/**
 The two ends of one moved path, each relative to the crate's root.
 */
export interface MovedPath {
  /** The path the file stood at, as in `src/lock/mod.rs`. */
  readonly from: string;
  /** The path the file stands at now. */
  readonly to: string;
}

/**
 One file whose text the move rewrote, with the lines it changed.
 */
export interface RewrittenFile {
  /** The path under the crate's root, after the move where the file moved. */
  readonly path: string;
  /** The one-based numbers of the lines whose text changed. */
  readonly lines: readonly number[];
}

/**
 One line the move added to the folder rule's allow list, with the proof the decision at 2026-12-07T20:28:39-05:00 owes.
 */
export interface AddedAllowLine {
  /** The line as it now stands. */
  readonly line: string;
  /** The files that make the use, named as the tree held them before the move. */
  readonly usedBy: readonly string[];
  /** Where the same use stood before the move. */
  readonly stoodBefore: readonly string[];
}

/**
 What the move did to `layout-allow-list/folder-rule.txt`.
 */
export interface AllowListReport {
  /** The file the report is about. */
  readonly path: string;
  /** The line count before the move. */
  readonly beforeLines: number;
  /** The line count after the move. */
  readonly afterLines: number;
  /** The count of each first word before the move. */
  readonly beforeByFirstWord: Readonly<Record<string, number>>;
  /** The count of each first word after the move. */
  readonly afterByFirstWord: Readonly<Record<string, number>>;
  /** Each line whose key named the moved folder, with the keys it stands under now. */
  readonly renamed: readonly { readonly from: string; readonly to: readonly string[]; }[];
  /** Each line the move emptied, whose finding the move's own link or rename answered. */
  readonly deleted: readonly string[];
  /**
   Each line the move wrote with the file pair that proves its use stood before it; a `uses` line's first replacement
   is reported under `renamed` instead.
   */
  readonly added: readonly AddedAllowLine[];
}

/**
 One item a move widens from `pub(super)` or `pub(in ...)` to `pub(crate)`, with the user that reaches it from another
 target folder after the move.
 */
/**
 One field a move widens, with the type whose visibility it takes.
 */
export interface WidenedField {
  /** The declaring file's path under the crate's root before the move. */
  readonly file: string;
  /** The one-based line the field stands on. */
  readonly line: number;
  /** The type the field belongs to. */
  readonly type: string;
}

export interface Widened {
  /** The declaring file's path under the crate's root before the move. */
  readonly file: string;
  /** The one-based line the declaration stands on. */
  readonly line: number;
  /** The item's name. */
  readonly item: string;
  /** The user's path under the crate's root, as the proof read it. */
  readonly usedBy: string;
  /** The folder the user stands in after the move. */
  readonly folder: string;
}

/**
 What one target folder's index carries, and the order the block and the index give.
 */
export interface IndexReport {
  /** The index file, under the crate's root. */
  readonly path: string;
  /** The files the target tree's block lists, in the block's order. */
  readonly blockOrder: readonly string[];
  /** The files the index lists, in the order it lists them. */
  readonly writtenOrder: readonly string[];
  /** Whether the move wrote the file list, which it does only when the moved list was wrong. */
  readonly wroteList: boolean;
  /** The folder's job sentence, as the target tree's block gives it. */
  readonly jobSentence: string | undefined;
  /** The block's `uses/` row, or nothing when the block has none. */
  readonly usesRow: readonly string[] | undefined;
}

/**
 What one move did, for the caller to print.
 */
export interface MoveReport {
  /** Whether this was a dry run, which writes nothing and commits nothing. */
  readonly dryRun: boolean;
  /**
   What the move does with the crate's source root's own level, or nothing when it leaves the level where it is.

   A move that places a file under a shelf takes the level once, and every entry of the source root's folder moves up with
   it, so a person reading a dry run is told how many entries that is before anything moves.
   */
  readonly levelTake: { readonly entries: number; } | undefined;
  /** Whether every file of the folder already stands at the whole path its row gives it, so nothing moved. */
  readonly nothingToMove: boolean;
  /** The source folder's path under `src/`. */
  readonly sourceFolder: string;
  /** The target folders the moved files went to. */
  readonly targetFolders: readonly string[];
  /** Every placed file, with the rule that placed it. */
  readonly placements: readonly FilePlacement[];
  /** Every file the data placed nothing for. */
  readonly refused: readonly RefusedFile[];
  /** Every path the move renamed, each old path beside the new one. */
  readonly moved: readonly MovedPath[];
  /** Every file outside the moved folder whose text the move rewrote. */
  readonly rewritten: readonly RewrittenFile[];
  /** What the folder rule's allow list did. */
  readonly allowList: AllowListReport | undefined;
  /** The published-name list's line count and the keys the move renamed in it. */
  readonly itemList: { readonly path: string; readonly lines: number; readonly renamed: number; } | undefined;
  /** What each target folder's index carries. */
  readonly index: readonly IndexReport[];
  /**
   Every target folder an index's splitting reported without refusing the folder, in the module's own words.

   A target folder whose sentence no record holds refuses the folder instead, and its sentence stands in `refused`.
   */
  readonly reportedTargetFolders: readonly string[];
  /** Each index one source folder's index was split into, with the path the move writes it at and the lines it carries. */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /** Every path the move removes, which is the old index each split replaced. */
  readonly removed: readonly string[];
  /** Every Rust file the move formatted after rewriting it and before the check command, in code unit order. */
  readonly formatted: readonly string[];
  /** Every item the move widened, each with the proof that a user reaches it from another target folder. */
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
  readonly widening: { readonly lines: number; readonly outsideTests: number; readonly fields: number; };
  /** The commit the move started from, which every path it writes is put back to when it stops. */
  readonly startCommit: string | undefined;
  /** The check the move ran after writing and before committing, and its exit status. */
  readonly check: { readonly command: string; readonly exitCode: number; } | undefined;
  /** The commit the move made, its message, its pathspecs and the hash the wrapper answered. */
  readonly commit: { readonly message: string; readonly paths: readonly string[]; readonly hash: string; } | undefined;
}

/**
 What the mover refuses on, which no later step of the same run mends.
 */
export class SourceFolderMoveRefusal extends Error {
  /**
   Names the file or the line the move refused, and what is wrong with it.

   @param message - the refusal, naming the file and what is wrong
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'SourceFolderMoveRefusal';
  }
}

/**
 What the move was told to do.
 */
export interface MoveOptions {
  /** The crate's root, which is `package/git-policy/cli`. */
  readonly crateRoot: string;
  /** The repository's root, which is the folder `git` runs in and the commit's paths are relative to. */
  readonly repositoryRoot: string;
  /** The source folder's path under `src/`, as in `lock`. */
  readonly sourceFolder: string;
  /**
   The files of that folder the move takes out of it, each a path under `src/`, and nothing to take the whole folder.

   A move of some files leaves the rest of the folder standing where it is, so its index keeps its top doc, its links keep
   the folders its remaining files use, and a folder left with no file at all goes with its index.
   */
  readonly files?: readonly string[] | undefined;
  /** The planning data's file. */
  readonly dataPath: string;
  /** The folder of decided rows. */
  readonly decidedPath: string;
  /** The target tree's file-by-file page, whose block gives each index's sentence and the block's order. */
  readonly targetTreeFilesPath: string;
  /** Whether to print what the move would do and write nothing. */
  readonly dryRun: boolean;
  /** The command to run after writing and before committing, or nothing to run none. */
  readonly checkCommand?: string | undefined;
  /** The commit message, which a real run owes and a dry run ignores. */
  readonly message?: string | undefined;
  /** The file naming the crates the split lifts and the ones that fold into the program. */
  readonly liftsPath?: string | undefined;
  /** The file naming the shelf each target folder stands under, which the move places a folder by. */
  readonly groupPath?: string | undefined;
  /** Folders beside the crate whose TypeScript and `mise.toml` name source paths, each read for rewrites. */
  readonly besideTheCrate?: readonly string[] | undefined;
  /** The environment each `git` command of the move runs with, which a fixture names and a real move leaves alone. */
  readonly gitEnvironment?: NodeJS.ProcessEnv | undefined;
}

/**
 One file of a target folder after the move: its name, the module it declares and its rewritten text.
 */
type TargetFolderFile = {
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
interface TargetBlock {
  /** The folder's job sentence, as the block's `(new folder of this round: ...)` line writes it. */
  readonly jobSentence: string | undefined;
  /** The folders the block's `uses/` row names, or nothing when the block has none. */
  readonly usesRow: readonly string[] | undefined;
  /** The files the block lists, in the block's own order, each with the sentence its row carries. */
  readonly files: readonly { readonly name: string; readonly sentence: string; }[];
}

/**
 One textual rewrite of a path that names a moved file or the moved folder.
 */
interface PathRewrite {
  /** The old path as a line writes it. */
  readonly from: string;
  /** The new path it stands for. */
  readonly to: string;
  /**
   Whether the old path is a folder's own path, which stands only where the path ends.

   A longer path beneath the folder names another folder, which this move may carry nowhere: a line naming
   `src/merge/word_merge_corpus/` names a folder that stays when `merge/`'s own files leave, so rewriting it there
   writes a path nothing stands at.
   */
  readonly aWholePath?: boolean | undefined;
  /**
   Whether the new path is every target folder the folder's files stand in, which is a reader's sentence and no
   program's.

   A page says where a reader finds a folder's files, so it names each of them. A program's own source, a task's file and
   a ledger name a folder as a place, and a list of them is no path a program or a person can use, so each keeps the path
   it wrote.
   */
  readonly aListOfEveryTargetFolder?: boolean | undefined;
}

/**
 One folder a move carries away, and the paths its files' folders stand at after the move.

 A folder's own name is what a file writes as a path segment (`testing/`), as a module segment (`crate::testing::x`) or as
 a quoted word (`'testing'`), and a move rewrites the paths it knows. A file that writes two of those spellings names two
 places for one folder, which the move refuses rather than half rewrites (`spellingsThatDisagree`).
 */
export interface CarriedFolder {
  /** The folder's own name before the move, as in `lock`. */
  readonly from: string;
  /**
   The folder's own path under the crate's `src/` before the move, as in
   `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`, which a `crate::` path spells it by.
   */
  readonly pathUnderSrc: string;
  /** Every path its files' folders stand at after the move, each from the crate's root, as in `src/locks/lock_index/`. */
  readonly to: readonly string[];
  /** Every old path the move rewrites that stands under this folder, which is how a file is read as naming it. */
  readonly under: readonly string[];
}

/**
 One `uses/` link a move writes at a path no link stood at, pointing at one folder of the crate.
 */
export interface MadeLink {
  /** The link's own path under the crate's root, as in `src/native/the_lock/uses/testing`. */
  readonly path: string;
  /** The folder it points at, as its path under `src/`, as in `native/testing`. */
  readonly to: string;
}

/**
 Every text the move writes, worked out before anything on disk changes.
 */
export interface WritePlan {
  /** The crate's source root under `src/`, which every path the plan holds stands under. */
  readonly sourceRoot: string;
  /** Whether this plan also takes the source root's own level, which every link's target follows. */
  readonly levelTake: boolean;
  /** The path under `src/` each target folder has after the move, which a link's new name names. */
  readonly folderPaths: ReadonlyMap<string, string>;
  /** Every path the move renames, both ends, files and links. */
  readonly moved: readonly MovedPath[];
  /** Every file outside the moved folder whose text was rewritten, with the lines that changed. */
  readonly rewritten: readonly RewrittenFile[];
  /** Every file's new text, keyed by the path under the crate's root after the move. */
  readonly texts: ReadonlyMap<string, string>;
  /** The allow list's new text and what it reports. */
  readonly allowList: { readonly path: string; readonly text: string; readonly report: AllowListReport; } | undefined;
  /** The published-name list's new text and what it reports. */
  readonly itemList: { readonly path: string; readonly text: string; readonly lines: number; readonly renamed: number; } | undefined;
  /** What each target folder's index carries. */
  readonly index: readonly IndexReport[];
  /**
   Each index one source folder's index was split into, with the target path the level take leaves it and the lines it
   carries, so a person reads every target folder before anything moves.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /** Every path the move removes, which is the old index a split replaced. */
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
  /** Every item the move widened, each with the proof that a user reaches it from another target folder. */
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
  readonly widening: { readonly lines: number; readonly outsideTests: number; readonly fields: number; };
  /**
   The page the top docs of the indexes a split replaced are appended to, with its new text and what it reports, and
   nothing when this move replaces no index.
   */
  readonly oldTopDocs: { readonly path: string; readonly text: string; readonly paragraphs: number; } | undefined;
  /**
   Every folder this move carries away, which every file it writes is asked about before the write: a file that names
   one of them two ways is refused rather than written half rewritten.
   */
  readonly carried: readonly CarriedFolder[];
  /** The path pairs this move rewrites, which a file that writes one of them another way is refused over. */
  readonly rewrites: readonly PathRewrite[];
  /**
   The names of the source folders that stand inside the moved folder, which a `crate::` path names rather than the folder
   itself and which this move carries no part of, so no file is refused for keeping one of them.
   */
  readonly childFolders: ReadonlySet<string>;
}

/**
 Reads one source folder's placement, with the two collisions a move refuses.

 A dry run answers the same placements and refusals a real run does, so a person reads the whole move before any file
 moves: every file with the rule that placed it, and every file nothing places.

 @param options - the crate's root, the folder's path under `src/`, and the data and decided rows

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 const answer = await readPlacement({ crateRoot: '/repo/package/git-policy/cli', sourceFolder: 'lock', dataPath, decidedPath });
 ```
 */
export async function readPlacement({ crateRoot, sourceFolder, dataPath, decidedPath, liftsPath, groupPath, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath?: string | undefined;
  readonly groupPath?: string | undefined;
},): Promise<PlacementAnswer> {
  const layout: SourceLayout = await readLayout({ crateRoot, dataPath, liftsPath, },);
  return readPlacementWith({
    crateRoot,
    sourceFolder,
    dataPath,
    decidedPath,
    layout,
    group: await readGroup({ crateRoot, groupPath, },),
  },);
}

/**
 Reads the record of the group file, from the path a caller names or the one beside the crate's placement rows.

 @param options - the crate's root and, or nothing for the file beside the crate's rows, the record's path

 @returns the shelves, the rows and the libraries the record holds

 @throws TheGroupOfEachTargetFolderError when the record cannot be read or breaks the shape a reading needs

 @example
 ```ts
 const group = await readGroup({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function readGroup({ crateRoot, groupPath, }: {
  readonly crateRoot: string;
  readonly groupPath?: string | undefined;
},): Promise<TheGroupOfEachTargetFolder> {
  return readGroupRecord({
    path: groupPath ?? join(
      crateRoot,
      'layout-placement',
      'the-group-of-each-target-folder.json',
    ),
  },);
}

/**
 Reads one source folder's placement with the two names the move must not type already read.

 @param options - the crate's root, the folder's path under `src/`, the data and decided rows, and the layout

 @returns the placements, the refusals and the target folders

 @throws PlacementDataError when the planning data cannot be read
 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 const answer = await readPlacementWith({ crateRoot, sourceFolder: 'lock', dataPath, decidedPath, layout });
 ```
 */
async function readPlacementWith({ crateRoot, sourceFolder, dataPath, decidedPath, layout, group, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
},): Promise<PlacementAnswer> {
  const data = await readPlacementData({ path: dataPath, },);
  const decided = await readEveryDecidedRow({ path: decidedPath, },);
  const read: { readonly files: readonly SourceFile[]; readonly declarations: ReadonlyMap<string, string>; } = await readSourceFiles({
    crateRoot,
    folder: sourceFolder,
  },);
  await refuseRowsThatPlaceNothing({
    crateRoot,
    data,
    sourceRoot: layout.sourceFolder,
  },);
  const answer: PlacementAnswer = placeSourceFiles({
    data,
    decided,
    folder: sourceFolder,
    files: read.files,
    declarations: read.declarations,
    group,
    programCrate: layout.programCrate,
    sourceFolder: layout.sourceFolder,
  },);
  refuseCollisions({
    crateRoot,
    answer,
  },);
  const standing: string | undefined = await aRetiredIndexWhoseChildStillStands({ crateRoot, answer, },);
  if (standing !== undefined) throw new SourceFolderMoveRefusal(standing,);
  return answer;
}

/**
 Every source file of one crate under `src/`, as a path under the crate's root.

 A move changes the tree, and a sweep is one process that moves folder after folder: the walk is made at every reading, so
 a row proved after one move is proved against the files where the tree holds them then, never against the tree the sweep
 met.

 @param options - the crate's root

 @returns each `.rs` file's path under the crate's root, in code unit order

 @example
 ```ts
 const files = await sourceFilesOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function sourceFilesOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<readonly string[]> {
  /**
   Each source file's path under the crate's root.
   */
  const files: string[] = [];
  for (const path of await sourceTreeFiles({ root: join(
    crateRoot,
    'src',
  ), },)) {
    if (!path.endsWith('.rs',)) continue;
    files.push(`src/${relative(
      join(
        crateRoot,
        'src',
      ),
      path,
    )}`,);
  }
  return files;
}

/**
 Refuses a row of the planning data that names one item of a module the crate no longer declares it in.

 A row keyed `<module>::<item>` places one item of a file rather than a file, and a round that moves the item into a file
 of its own leaves the row naming a module that declares nothing of that name. Such a row places nothing, and a tool that
 read it silently would report a folder moved while one item's row said nothing about where it went.

 A row whose own target names the removal marker is no such row: the data records the item as one a named change takes
 away, so nothing of it is left to place and there is no declaration to look for.

 @param options - the crate's root, the data and the source root's path under `src/`

 @throws SourceFolderMoveRefusal when a single-item row names an item no file of its module declares, naming each row and
 the file it looked in

 @example
 ```ts
 await refuseRowsThatPlaceNothing({ crateRoot: '/repo/package/git-policy/cli', data, sourceRoot: 'native' });
 ```
 */
async function refuseRowsThatPlaceNothing({ crateRoot, data, sourceRoot, }: {
  readonly crateRoot: string;
  readonly data: PlacementData;
  readonly sourceRoot: string;
}): Promise<void> {
  /**
   Every source file of the crate, which a single-item row's module is looked for among.
   */
  const files: readonly string[] = await sourceFilesOf({ crateRoot, },);
  /**
   Each row that places nothing, in the data's own key order.
   */
  const findings: string[] = [];
  for (const [key, target,] of data.itemPlacements) {
    /**
     A row the data marks as one a change takes away, which places nothing by its own record.
     */
    if (target === THE_REMOVED_ITEM_MARKER) continue;
    /**
     Where the key names one item of a module, and the item it names.
     */
    const singleItem: RegExpExecArray | null = /^(?<module>[^:]+)::(?<item>[A-Za-z_][A-Za-z0-9_]*)$/u.exec(key,);
    if (singleItem === null) continue;
    /**
     The module the key names, and the item.
     */
    const module: string = singleItem.groups?.['module'] ?? '';
    const item: string = singleItem.groups?.['item'] ?? '';
    /**
     The files the module could stand in: its own file and its own index, wherever they stand under the source root.
     */
    const candidates: readonly string[] = files.filter(function isThatModule(path): boolean {
      return path.endsWith(`/${module}.rs`,) || path.endsWith(`/${module}/mod.rs`,)
        || path === `src/${sourceRoot === '' ? '' : `${sourceRoot}/`}${module}.rs`;
    },);
    if (candidates.length === 0) {
      findings.push(`'${key}' names the module '${module}', and this crate holds no file of that module: the row places nothing`,);
      continue;
    }
    /**
     The declaration, as one of the item kinds a row can name.
     */
    const declaresItem: RegExp = new RegExp(
      `\\b(?:fn|struct|enum|trait|type|const|static|union|mod)\\s+${item}\\b`,
      'u',
    );
    /**
     The file the row was looked for in, and whether it declares the item.
     */
    let found = false;
    let looked = '';
    for (const path of candidates) {
      looked = path;
      if (declaresItem.test(await readFile(
        join(
          crateRoot,
          path,
        ),
        'utf8',
      ),)) {
        found = true;
        break;
      }
    }
    if (!found) {
      findings.push(`'${key}' names '${item}' in the module '${module}', and '${looked}' declares no such item: the row places nothing`,);
    }
  }
  if (findings.length === 0) return;
  throw new SourceFolderMoveRefusal(findings.join('\n',),);
}

/**
 Refuses a move from a tree whose source root or allow lists hold a path that differs from `HEAD` or stands untracked.

 A process killed at any instruction is ordinary here, and nothing runs after a kill: a move killed between its renames and
 its commit leaves a tree a later run would read as a finished move and pass over. So a move reads its tree only when the
 tree holds nothing of its own, and a refusal names the paths (the first few, and the count) and prints the commands that
 put them back.

 The paths read are the crate's own source root and its two allow lists: `layout-allow-list/folder-rule.txt` and
 `layout-allow-list/file-rule.txt`.

 @param options - the move's options and the source root's path under `src/`

 @throws SourceFolderMoveRefusal when Git reports a path of that tree, naming the paths and how to put them back

 @example
 ```ts
 await refuseDirtyTree({ options, sourceRoot: 'native' });
 ```
 */
export async function refuseDirtyTree({
  options,
  sourceRoot,
}: {
  readonly options: MoveOptions;
  readonly sourceRoot: string;
},): Promise<void> {
  /**
   The pathspecs a move reads its tree through.
   */
  const tree: readonly string[] = [
    join(
      options.crateRoot,
      'src',
      sourceRoot,
    ),
    join(
      options.crateRoot,
      'layout-allow-list',
      'folder-rule.txt',
    ),
    join(
      options.crateRoot,
      'layout-allow-list',
      'file-rule.txt',
    ),
  ].map(function underTheRepository(path): string {
    return relative(
      options.repositoryRoot,
      path,
    );
  },);
  /**
   What Git answers for the tree, one porcelain line for each path it reports.
   */
  const status: string = await git({
    options,
    args: [
      'status',
      '--porcelain',
      '--untracked-files=all',
      '--',
      ...tree,
    ],
  },);
  if (status === '') return;
  /**
   The paths Git reported, each as the path Git names it.
   */
  const paths: readonly string[] = porcelainPaths({ status, },);
  /**
   The paths a reader is shown, which is the first few and no more.
   */
  const shown: readonly string[] = paths.slice(
    0,
    PATHS_NAMED_IN_A_REFUSAL,
  );
  throw new SourceFolderMoveRefusal(
    [
      `the tree holds ${String(paths.length,)} paths with changes against HEAD, or files Git does not track,`,
      `under '${tree.join(', ',)}', and a move read from it may pass over a folder a kill left half moved:`,
      `${shown.join(', ')},`,
      paths.length > shown.length ? `and ${String(paths.length - shown.length,)} more,` : '',
      'and the two commands that put the tree back are below, and following them discards every uncommitted change and every untracked file under those paths, a person\'s own work included:',
      `git restore --source=HEAD --staged --worktree -- ${tree.join(' ',)};`,
      `git clean --force -- ${tree.join(' ',)};`,
      `git status --porcelain -- ${tree.join(' ',)} lists every path.`,
    ].join(' ',),
  );
}

/**
 How many paths a refusal names before it counts the rest.
 */
const PATHS_NAMED_IN_A_REFUSAL = 5;

/**
 The path each porcelain line of `git status` names, the two status columns and the space after them taken away.

 A rename names both of its ends, and the path a reader needs is the one the file stands at now.

 @param options - what `git status --porcelain` answered

 @returns each path, in the order Git listed them

 @example
 ```ts
 porcelainPaths({ status: ' M src/lib.rs\n' }); // ['src/lib.rs']
 ```
 */
function porcelainPaths({ status, }: {
  readonly status: string;
},): readonly string[] {
  /**
   The two columns a porcelain line writes before its path.
   */
  const columns = 2;
  /**
   The arrow a rename puts between the path's two ends.
   */
  const arrow = ' -> ';
  /**
   The paths, each as Git names it.
   */
  const paths: string[] = [];
  for (const line of status.split('\n',)) {
    if (line === '') continue;
    /**
     The path a porcelain line names, without the columns in front of it.
     */
    const named: string = line.slice(columns,).trimStart();
    /**
     Where the arrow of a rename stands in the line, or nothing when the line names one path.
     */
    const arrowAt: number = named.indexOf(arrow,);
    paths.push(unquoted({
      text: arrowAt === -1 ? named : named.slice(arrowAt + arrow.length,),
    },),);
  }
  return paths;
}

/**
 One path as Git quotes it, without the quotes Git puts around a path that holds a space or a quote.

 @param options - the path Git wrote

 @returns the path without its quotes

 @example
 ```ts
 unquoted({ text: '"src/a b.rs"' }); // 'src/a b.rs'
 ```
 */
function unquoted({ text, }: {
  readonly text: string;
},): string {
  /**
   The quote Git wraps a path in.
   */
  const quote = '"';
  /**
   The path with a leading quote taken away.
   */
  const withoutLeading: string = text.startsWith(quote,) ? text.slice(quote.length,) : text;
  return withoutLeading.endsWith(quote,) ? withoutLeading.slice(0, -quote.length,) : withoutLeading;
}

/**
 Reads the program crate's name, the crate's source root and its edition, from the data, the libraries file and the
 crate's own manifest.

 @param options - the crate's root, the planning data's file and the libraries file, or nothing for the one beside the
 crate's placement rows

 @returns the two names the move must not type, and the edition it formats with

 @example
 ```ts
 const layout = await readLayout({ crateRoot, dataPath });
 ```
 */
export async function readLayout({ crateRoot, dataPath, liftsPath, }: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly liftsPath?: string | undefined;
},): Promise<SourceLayout> {
  return readSourceLayout({
    crateRoot,
    dataPath,
    liftsPath: liftsPath ?? join(
      crateRoot,
      'layout-placement',
      'the-libraries-the-split-lifts.json',
    ),
  },);
}

/**
 Refuses the two collisions a dry run must show as well as a real one does.

 The data may place one target name twice, and a target folder may already hold a file: both end a move before any file
 leaves its folder, because a commit that met either would hold a half-moved folder.

 @param options - the crate's root and the answer the placement gave

 @throws SourceFolderMoveRefusal when two files would end at one target name, or a target path already holds a file

 @example
 ```ts
 refuseCollisions({ crateRoot: '/repo/package/git-policy/cli', answer });
 ```
 */
function refuseCollisions({ crateRoot, answer, }: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): void {
  /**
   The source files that would end at one target name, keyed by the target path.
   */
  const atOneTarget: Map<string, string[]> = new Map();
  for (const placement of answer.placements) {
    const sources: string[] = atOneTarget.get(placement.target,) ?? [];
    sources.push(placement.source,);
    atOneTarget.set(placement.target, sources,);
  }
  for (const [target, sources] of atOneTarget) {
    if (sources.length <= 1) continue;
    /**
     Two indexes ending at one target index are no collision either: the folder holds one index, which carries both
     folders' `mod` lines and lists both folders' files.
     */
    if (sources.every(function isAnIndex(source): boolean {
      return source.endsWith('/mod.rs',);
    },)) continue;
    throw new SourceFolderMoveRefusal(
      `'${sources.join('\' and \'',)}' would both end at '${target}': the data places two source files at one target name`,
    );
  }
  for (const placement of answer.placements) {
    /**
     A file the data places at the name it already holds is no collision: the file standing there is itself.
     */
    if (placement.source === placement.target) continue;
    /**
     One index landing on an index that stands is no collision either: the move merges the carried `mod` lines, `use`
     items and list entries into the standing index, and the folder holds one index file rather than two.
     */
    if (placement.source.endsWith('/mod.rs',) && placement.target.endsWith('/mod.rs',)) continue;
    if (existsSync(join(
      crateRoot,
      'src',
      placement.target,
    ),)) {
      throw new SourceFolderMoveRefusal(
        `'${placement.target}' already holds a file: the target of '${placement.source}' is not empty`,
      );
    }
  }
}

/**
 Every link a move would write whose name already holds a link pointing where the move would point it.

 Two source folders' files can land in one target folder, and the earlier move writes the folder's `uses/` link for the
 pair; the later move then finds the name taken by a link that already says what it would say. Keeping it writes nothing
 and loses nothing, and the later folder still moves.

 @param options - the crate's root, the links the move would write, the moved folder and the facts a link's new target is
 read from

 @returns the old path of each link the move keeps as it stands

 @example
 ```ts
 const kept = await linksAlreadyAimed({ crateRoot, links, sourceFolder: 'conflict', sourceRoot: '', levelTake: false, folderPaths });
 ```
 */
async function linksAlreadyAimed({ crateRoot, links, sourceFolder, sourceRoot, levelTake, folderPaths, }: {
  readonly crateRoot: string;
  readonly links: readonly MovedPath[];
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly folderPaths: ReadonlyMap<string, string>;
},): Promise<ReadonlySet<string>> {
  /**
   The old path of each link the move finds already aimed where it would write it.
   */
  const kept: Set<string> = new Set();
  for (const link of links) {
    const from: string = join(
      crateRoot,
      link.from,
    );
    const to: string = join(
      crateRoot,
      link.to,
    );
    /**
     A link re-aimed at the name it already holds is written in place, so it is no link to keep.
     */
    if (from === to) continue;
    if (!await isALink({ path: from, },)) continue;
    if (!await isALink({ path: to, },)) continue;
    /**
     The target the move would write at the standing link's own name, read as `applyPlan` reads it.
     */
    const newTarget: string | undefined = linkTargetAfterTheMove({
      oldTarget: resolve(
        dirname(from,),
        await readlink(from,),
      ),
      newLink: to,
      crateRoot,
      sourceFolder,
      sourceRoot,
      levelTake,
      folderPaths,
    },);
    if (newTarget === undefined) continue;
    if (resolve(
      dirname(to,),
      await readlink(to,),
    ) === resolve(
      dirname(to,),
      newTarget,
    )) kept.add(link.from,);
  }
  return kept;
}

/**
 Refuses a move whose link would be written at a name another entry already holds, before its first write.

 A link the move re-aims is written at a name the tree may already hold: an earlier move's link, or a hand-written one.
 Writing over it loses the standing link, a commit that met the loss would keep the wrong `uses/` folder, and a stop
 after some writes has already moved files. So every link's new name is checked against the tree before the move writes
 anything, and a name another path of the same move frees is no collision.

 @param options - the crate's root and every path the move renames

 @throws SourceFolderMoveRefusal naming the link and the path already standing at its new name

 @example
 ```ts
 await refuseTakenLinkNames({ crateRoot, moved });
 ```
 */
async function refuseTakenLinkNames({ crateRoot, moved, }: {
  readonly crateRoot: string;
  readonly moved: readonly MovedPath[];
},): Promise<void> {
  /**
   Every path this move frees, which a later write of the same move may take.
   */
  const freed: ReadonlySet<string> = new Set(moved.map(function oldPath(path): string {
    return path.from;
  },),);
  /**
   The names this move's own links write, which no two links may share either.
   */
  const taken: Set<string> = new Set();
  for (const path of moved) {
    if (path.to === path.from) continue;
    /**
     Whether the path the move renames is a link at all, which a folder or a file is not.
     */
    const aLink: boolean = await isALink({ path: join(
      crateRoot,
      path.from,
    ), },);
    if (!aLink) continue;
    if (taken.has(path.to,)) {
      throw new SourceFolderMoveRefusal(
        `two links of this move would be written at '${path.to}': the move refuses before its first write rather than lose one of them`,
      );
    }
    taken.add(path.to,);
    if (freed.has(path.to,)) continue;
    if (!await entryExists({ path: join(
      crateRoot,
      path.to,
    ), },)) continue;
    throw new SourceFolderMoveRefusal(
      `'${path.to}' already holds a link or a file, and the move would write the link of '${path.from}' there: the move refuses before its first write rather than replace what stands`,
    );
  }
}

/**
 Whether one path is a symbolic link, never following it.

 @param options - the path

 @returns whether the path is a link, which a file, a folder or nothing at all is not

 @example
 ```ts
 await isALink({ path: '/repo/package/git-policy/cli/src/lock/uses/testing' });
 ```
 */
async function isALink({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    await readlink(path,);
    return true;
  }
  catch {
    return false;
  }
}

/**
 Whether one path holds an entry of any kind, a link whose target is gone included.

 @param options - the path

 @returns whether something stands at the path

 @example
 ```ts
 await entryExists({ path: '/repo/package/git-policy/cli/src/lock/uses/testing' });
 ```
 */
async function entryExists({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  if (existsSync(path,)) return true;
  return isALink({ path, },);
}

/**
 The retired index of a folder this move would take, whose child folder still stands after it.

 A retirement removes the index and keeps its paragraph on the page of replaced top docs, which is right only when the
 child folder it declared has already left. The planning data says where a folder goes, and never that a walk reached it,
 so a child whose move refused or whose row placed nothing leaves the line its parent's index declares pointing at a
 folder that still stands; this move may also carry that folder's own files, in which case the folder stands until the
 move writes and its line is carried with it. The mover reads the tree, and refuses the folder rather than lose the
 module.

 @param options - the crate's root and the folder's placement answer

 @returns the sentence that refuses the folder, or nothing when every child folder a retired index declared either left or
 goes with this move

 @example
 ```ts
 const sentence = await aRetiredIndexWhoseChildStillStands({ crateRoot, answer });
 ```
 */
async function aRetiredIndexWhoseChildStillStands({ crateRoot, answer, }: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): Promise<string | undefined> {
  /**
   Every file this move places, which is every file of a child folder it carries away whole.
   */
  const placed: ReadonlySet<string> = new Set(answer.placements.map(function sourceOf(placement): string {
    return placement.source;
  },),);
  for (const retired of answer.retiredIndexTopDocs) {
    for (const child of retired.children) {
      /**
       The folder the index's line names, as its path under `src/`.
       */
      const folder: string = `${retired.folder}/${child}`;
      const folderPath: string = join(
        crateRoot,
        'src',
        folder,
      );
      /**
       Every file of the folder, which a folder the kernel says is not there answers with nothing and a folder the process
       may not read refuses the move for: a reading that answered nothing would let a retirement erase the only line that
       declares a folder which may still stand.
       */
      let standing: readonly string[];
      try {
        standing = await sourceTreeFiles({ root: folderPath, },);
      }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') continue;
        throw new SourceFolderMoveRefusal(
          `the move cannot read 'src/${folder}', where the index '${retired.source}' declares the child folder '${child}': ${(error as Error).message}, and a folder it cannot read may still hold the module that line declares, so nothing of this move is written`,
        );
      }
      /**
       Each module of the folder that stands and that this move does not place: one is enough for the folder to stand after
       the move, and for its parent's index to be the only line that declares it. A `uses/` link or any file that declares no
       module leaves the folder standing with no module of its own, which the move's removal of the parent's line answers, so
       only a `.rs` file counts.
       */
      const left: readonly string[] = standing.map(function pathUnderSrc(path): string {
        return `${folder}/${relative(folderPath, path,)}`;
      },).filter(function stays(path): boolean {
        return path.endsWith('.rs',) && !placed.has(path,);
      },);
      if (left.length === 0) continue;
      return `the index '${retired.source}' declares the child folder '${child}', whose file 'src/${left[0]}' stays
 beside this move: the move would retire the index of a folder whose child never left, so nothing of this move is written`;
    }
  }
  return undefined;
}

//region The files one folder leaves

/**
 Which files leave one folder, and every file that stays beside them.

 A move keyed by the file reads the row of every file where the file stands, so a row that changed since a folder's move
 carries the file again: the target is read from the row and never typed, and a file that stands where its row names moves
 nowhere.
 */
export interface TheFilesLeaving {
  /** The folder the files leave, as its path under `src/`, as in `native/lock`. */
  readonly folder: string;
  /** The folder's own name, which a path naming the folder spells. */
  readonly folderName: string;
  /** Each file that leaves, as its path under `src/`, in the order the walk found it. */
  readonly sources: readonly string[];
  /** Each module that leaves, in the order the walk found it. */
  readonly modules: readonly string[];
  /** Whether the folder itself goes: every file of it leaves, its index included. */
  readonly theFolderGoes: boolean;
  /**
   Every file of the folder, placed: a file that leaves at the path its row names, and a file that stays at the path it
   stands at.

   The rewrite of a `super::` path and of a `#[path]` attribute speaks of both, because a sibling that stays and one that
   leaves end in different folders whichever of the two files the rewrite is written for.
   */
  readonly everyPlacement: readonly FilePlacement[];
}

/**
 What placing the files of one folder that a move takes out of it answered.
 */
export interface FilesLeavingAnswer {
  /** What the move places: the files that leave, and the index of a folder left with no file beside it. */
  readonly answer: PlacementAnswer;
  /** Which files leave, and every file of the folder placed beside them. */
  readonly leaving: TheFilesLeaving;
}

/**
 Places the files one folder leaves, reading every file's row where the file stands now.

 @param options - the crate's root, the folder's path under `src/`, the files a caller names and the data, decided and
 group rows

 @returns the placements of the files that leave, and every file of the folder placed beside them

 @throws PlacementDataError when the planning data or the folder cannot be read
 @throws SourceFolderMoveRefusal when a file that leaves is placed nowhere, when the folder would be emptied and its index
 split, or when two files would end at one target name

 @example
 ```ts
 const leaving = await readFilesLeaving({ crateRoot, folder: 'native/lock', files: ['native/lock/index_lock.rs'], dataPath, decidedPath });
 ```
 */
export async function readFilesLeaving({ crateRoot, folder, files, dataPath, decidedPath, liftsPath, groupPath, }: {
  readonly crateRoot: string;
  readonly folder: string;
  readonly files?: readonly string[] | undefined;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath?: string | undefined;
  readonly groupPath?: string | undefined;
},): Promise<FilesLeavingAnswer> {
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath,
    liftsPath,
  },);
  return filesLeavingWith({
    crateRoot,
    folder,
    files,
    layout,
    group: await readGroup({
      crateRoot,
      groupPath,
    },),
    data: await readPlacementData({ path: dataPath, },),
    decided: await readEveryDecidedRow({ path: decidedPath, },),
  },);
}

/**
 Places the files one folder leaves, from the rows a caller already read.

 A move of every file that no longer stands where its row names reads the folder once and keeps what the row of each file
 says, so a sweep reads the data file once rather than once per file.

 @param options - the crate's root, the folder's path under `src/`, the files a caller names, and the layout, group, data
 and decided rows

 @returns the placements of the files that leave, and every file of the folder placed beside them

 @throws PlacementDataError when the folder cannot be read
 @throws SourceFolderMoveRefusal when a file that leaves is placed nowhere, when the folder would be emptied and its index
 split, or when two files would end at one target name

 @example
 ```ts
 const leaving = await filesLeavingWith({ crateRoot, folder, files: undefined, layout, group, data, decided });
 ```
 */
export async function filesLeavingWith({ crateRoot, folder, files, layout, group, data, decided, }: {
  readonly crateRoot: string;
  readonly folder: string;
  readonly files?: readonly string[] | undefined;
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
},): Promise<FilesLeavingAnswer> {
  const read: { readonly files: readonly SourceFile[]; readonly declarations: ReadonlyMap<string, string>; } = await readSourceFiles({
    crateRoot,
    folder,
  },);
  await refuseRowsThatPlaceNothing({
    crateRoot,
    data,
    sourceRoot: layout.sourceFolder,
  },);
  /**
   Every file of the folder as the data places it, which a file that stays keeps as the path it already stands at.
   */
  const placed: PlacementAnswer = placeSourceFiles({
    data,
    decided,
    folder,
    files: read.files,
    declarations: read.declarations,
    group,
    programCrate: layout.programCrate,
    sourceFolder: layout.sourceFolder,
  },);
  const standing: string | undefined = await aRetiredIndexWhoseChildStillStands({ crateRoot, answer: placed, },);
  if (standing !== undefined) throw new SourceFolderMoveRefusal(standing,);
  /**
   The files the move takes out of the folder: the files a caller named and the sidecars that follow them, or every file
   whose row sends it to another folder when a caller names none.
   */
  const leavingPaths: ReadonlySet<string> = new Set(files === undefined
    ? read.files
      /**
       A sweep leaves the folder's own index where it stands while the folder keeps standing: the index's own placement is
       the folder its rows name, and a folder whose index names a child folder of itself holds nothing there, which is the
       reading the every-folder sweep makes when it skips such an index.
       */
      .filter(function sentElsewhere(file): boolean {
        if (file.path === `${folder}/mod.rs`) return false;
        if (dirname(file.path,) !== folder) return false;
        const own: FilePlacement | undefined = placed.placements.find(function isThis(placement): boolean {
          return placement.source === file.path;
        },);
        if (own === undefined) return false;
        return own.source !== own.target;
      },).map(function pathOf(file): string {
        return file.path;
      },)
    : files.flatMap(function withItsSidecars(path): readonly string[] {
      const subject: SourceFile | undefined = read.files.find(function isSubject(file): boolean {
        return file.path === path;
      },);
      if (subject === undefined) {
        throw new SourceFolderMoveRefusal(
          `the source file '${path}' is not in this crate: '${join(crateRoot, 'src', path,)}' holds nothing`,
        );
      }
      return [
        subject.path,
        ...theSidecarsThatFollow({
          files: read.files,
          subject,
        },),
      ];
    },),);
  /**
   The folder's own index, and nothing when the folder holds none.
   */
  const indexFile: SourceFile | undefined = read.files.find(function isTheIndex(file): boolean {
    return file.path === `${folder}/mod.rs`;
  },);
  /**
   Whether the folder goes: every file of it but its index leaves, so the index leaves too and carries the folder's own
   top doc into its target folder.
   */
  const theFolderGoes: boolean = indexFile !== undefined && read.files.every(function leavesOrIsTheIndex(file): boolean {
    return file.path === indexFile.path || leavingPaths.has(file.path,);
  },);
  if (theFolderGoes && !placed.placements.some(function isTheIndex(placement): boolean {
    return placement.source === indexFile?.path;
  },)) {
    throw new SourceFolderMoveRefusal(
      `every file of '${folder}' would leave it, and the folder's own index is one the data splits across target folders: a folder whose index splits is moved as a folder`,
    );
  }
  /**
   The placements the move writes: the files that leave at the row's path, and the folder's index where the folder goes.
   */
  const leaving: readonly FilePlacement[] = placed.placements.filter(function leaves(placement): boolean {
    if (leavingPaths.has(placement.source,)) return true;
    return theFolderGoes && placement.source === indexFile?.path;
  },);
  /**
   Every file that leaves and every file that stays, each placed where it stands after the move.
   */
  const everyPlacement: readonly FilePlacement[] = placed.placements.map(function placedHere(placement): FilePlacement {
    const goes: boolean = leaving.some(function isLeaving(one): boolean {
      return one.source === placement.source;
    },);
    if (goes) return placement;
    const file: SourceFile | undefined = read.files.find(function isThis(path): boolean {
      return path.path === placement.source;
    },);
    if (file === undefined) return placement;
    return stayingPlacement({
      file,
      sourceRoot: layout.sourceFolder,
      programCrate: layout.programCrate,
    },);
  },);
  /**
   The files the move places, refused one by one as the folder's own reading refuses them.
   */
  const refused: readonly RefusedFile[] = placed.refused.filter(function refusedALeavingFile(one): boolean {
    return leavingPaths.has(one.source,);
  },);
  const answer: PlacementAnswer = {
    placements: leaving,
    refused,
    targetFolders: [...new Set(leaving.map(function folderOf(placement): string {
      return placement.targetFolder;
    },),),].toSorted(),
    splitIndexes: [],
    removedIndexes: [],
    retiredIndexTopDocs: [],
    reportedTargetFolders: [],
  };
  if (refused.length === 0) {
    refuseCollisions({
      crateRoot,
      answer,
    },);
  }
  return {
    answer,
    leaving: {
      folder,
      folderName: lastSegment({ path: folder, },),
      sources: leaving.map(function pathOf(placement): string {
        return placement.source;
      },),
      modules: leaving.map(function moduleOf(placement): string {
        return placement.module;
      },),
      theFolderGoes,
      everyPlacement,
    },
  };
}

/**
 Every sidecar that follows one file, and every sidecar that follows those in turn.

 A sidecar follows a subject two ways and no other: its name is its subject's with `_tests` on it, or a `#[path]` line of
 the subject names it (`bin/native-source-folder-placement.ts`, `theRowOfASidecar`). A test target's root ends in
 `_tests.rs` and follows no subject, because the crate's manifest names where it stands.

 @param options - every file of the folder, the subject, and the sidecars a chain has followed so far

 @returns each sidecar's path under `src/`, in the order the walk found it

 @example
 ```ts
 theSidecarsThatFollow({ files, subject }); // ['native/lock/index_lock_tests.rs']
 ```
 */
function theSidecarsThatFollow({ files, subject, followed = new Set(), }: {
  readonly files: readonly SourceFile[];
  readonly subject: SourceFile;
  readonly followed?: ReadonlySet<string>;
},): readonly string[] {
  const here: ReadonlySet<string> = new Set([...followed, subject.path,],);
  return files
    .filter(function follows(file): boolean {
      if (here.has(file.path,)) return false;
      if (!file.sidecar || file.testTarget) return false;
      return file.module === `${subject.module}_tests` || file.declaredBy.includes(subject.path,);
    },)
    .flatMap(function withItsOwn(file): readonly string[] {
      return [
        file.path,
        ...theSidecarsThatFollow({
          files,
          subject: file,
          followed: here,
        },),
      ];
    },);
}

/**
 One file of a folder placed at the path it already stands at, which a rewrite of a sibling's path reads.

 @param options - the file, the source root's path under `src/` and the program crate's name

 @returns the file's placement, with its own path as its target and its folder's own crate path

 @example
 ```ts
 stayingPlacement({ file, sourceRoot: 'native', programCrate: 'cli' });
 ```
 */
export function stayingPlacement({ file, sourceRoot, programCrate, }: {
  readonly file: SourceFile;
  readonly sourceRoot: string;
  readonly programCrate: string;
},): FilePlacement {
  /**
   The folder the file stands in, as its path under `src/`.
   */
  const folderPath: string = dirname(file.path,);
  /**
   The folder's path without the source root's own level, which is what a `crate::` path spells.
   */
  const belowTheRoot: string = folderPath === sourceRoot
    ? ''
    : sourceRoot === '' || !folderPath.startsWith(`${sourceRoot}/`,)
      ? folderPath
      : folderPath.slice(sourceRoot.length + 1,);
  return {
    source: file.path,
    module: file.module,
    target: file.path,
    targetModule: file.module,
    targetFolder: lastSegment({ path: folderPath, },),
    modulePath: belowTheRoot.split('/',).join('::',),
    shelf: undefined,
    crate: programCrate,
    rule: 'the file stays in its folder',
  };
}

/**
 The files one folder keeps, which a whole-folder move of it leaves where they stand, and nothing when every file leaves.

 A folder a sweep meets already standing at one of its own target folders is one whose files' rows changed after its own
 move: some file's row names the folder it already stands in, and another's row sends a file out of it. Such a folder
 keeps standing, its own index with it, and that index loses the lines of the files that leave where it stands, which is
 the reading a move keyed by the file makes of the same folder (`readFilesLeaving`). A folder whose every file leaves goes,
 and the move's own placement answer carries the indexes a split writes.

 The two paths compared are the answer's own, before a level take writes every target with the source root's level gone: a
 target path never carries that level, so a file of a folder under the source root is never read as staying where it
 stands, and a level take moves the whole folder with no mix at all.

 @param options - the placement answer of the folder and the folder's path under `src/`

 @returns the files that leave, the folder that stands beside them, and the whole folder's placements, or nothing when
 every file leaves or every file stays

 @example
 ```ts
 const leaving = theFilesAFolderKeeps({ answer, sourceFolder: 'making_and_mounting_a_worktree_clone/the_record' });
 ```
 */
function theFilesAFolderKeeps({ answer, sourceFolder, }: {
  readonly answer: PlacementAnswer;
  readonly sourceFolder: string;
},): TheFilesLeaving | undefined {
  /**
   The files of the folder that leave it.
   */
  const leaving: readonly FilePlacement[] = answer.placements.filter(function leaves(placement): boolean {
    return placement.source !== placement.target;
  },);
  /**
   Whether any file of the folder stays where it stands, which is what keeps the folder standing.
   */
  const stays: boolean = answer.placements.some(function staysHere(placement): boolean {
    return placement.source === placement.target;
  },);
  if (!stays) return undefined;
  if (leaving.length === 0) return undefined;
  return {
    folder: sourceFolder,
    folderName: lastSegment({ path: sourceFolder, },),
    sources: leaving.map(function pathOf(placement): string {
      return placement.source;
    },),
    modules: leaving.map(function moduleOf(placement): string {
      return placement.module;
    },),
    theFolderGoes: false,
    everyPlacement: answer.placements,
  };
}

//endregion

/**
 Moves one source folder into the target folders the data names, writes every path that names it, and commits the move.

 @param options - what the move was told to do

 @returns what the move did, for the caller to print

 @throws PlacementDataError when the planning data cannot be read
 @throws SourceFolderMoveRefusal when the move refuses, naming the file or the line it refused

 @example
 ```ts
 const report = await moveSourceFolder({ crateRoot, repositoryRoot, sourceFolder, dataPath, decidedPath, targetTreeFilesPath, dryRun: false, message: 'refactor(cli): ...' });
 ```
 */
export async function moveSourceFolder(options: MoveOptions,): Promise<MoveReport> {
  const { crateRoot, sourceFolder, dryRun, } = options;
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath: options.dataPath,
    liftsPath: options.liftsPath,
  },);
  const group: TheGroupOfEachTargetFolder = await readGroup({
    crateRoot,
    groupPath: options.groupPath,
  },);
  /**
   The planning data, whose folder table names a child folder a sweep moved before its parent: a `mod` line of the
   parent's index that names one is dropped, and the paragraph of that index is kept on the page of replaced top docs.
   */
  const data: PlacementData = await readPlacementData({ path: options.dataPath, },);
  const answer: PlacementAnswer = await readPlacementWith({
    crateRoot,
    sourceFolder,
    dataPath: options.dataPath,
    decidedPath: options.decidedPath,
    layout,
    group,
  },);
  const blocks: ReadonlyMap<string, TargetBlock> = await readTargetBlocks({
    path: options.targetTreeFilesPath,
  },);
  /**
   Whether this move takes the crate's source root's own level, and how many entries of that folder move with it.
   */
  const levelTake: { readonly entries: number; } | undefined = layout.sourceFolder !== '' && answer.placements.some(function underAShelf(placement): boolean {
    return placement.shelf !== undefined;
  },)
    ? {
      entries: (await everyEntryUnder({
        folder: join(
          crateRoot,
          'src',
          layout.sourceFolder,
        ),
      },)).length,
    }
    : undefined;
  if (dryRun) {
    /**
     The files the folder keeps, which a dry run reads the same way the move does: a folder already standing at one of its
     own target folders keeps its own index, so the dry run reports no index removed and none a split writes.
     */
    const keepsStanding: TheFilesLeaving | undefined = theFilesAFolderKeeps({
      answer,
      sourceFolder,
    },);
    return {
      dryRun,
      levelTake,
      nothingToMove: false,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: answer.placements,
      refused: answer.refused,
      moved: answer.placements.map(function movedPath(placement): MovedPath {
        return {
          from: `src/${placement.source}`,
          to: `src/${placement.target}`,
        };
      },),
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: answer.reportedTargetFolders,
      splitIndexes: keepsStanding === undefined
        ? reportedIndexes({ splitIndexes: answer.splitIndexes, },)
        : [],
      removed: keepsStanding === undefined
        ? answer.removedIndexes.map(function underTheCrate(path): string {
          return `src/${path}`;
        },)
        : [],
      formatted: [],
      ...(await wideningOfTheMove({
        crateRoot,
        placements: answer.placements,
      },)),
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if (answer.refused.length > 0) {
    throw new SourceFolderMoveRefusal(
      answer.refused.map(function sentence(refused): string {
        return refused.message;
      },).join('\n',),
    );
  }
  /**
   Whether every file of the folder already stands where its row sends it, which is what a second run over a folder a
   move finished meets: nothing moves, no text changes, and a commit with no change would be refused by Git.
   */
  const nothingToMove: boolean = answer.placements.length > 0 && answer.placements.every(function atTarget(placement): boolean {
    return placement.source === placement.target;
  },);
  if (nothingToMove) {
    return {
      dryRun,
      levelTake: undefined,
      nothingToMove,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: answer.placements,
      refused: [],
      moved: answer.placements.map(function identity(placement): MovedPath {
        return {
          from: `src/${placement.source}`,
          to: `src/${placement.target}`,
        };
      },),
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: [],
      splitIndexes: [],
      removed: [],
      formatted: [],
      widened: [],
      widenedFields: [],
      widening: {
        lines: 0,
        outsideTests: 0,
        fields: 0,
      },
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if (options.message === undefined || options.message.trim() === '') {
    throw new SourceFolderMoveRefusal('A real move owes the commit message the folder\'s commit is made with, and none was given',);
  }
  const plan: WritePlan = await planMove({
    options,
    answer,
    blocks,
    layout,
    group,
    data,
    levelTake: levelTake !== undefined,
  },);
  const made: {
    readonly startCommit: string;
    readonly formatted: readonly string[];
    readonly check: { readonly command: string; readonly exitCode: number; } | undefined;
    readonly paths: readonly string[];
    readonly hash: string;
  } = await makeTheMove({
    options,
    plan,
    edition: layout.edition,
  },);
  return {
    dryRun,
    levelTake,
    nothingToMove: false,
    sourceFolder,
    targetFolders: answer.targetFolders,
    placements: answer.placements,
    refused: answer.refused,
    moved: plan.moved,
    rewritten: plan.rewritten,
    allowList: plan.allowList?.report,
    itemList: plan.itemList === undefined
      ? undefined
      : {
        path: plan.itemList.path,
        lines: plan.itemList.lines,
        renamed: plan.itemList.renamed,
      },
    index: plan.index,
    reportedTargetFolders: answer.reportedTargetFolders,
    splitIndexes: reportedIndexes({ splitIndexes: plan.splitIndexes, },),
    removed: plan.removed,
    formatted: made.formatted,
    widened: plan.widened,
    widenedFields: plan.widenedFields,
    widening: plan.widening,
    startCommit: made.startCommit,
    check: made.check,
    commit: {
      message: options.message,
      paths: made.paths,
      hash: made.hash,
    },
  };
}

/**
 Writes one plan's whole move and makes its one commit, and puts every path it wrote back when it stops.

 @param options - the move's options, the plan and the crate's edition, which the formatter is given

 @returns the commit the move started from, the Rust files it formatted, what its check answered, every path its commit
 names and the hash the wrapper answered

 @throws SourceFolderMoveRefusal when a path the move writes holds an uncommitted change, when a step refuses, or when the
 check command fails, naming what it put back

 @example
 ```ts
 const made = await makeTheMove({ options, plan, edition: layout.edition });
 ```
 */
async function makeTheMove({ options, plan, edition, }: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
  readonly edition: string;
},): Promise<{
  readonly startCommit: string;
  readonly formatted: readonly string[];
  readonly check: { readonly command: string; readonly exitCode: number; } | undefined;
  readonly paths: readonly string[];
  readonly hash: string;
}> {
  const { crateRoot, } = options;
  /**
   Every path the move writes, under the crate's root, in the order the mover touches them.
   */
  const written: readonly string[] = [...everyWrittenPath({ plan, },),].filter(function first(path, position, all): boolean {
    return all.indexOf(path,) === position;
  },);
  /**
   The commit the move starts from, which every path it writes is put back to when it stops.
   */
  const startCommit: string = (await git({
    options,
    args: ['rev-parse', 'HEAD',],
  },)).split('\n',)[0] ?? '';
  await refuseUncommittedPaths({
    options,
    paths: written,
    startCommit,
  },);
  /**
   What each write of the move must undo, recorded as the write is made.
   */
  const undo: UndoLog = new UndoLog();
  try {
    await applyPlan({
      options,
      plan,
      undo,
    },);
    const formatted: readonly string[] = await formatRewrittenRust({
      options,
      edition,
      plan,
      undo,
    },);
    /**
     What the check command answered, which stops the move before the commit when it fails.
     */
    const check: { readonly command: string; readonly exitCode: number; } | undefined = options.checkCommand === undefined
      ? undefined
      : await runCheck({
        crateRoot,
        command: options.checkCommand,
      },);
    await stageEveryPath({
      options,
      plan,
    },);
    /**
     The paths the commit names, each as the repository's own path.
     */
    const paths: readonly string[] = written.map(function asRepositoryPath(path): string {
      return repositoryPath({
        crateRoot,
        repositoryRoot: options.repositoryRoot,
        path,
      },);
    },);
    const hash: string = await commitMove({
      options,
      paths,
    },);
    return {
      startCommit,
      formatted,
      check,
      paths,
      hash,
    };
  }
  catch (error) {
    /**
     What the stop put back, or the sentence saying what it could not: a stop that could not put every path back still
     reports the refusal that stopped it, and names the paths it could not restore.
     */
    let putBack: UndoAnswer;
    try {
      putBack = await undo.undoAll({
        crateRoot,
        options,
        startCommit,
        written,
      },);
    }
    catch (undoFailure) {
      throw new SourceFolderMoveRefusal(
        `${(error as Error).message}\nthe move stopped before its commit, and putting its paths back failed: ${(undoFailure as Error).message}`,
      );
    }
    /**
     Each path the stop put back, once, in the order it put them back: the formatter's record of a file the move wrote
     stands beside the move's own.
     */
    const putBackOnce: readonly string[] = [...new Set(putBack.paths,),];
    throw new SourceFolderMoveRefusal(
      `${(error as Error).message}\nthe move stopped before its commit and put back ${String(putBackOnce.length,)} paths to ${startCommit}${putBackOnce.length === 0 ? ', and had written none' : `: ${putBackOnce.join(', ')}`}${putBack.index === undefined ? '' : `; Git answered for the index: ${putBack.index}`}`,
    );
  }
}

/**
 Moves the files one folder leaves into the folders their rows name now, and makes the move's one commit.

 A row of the placement data changes after a folder's move, and a folder-keyed move cannot carry it: the folder the file
 stood in is gone, or the target folder the row names is one no move has made. This move is keyed by the file: it reads the
 file's row where the file stands, moves it and the sidecars that follow it to the row's folder, rewrites every path that
 names the module, writes the index of the folder it leaves and the index of the folder it lands in, and makes the
 folder's links, the two allow lists and the item rows follow. A file that already stands where its row names moves
 nothing, and the move says so.

 @param options - the move's options, with the files to take out of its source folder, or nothing to take every file whose
 row sends it elsewhere

 @returns what the move did, in the shape a folder's move reports

 @throws PlacementDataError when the planning data or the folder cannot be read
 @throws SourceFolderMoveRefusal when a file that leaves is placed nowhere, when a target folder no record gives a sentence
 for is made, or when the move stops before its commit

 @example
 ```ts
 const report = await moveSourceFiles({ ...options, files: ['native/lock/index_lock.rs'] });
 ```
 */
export async function moveSourceFiles(options: MoveOptions,): Promise<MoveReport> {
  const { crateRoot, sourceFolder, dryRun, } = options;
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath: options.dataPath,
    liftsPath: options.liftsPath,
  },);
  const group: TheGroupOfEachTargetFolder = await readGroup({
    crateRoot,
    groupPath: options.groupPath,
  },);
  /**
   The planning data, which places the files this move leaves and whose folder table names a child folder that already
   stands at its own target.
   */
  const data: PlacementData = await readPlacementData({ path: options.dataPath, },);
  const read: FilesLeavingAnswer = await filesLeavingWith({
    crateRoot,
    folder: sourceFolder,
    files: options.files,
    layout,
    group,
    data,
    decided: await readEveryDecidedRow({ path: options.decidedPath, },),
  },);
  const answer: PlacementAnswer = read.answer;
  const leaving: TheFilesLeaving = read.leaving;
  const nothingToMove: boolean = answer.placements.length === 0;
  if (dryRun) {
    return {
      dryRun,
      levelTake: undefined,
      nothingToMove,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: answer.placements,
      refused: answer.refused,
      moved: answer.placements.map(function movedPath(placement): MovedPath {
        return {
          from: `src/${placement.source}`,
          to: `src/${placement.target}`,
        };
      },),
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: answer.reportedTargetFolders,
      splitIndexes: [],
      removed: [],
      formatted: [],
      ...(await wideningOfTheMove({
        crateRoot,
        placements: leaving.everyPlacement,
        movedSources: new Set(leaving.sources,),
      },)),
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if (answer.refused.length > 0) {
    throw new SourceFolderMoveRefusal(
      answer.refused.map(function sentence(refused): string {
        return refused.message;
      },).join('\n',),
    );
  }
  if (nothingToMove) {
    return {
      dryRun,
      levelTake: undefined,
      nothingToMove,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: [],
      refused: [],
      moved: [],
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: [],
      splitIndexes: [],
      removed: [],
      formatted: [],
      widened: [],
      widenedFields: [],
      widening: {
        lines: 0,
        outsideTests: 0,
        fields: 0,
      },
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if (options.message === undefined || options.message.trim() === '') {
    throw new SourceFolderMoveRefusal('A real move owes the commit message the move is made with, and none was given',);
  }
  const blocks: ReadonlyMap<string, TargetBlock> = await readTargetBlocks({
    path: options.targetTreeFilesPath,
  },);
  const plan: WritePlan = await planMove({
    options,
    answer,
    blocks,
    layout,
    group,
    data,
    levelTake: false,
    leaving,
  },);
  const made: {
    readonly startCommit: string;
    readonly formatted: readonly string[];
    readonly check: { readonly command: string; readonly exitCode: number; } | undefined;
    readonly paths: readonly string[];
    readonly hash: string;
  } = await makeTheMove({
    options,
    plan,
    edition: layout.edition,
  },);
  return {
    dryRun,
    levelTake: undefined,
    nothingToMove: false,
    sourceFolder,
    targetFolders: answer.targetFolders,
    placements: answer.placements,
    refused: answer.refused,
    moved: plan.moved,
    rewritten: plan.rewritten,
    allowList: plan.allowList?.report,
    itemList: plan.itemList === undefined
      ? undefined
      : {
        path: plan.itemList.path,
        lines: plan.itemList.lines,
        renamed: plan.itemList.renamed,
      },
    index: plan.index,
    reportedTargetFolders: answer.reportedTargetFolders,
    splitIndexes: [],
    removed: plan.removed,
    formatted: made.formatted,
    widened: plan.widened,
    widenedFields: plan.widenedFields,
    widening: plan.widening,
    startCommit: made.startCommit,
    check: made.check,
    commit: {
      message: options.message,
      paths: made.paths,
      hash: made.hash,
    },
  };
}


/**
 Each index a split answered, as a reader of the report meets it: both ends of the path under the crate's root.

 @param options - the indexes a split answered, whose own paths stand under `src/`

 @returns each index with its old path and its new one under the crate's root

 @example
 ```ts
 reportedIndexes({ splitIndexes }); // [{ source: 'src/lock/mod.rs', target: 'src/the_lock/mod.rs', ... }]
 ```
 */
function reportedIndexes({ splitIndexes, }: {
  readonly splitIndexes: readonly SplitIndexPlacement[];
},): readonly SplitIndexPlacement[] {
  return splitIndexes.map(function underTheCrate(split): SplitIndexPlacement {
    return {
      ...split,
      source: `src/${split.source}`,
      target: `src/${split.target}`,
    };
  },);
}

/**
 One line of a text the caller split, or a throw naming the position it asked for.

 `noUncheckedIndexedAccess` reads every index as possibly absent, and a line the caller's own bound already proved is
 there is taken through this one place rather than a `!` (`AGENTS.md`, rule `PP5`).

 @param options - the lines and the position asked for

 @returns the line at that position

 @throws SourceFolderMoveRefusal when the text holds no line at that position

 @example
 ```ts
 lineOf({ lines: ['a', 'b'], position: 1 }); // 'b'
 ```
 */
function lineOf({ lines, position, }: {
  readonly lines: readonly string[];
  readonly position: number;
},): string {
  const line: string | undefined = lines[position];
  if (line === undefined) {
    throw new SourceFolderMoveRefusal(`a text the mover read holds no line ${String(position,)}`);
  }
  return line;
}

/**
 One word of a line the caller cut, or a throw naming the line it cut.

 @param options - the words and the position asked for

 @returns the word at that position

 @throws SourceFolderMoveRefusal when the line holds no word at that position

 @example
 ```ts
 wordOf({ words: ['uses', 'a', '->', 'b'], position: 2 }); // '->'
 ```
 */
function wordOf({ words, position, }: {
  readonly words: readonly string[];
  readonly position: number;
},): string {
  const word: string | undefined = words[position];
  if (word === undefined) {
    throw new SourceFolderMoveRefusal(`the line '${words.join(' ',)}' holds no word ${String(position,)}`);
  }
  return word;
}

/**
 One placement of a list the caller has already proved is not empty.

 @param options - the placements and the position asked for

 @returns the placement at that position

 @throws SourceFolderMoveRefusal when the list holds no placement at that position

 @example
 ```ts
 placementOf({ placements: [one], position: 0 });
 ```
 */
function placementOf({ placements, position, }: {
  readonly placements: readonly FilePlacement[];
  readonly position: number;
},): FilePlacement {
  const placement: FilePlacement | undefined = placements[position];
  if (placement === undefined) {
    throw new SourceFolderMoveRefusal(`a placement list the mover read holds no entry ${String(position,)}`);
  }
  return placement;
}

/**
 Reads each target folder's block from the target tree's file-by-file page.

 A block starts at a line of two spaces, the folder's name and a slash, and runs until the next line that is not indented
 deeper. Its rows are the index line, an optional `uses/` row, an optional `(new folder of this round: ...)` sentence, and
 one row per file with the path it comes from and one line of explanation under it.

 @param path - the page, which is `doc/planning/cli-git-source-layout-target-tree-files.md`

 @returns each folder's block, keyed by the folder's name under `src`

 @example
 ```ts
 const blocks = await readTargetBlocks({ path: 'doc/planning/cli-git-source-layout-target-tree-files.md' });
 ```
 */
export async function readTargetBlocks({ path, }: {
  readonly path: string;
},): Promise<ReadonlyMap<string, TargetBlock>> {
  const lines: readonly string[] = (await readFile(
    path,
    'utf8',
  )).split('\n',);
  /**
   Each folder's block, keyed by the folder's name.
   */
  const blocks: Map<string, TargetBlock> = new Map();
  for (let position = 0; position < lines.length; position += 1) {
    const header: RegExpExecArray | null = /^ {2}(\S+)\/$/u.exec(lineOf({ lines, position, },),);
    if (header === null) continue;
    const name: string | undefined = header[1];
    if (name === undefined) continue;
    const rows: string[] = [];
    for (let deeper = position + 1; deeper < lines.length; deeper += 1) {
      if (!lineOf({ lines, position: deeper, },).startsWith('    ',)) break;
      rows.push(lineOf({ lines, position: deeper, },),);
    }
    blocks.set(
      name,
      blockOf({ rows, },),
    );
  }
  return blocks;
}

/**
 One folder's block, read from the rows the page indents under its header.

 @param rows - the block's rows, in the page's order

 @returns the block's sentence, its `uses/` row and its file rows

 @example
 ```ts
 blockOf({ rows: ['    mod.rs  (index: ...)', '    a.rs  <- src/a_group/x/a.rs'] });
 ```
 */
function blockOf({ rows, }: {
  readonly rows: readonly string[];
},): TargetBlock {
  /**
   The folder's job sentence, as the page writes it in parentheses.
   */
  let jobSentence: string | undefined;
  /**
   The folders the `uses/` row names.
   */
  let usesRow: readonly string[] | undefined;
  /**
   The file rows, each with its explanation line.
   */
  const files: { name: string; sentence: string; }[] = [];
  for (let position = 0; position < rows.length; position += 1) {
    const row: string = lineOf({ lines: rows, position, },).trim();
    const sentence: string | undefined = /^\(new folder of this round: (.*)\)$/u.exec(row,)?.[1];
    if (sentence !== undefined) {
      jobSentence = sentence;
      continue;
    }
    const uses: string | undefined = /^uses\/ -> (.*)$/u.exec(row,)?.[1];
    if (uses !== undefined) {
      usesRow = uses.split(',',).map(function trimmed(name): string {
        return name.trim();
      },);
      continue;
    }
    const file: RegExpExecArray | null = /^(\S+\.rs) {2}<- /u.exec(row,);
    if (file === null) continue;
    const fileName: string | undefined = file[1];
    if (fileName === undefined) continue;
    files.push({
      name: fileName,
      sentence: rows[position + 1]?.trim() ?? '',
    },);
  }
  return {
    jobSentence,
    usesRow,
    files,
  };
}

/**
 Works out every write of one move without touching the disk.

 @param options - the move's options, the placement the data gave and the target blocks

 @returns every path the move renames, every text it writes and what the two lists report

 @throws SourceFolderMoveRefusal when an allow-list line would be added without a proof

 @example
 ```ts
 const plan = await planMove({ options, answer, blocks });
 ```
 */
async function planMove({ options, answer, blocks, layout, group, data, levelTake, leaving, }: {
  readonly options: MoveOptions;
  readonly answer: PlacementAnswer;
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly levelTake: boolean;
  readonly leaving?: TheFilesLeaving | undefined;
},): Promise<WritePlan> {
  const { crateRoot, sourceFolder, } = options;
  const sourceRoot: string = layout.sourceFolder;
  /**
   The old folder's name, which is the last segment of its path under `src/`.
   */
  const oldFolder: string = lastSegment({ path: sourceFolder, },);
  /**
   The files this move leaves in the folder, which is what a move keyed by the file answers and what a whole-folder move
   reads for itself: a folder already standing at one of its own target folders keeps the files whose rows name it there.
   */
  const leavingFiles: TheFilesLeaving | undefined = leaving ?? theFilesAFolderKeeps({
    answer,
    sourceFolder,
  },);
  /**
   Whether this move carries the whole folder away: the folder a whole-folder move places goes, and the folder a move of
   some of its files leaves keeps standing, its index and its links with it.
   */
  const theFolderGoes: boolean = leavingFiles === undefined || leavingFiles.theFolderGoes;
  /**
   Whether this move also takes the source root's own level.

   A file placed under a shelf is no longer a folder of the source root, and the target tree has no folder between
   `src/` and the program's folders, so this move takes the level once: every other entry of the source root's folder
   moves up with it, or the modules the crate root declares would name folders that are not there.
   */
  /**
   The placements as this move writes them, with the source root's level taken off every path when this move takes it.

   A move of some files also holds the files that stay where they stand, each placed at its own path, because a `super::`
   path and a `#[path]` attribute name a sibling whichever of the two the rewrite is written for.
   */
  const everyPlacement: readonly FilePlacement[] = leavingFiles === undefined ? answer.placements : leavingFiles.everyPlacement;
  const placements: readonly FilePlacement[] = levelTake
    ? everyPlacement.map(function withoutTheLevel(placement): FilePlacement {
      return {
        ...placement,
        target: withoutLevel({
          path: placement.target,
          sourceRoot,
        },),
      };
    },)
    : everyPlacement;
  /**
   The paths this move renames: each placed file a move carries, and, when the level goes, every other entry of the
   source root's folder.
   */
  const placementMoved: readonly MovedPath[] = placements
    .filter(function thisMoveCarries(placement): boolean {
      if (leavingFiles === undefined) return true;
      return leavingFiles.sources.includes(placement.source,);
    },)
    .map(function movedPath(placement): MovedPath {
      return {
        from: `src/${placement.source}`,
        to: `src/${placement.target}`,
      };
    },);
  /**
   The path rewrites a line naming a moved file or the moved folder needs, longest old path first.
   */
  const paths: PathRewrite[] = [...rewritePaths({
    placements,
    oldFolder,
    sourceFolder,
    sourceRoot,
    levelTake,
    theFolderGoes,
  },),];
  /**
   The rewrites a line naming an item through the old index's re-exports needs, which names the folder that now carries the
   re-export in the old folder's place.

   The path a user writes names the folder whose own index re-exports the item, which is the index's folder and not the
   folder this move was handed: a nested folder's index re-exports an item at `<outer>::<nested>::<item>`, and a rewrite
   keyed by the outer folder's name alone reaches no such path.
   */
  const reexports: PathRewrite[] = leavingFiles === undefined || leavingFiles.theFolderGoes
    ? []
    : [...await reexportsOfTheFilesLeaving({
      crateRoot,
      oldFolder,
      leaving: leavingFiles,
      placements,
    },),];
  if (leavingFiles === undefined || leavingFiles.theFolderGoes) {
    for (const placement of placements) {
      if (!placement.target.endsWith('/mod.rs',)) continue;
      /**
       The old index's own text, which a file already at its target needs no rewrite of.
       */
      const stood: string | null = await textOrNothing({ path: join(
        crateRoot,
        'src',
        placement.source,
      ), },);
      if (stood === null) continue;
      /**
       The segments a user's path names the index's own folder by, before and after the move: the folder's path under the
       source root, which a `crate::` path never carries the source root's own level in.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(placement.source,),
        sourceRoot,
      },).split('/',).join('::',);
      const targetFolder: string = modulePathOfFolder({
        path: dirname(placement.target,),
        sourceRoot,
      },).split('/',).join('::',);
      for (const item of reexportedItemsOf({ text: stood, },)) {
        for (const reexported of item.names) {
          reexports.push({
            from: `${indexFolder}::${reexported}`,
            to: `${targetFolder}::${reexported}`,
          },);
        }
      }
      /**
       The folder's own path, which a `use` item that names several of the folder's names at once writes:
       `use crate::<folder>::{ A, B };` names no one re-exported name, so the per-name rewrites above never meet it. The
       folder is written whole, so its segments become those of the folder its index lands in.
       */
      reexports.push(
        {
          from: `crate::${indexFolder}::`,
          to: `crate::${targetFolder}::`,
        },
        {
          from: `${indexFolder}::`,
          to: `${targetFolder}::`,
        },
      );

    }
    for (const split of answer.splitIndexes) {
      /**
       The segments a user's path names the index's own folder by, which its file path under the source root gives.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(split.source,),
        sourceRoot,
      },).split('/',).join('::',);
      for (const reexported of split.reexportedNames) {
        reexports.push({
          from: `${indexFolder}::${reexported}`,
          to: `${split.modulePath}::${reexported}`,
        },);
      }
    }

    /**
     The same rewrites, longest old path first, so a nested folder's own path is written before the folder above it.
     */
    reexports.sort(function longestFirst(left, right): number {
      return right.from.length - left.from.length;
    },);
  }
  /**
   Each index the folder's own index was split into, with the target path this move writes it at.

   A folder this move leaves standing writes no index a split answered: its own index stands where it is, losing the lines
   of the files that leave, and each target folder a leaving file lands in gets its index from the leaving reading.
   */
  const splitIndexes: readonly SplitIndexPlacement[] = !theFolderGoes
    ? []
    : levelTake
      ? answer.splitIndexes.map(function withoutTheLevel(split): SplitIndexPlacement {
        return {
          ...split,
          target: withoutLevel({
            path: split.target,
            sourceRoot,
          },),
        };
      },)
      : answer.splitIndexes;
  /**
   Every path this move removes, which is the old index each split replaced.

   A folder this move leaves standing removes none: its own index is rewritten where it stands, never unlinked, so no path
   a split answered is both written and removed.
   */
  const removed: readonly string[] = !theFolderGoes
    ? []
    : answer.removedIndexes.map(function underTheCrate(path): string {
      return `src/${path}`;
    },);
  /**
   Every folder this move carries away, which every file it writes is asked about before the write.
   */
  const carried: readonly CarriedFolder[] = carriedFoldersOf({ paths, },);
  /**
   The source folders standing inside the moved one, which a `crate::` path names instead of the folder this move carries:
   a child folder is a folder of its own in the plan's move order, and this move rewrites no part of its path.
   */
  const childFolders: ReadonlySet<string> = await sourceFoldersInside({
    crateRoot,
    folder: sourceFolder,
  },);
  /**
   The folder-and-module pairs of every name a moved file's `#[path]` line declares.

   A file whose own name is the stem of the file such a line names is declared under the name the line gives, and the
   move's placement table is keyed by the file's stem: a path that names the declared name reaches no pair, so the pair is
   written here from the line the declaring file writes.
   */
  const declaredPairs: PathRewrite[] = [];
  /**
   Every file of this move that can declare a name: the files it places, and the indexes a split answered, whose own
   files no placement carries.
   */
  const declaringFiles: readonly string[] = [...new Set([
    ...placements.map(function placed(one): string {
      return one.source;
    },),
    ...answer.splitIndexes.map(function split(one): string {
      return one.source;
    },),
  ],),];
  for (const declaringPath of declaringFiles) {
    if (!declaringPath.endsWith('.rs',)) continue;
    /**
     The declaring file's own text, which holds the attribute and the name beside it.
     */
    const declaring: string | null = await textOrNothing({ path: join(
      crateRoot,
      'src',
      declaringPath,
    ), });
    if (declaring === null) continue;
    /**
     The segments a user's path names the declaring file's own folder by.
     */
    const declaringFolder: string = modulePathOfFolder({
      path: dirname(declaringPath,),
      sourceRoot,
    },).split('/',).join('::',);
    for (const found of declaring.matchAll(
      /#\[path = "(?<file>[^"]+\.rs)"\]\s*(?:\r?\n\s*)*(?:pub(?:\([^)]*\))?\s+)?mod (?<name>[A-Za-z0-9_]+);/gu,
    )) {
      /**
       The file the attribute names and the name the declaration gives it.
       */
      const file: string | undefined = found.groups?.['file'];
      const name: string | undefined = found.groups?.['name'];
      if (file === undefined || name === undefined) continue;
      /**
       The placement of the file the attribute names, which stands in the declaring file's own folder.
       */
      const target: FilePlacement | undefined = placements.find(function isThatFile(one): boolean {
        return `src/${dirname(declaringPath,)}/${file}` === `src/${one.source}`;
      },);
      if (target === undefined || target.module === name) continue;
      declaredPairs.push({
        from: `${declaringFolder}::${name}`,
        to: `${folderPathOfPlacement({ placement: target, },)}::${name}`,
      },);
    }
  }
  /**
   The path each target folder has after the move, which a line naming a folder is rewritten to.
   */
  const folderPaths: ReadonlyMap<string, string> = targetFolderPaths({ placements, },);
  /**
   The segments each target folder is named by after the move, which a `crate::` path holds and no source root enters.
   */
  const modulePaths: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [string, string] {
    return [placement.targetFolder, placement.modulePath,];
  },),);
  /**
   Every folder inside the moved folder, named whole: a `use` item that names a nested folder's several re-exports in one
   brace group writes the folder's path and no module of it, so the per-module rewrite above reaches no such line, and the
   folder's own path is rewritten to the path of the folder its files land in.
   */
  for (const placement of placements) {
    /**
     The nested folder's own path under the moved folder, and empty for a file standing beside the moved folder's index.
     */
    const nested: string = relative(
      sourceFolder,
      dirname(placement.source,),
    );
    if (nested === '' || nested.startsWith('..',)) continue;
    /**
     The segments a user's path names the nested folder by, before and after the move.
     */
    const stood: string = modulePathOfFolder({
      path: dirname(placement.source,),
      sourceRoot,
    },).split('/',).join('::',);
    const goes: string = modulePathOfFolder({
      path: dirname(placement.target,),
      sourceRoot,
    },).split('/',).join('::',);
    /**
     The whole path of the nested folder, once for the folder rather than once for each of its files, and written only
     where no second target folder stands for it: a folder whose files land in several of them is named by a page's
     sentence, and a program's own path for it stands as it is.
     */
    if (paths.some(function namesTheFolder(one): boolean {
      return one.from === `src/${dirname(placement.source,)}/`;
    },)) continue;
    const targetsOfTheNestedFolder: readonly string[] = [...new Set(placements.filter(function standsInside(one): boolean {
      return dirname(one.source,) === dirname(placement.source,);
    },).map(function folderOf(one): string {
      return dirname(one.target,);
    },),),];
    paths.push(
      {
        from: `${stood}::`,
        to: `${goes}::`,
      },
      {
        from: `src/${dirname(placement.source,)}/`,
        to: `src/${dirname(placement.target,)}/`,
        ...(targetsOfTheNestedFolder.length > 1 ? { aListOfEveryTargetFolder: true, } : {}),
      },
    );
  }
  /**
   The rewrites above, appended after the folder's own, longest old path first again.
   */
  paths.sort(function longestFirst(left, right): number {
    return right.from.length - left.from.length;
  },);
  /**
   The target folder of each placed file, keyed by its path under the crate's root, which the widening reads a user's
   folder from.
   */
  const folderOf: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [string, string] {
    return [`src/${placement.source}`, placement.targetFolder,];
  },),);
  /**
   The old path of each moved file, so its rewritten text is written at its new path.
   */
  const newPathOf: ReadonlyMap<string, string> = new Map(placementMoved.map(function byOldPath(path): [string, string] {
    return [path.from, path.to,];
  },),);
  /**
   The crate's sources and ledgers, its two release documents, and the TypeScript, `mise.toml` and `e2e/` paths beside
   them that name sources.
   */
  const read: readonly string[] = await filesToRewrite({ options, },);
  /**
   The new text of every file, keyed by the path under the crate's root after the move.
   */
  const texts: Map<string, string> = new Map();
  /**
   Every file outside the moved folder whose text changed, with the lines that changed.
   */
  const rewritten: RewrittenFile[] = [];
  /**
   Every item this move widens, with the proof that a user reaches it from another target folder, and every field it
   widens with the type whose visibility it takes.
   */
  const widened: Widened[] = [];
  const widenedFields: WidenedField[] = [];
  /**
   The old and new text of every source file, keyed by the path under the crate's root before the move.
   */
  const oldSourceText: Map<string, string> = new Map();
  const newSourceText: Map<string, string> = new Map();
  /**
   The crate root's own file, before the move.
   */
  const crateRootFile: string = `src/${underSourceRoot({
    sourceFolder: sourceRoot,
    path: 'lib.rs',
  },)}`;
  for (const path of read) {
    if (!existsSync(path,)) continue;
    const text: string = await readFile(
      path,
      'utf8',
    );
    const pathUnderCrate: string = relative(
      crateRoot,
      path,
    );
    if (pathUnderCrate.startsWith('src/',)) oldSourceText.set(pathUnderCrate, text,);
    /**
     The placement of this file, when this move places it, which a moved file is widened by.
     */
    const placedHere: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
      return `src/${placement.source}` === pathUnderCrate;
    },);
    /**
     The path the text is written at: a placed file's own target, and every other entry of the source root moved up one
     level when this move takes the level.
     */
    const writtenAt: string = newPathOf.get(pathUnderCrate,)
      ?? (levelTake
        ? withoutLevel({
          path: pathUnderCrate,
          sourceRoot,
        },)
        : pathUnderCrate);
    /**
     Each relative `include_str!`, `include_bytes!` or `include!` path this file writes that names a file the move carries
     elsewhere: the path is read from the file's own folder, which the move changes.
     */
    const includeRewrites: ReadonlyMap<string, string> = pathUnderCrate.endsWith('.rs',)
      ? includeRewritesOf({
        source: pathUnderCrate,
        newSource: writtenAt,
        text,
        movedPaths: newPathOf,
      },)
      : new Map();
    /**
     Whether this move can change the file's text at all: a level take changes every path, a file naming the moved folder
     has its paths rewritten, a file holding a `#[path]` attribute or a `super::` path can change without naming the
     folder, because its sibling lands in another target folder, a file this move places can be widened, and a file whose
     `include!` path names a moved file changes with both ends.
     */
    const mayChange: boolean = levelTake
      || text.includes(oldFolder,)
      || text.includes('#[path =',)
      || text.includes('super::',)
      || placedHere !== undefined
      || includeRewrites.size > 0;
    if (!mayChange) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, text,);
      continue;
    }
    /**
     The text with every path rewritten, and the crate root's declaration given to the shelf when this file is that root.
     */
    let next: string = rewriteText({
      text,
      folder: oldFolder,
      sourceFolder: options.sourceFolder,
      placements,
      paths,
      reexports,
      superRewrites: superRewritesOf({
        source: pathUnderCrate,
        placements,
      },),
      bracedUses: bracedUseRewritesOf({
        text,
        source: pathUnderCrate,
        oldFolder,
        placements,
        theFolderGoes,
      },),
      declaredPairs,
      bareFolder: !path.endsWith('.ts',),
      namesEveryTargetFolder: path.endsWith('.md',),
      pathAttributes: await pathAttributeRewritesOf({
        source: pathUnderCrate,
        placements,
        text,
        crateRoot,
        sourceRoot,
      },),
      includes: includeRewrites,
      theFolderGoes,
    },);
    /**
     The narrowing this move widens: an item a user reaches from another target folder after the move, which the move
     writes `pub(crate)` and prints.
     */
    if (placedHere !== undefined && path.endsWith('.rs',)) {
      const widening: { readonly text: string; readonly widened: readonly Widened[]; readonly fields: readonly WidenedField[]; } = widenedTextOf({
        text: next,
        source: pathUnderCrate,
        placement: placedHere,
        folderOf,
        oldSourceText,
        ...(leavingFiles === undefined ? {} : { movedSources: new Set(leavingFiles.sources,), }),
      },);
      next = widening.text;
      widened.push(...widening.widened,);
      widenedFields.push(...widening.fields,);
    }
    if (levelTake) {
      next = dropOneParent({
        text: next,
        path: pathUnderCrate,
      },);
    }
    if (pathUnderCrate === crateRootFile) {
      next = theFolderGoes
        ? crateRootText({
          text: next,
          oldFolder,
          placements,
          group,
        },)
        : crateRootDeclaring({
          text: next,
          placements: placements.filter(function leaves(placement): boolean {
            if (leavingFiles === undefined) return false;
            return leavingFiles.sources.includes(placement.source,)
              && !existsSync(join(
                crateRoot,
                'src',
                dirname(placement.target,),
              ),);
          },),
          group,
        },);
    }
    if (next === text) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, text,);
      continue;
    }
    /**
     Whether this move removes the file it rewrote: a split folder's old index is carried into the indexes it becomes, so
     neither its rewritten text nor the formatter's list may name a path the same move unlinks.
     */
    const removedHere: boolean = removed.includes(pathUnderCrate,);
    if (removedHere) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, next,);
      continue;
    }
    /**
     The file's own two halves, which must name one place for every folder this move carries: a file that writes one
     folder's name as a path the move rewrites and as a spelling it does not is refused before anything is written.
     */
    const disagreements: readonly string[] = spellingsThatDisagree({
      path: writtenAt,
      before: text,
      after: next,
      carried,
      rewrites: paths,
      sourceRoot,
      childFolders,
    },);
    if (disagreements.length > 0) throw new SourceFolderMoveRefusal(disagreements.join(' ',),);
    texts.set(writtenAt, next,);
    if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, next,);
    if (!placementMoved.some(function isMoved(path): boolean {
      return path.from === pathUnderCrate;
    },)) {
      rewritten.push({
        path: writtenAt,
        lines: changedLines({
          before: text,
          after: next,
        },),
      },);
    }
  }
  /**
   The `uses/` links the move renames, writes beside the ones a standing folder keeps, and removes.
   */
  const linkAnswer: {
    readonly links: readonly MovedPath[];
    readonly made: readonly MadeLink[];
    readonly removed: readonly string[];
  } = await linkMoves({
    crateRoot,
    sourceFolder,
    oldFolder,
    placements,
    newSourceText,
    sourceRoot,
    folderPaths,
    modulePaths,
    levelTake,
    ...(leavingFiles === undefined ? {} : { leaving: leavingFiles, }),
  },);
  const links: readonly MovedPath[] = linkAnswer.links;
  /**
   Every link this move would write whose name already holds a link pointing where the move would point it: an earlier
   move of another folder that lands in the same target folder wrote it, so the move keeps it and writes nothing.
   */
  const alreadyAimed: ReadonlySet<string> = await linksAlreadyAimed({
    crateRoot,
    links,
    sourceFolder,
    sourceRoot,
    levelTake,
    folderPaths,
  },);
  /**
   Every path this move renames: the placed files, the links, and, when the level goes, every other entry of the source
   root's folder. The level's own list leaves out every path a placement or a link already carries, so nothing is renamed
   twice.
   */
  const moved: readonly MovedPath[] = [
    ...placementMoved,
    ...levelTake ? await levelMoves({
      crateRoot,
      sourceRoot,
      taken: new Set([...placementMoved, ...links,].map(function oldPath(path): string {
        return path.from;
      },).concat(removed,),),
    },) : [],
    ...links,
  ].filter(function notAlreadyAimed(path): boolean {
    return !alreadyAimed.has(path.from,);
  },);
  await refuseTakenLinkNames({
    crateRoot,
    moved,
  },);
  /**
   The allow list's new text, worked out from the lines the move renames, deletes and adds.
   */
  const allowList: WritePlan['allowList'] = await planAllowList({
    crateRoot,
    oldFolder,
    sourceFolder,
    placements,
    links,
    removed,
    oldSourceText,
    newSourceText,
    folderPaths,
    modulePaths,
    levelTake,
    sourceRoot,
    group,
    splitIndexes,
  },);
  if (allowList.report.added.some(function unproven(line): boolean {
    return line.usedBy.length === 0 || line.stoodBefore.length === 0;
  },)) {
    for (const entry of allowList.report.added) if (entry.usedBy.length === 0 || entry.stoodBefore.length === 0) console.error('DBG unproven', JSON.stringify(entry,),);
    throw new SourceFolderMoveRefusal(
      `'${allowList.path}' would gain a line for a use no file pair of the tree proves: ${allowList.report.added.map(function named(line): string {
        return line.line;
      },).join('; ',)}`,
    );
  }
  /**
   The published-name list, whose keys the move renames in place.
   */
  const itemList: WritePlan['itemList'] = await planItemList({
    crateRoot,
    oldFolder,
    placements,
    sourceRoot,
    newPathOf,
    levelTake,
    ...(leavingFiles === undefined ? {} : {
      oldModulePath: modulePrefixOf({
        path: sourceRoot === ''
          ? sourceFolder
          : sourceFolder === sourceRoot
            ? ''
            : sourceFolder.slice(sourceRoot.length + 1,),
      }),
    }),
  },);
  /**
   The planning data's own rows for single items, whose key names the module of a file this move renames: a row keyed
   `<module>::<item>` would otherwise name a module the tree no longer holds, which the next folder's reading refuses.
   */
  const itemRows: string | undefined = await rewrittenItemRows({
    options,
    placements,
  },);
  if (itemRows !== undefined) texts.set(relative(
    crateRoot,
    options.dataPath,
  ), itemRows,);
  /**
   The shelf's own index file, whose child line the move writes when it places a folder under that shelf.
   */
  for (const [path, text] of await shelfTexts({
    crateRoot,
    placements,
    group,
    texts,
  },)) texts.set(path, text,);
  /**
   Each target folder's index, with the list the move wrote and the text it wrote there.
   */
  const indexes: {
    readonly reports: readonly IndexReport[];
    readonly texts: ReadonlyMap<string, string>;
    readonly merged: readonly SplitIndexPlacement[];
  } = await planIndexes({
    crateRoot,
    placements,
    blocks,
    newSourceText,
    splitIndexes,
    group,
    data,
    rewrittenTexts: texts,
    ...(leavingFiles === undefined ? {} : { leaving: leavingFiles, }),
  },);
  for (const [path, text] of indexes.texts) texts.set(path, text,);
  /**
   Every index this move replaced: the ones a split answered, and the one-folder indexes it merged into an index that stood.
   */
  const replacedIndexes: readonly SplitIndexPlacement[] = [...splitIndexes, ...indexes.merged,];
  /**
   The page the old indexes' top docs are kept on, which a move that replaces no index leaves alone.

   A folder that keeps standing keeps its own index, so the record of an index this move retired is the answer's only
   while no file of the folder stays: a page that named an index the tree still holds would say an index was retired that
   stands.
   */
  const oldTopDocs: WritePlan['oldTopDocs'] = await planOldTopDocs({
    crateRoot,
    oldFolder: sourceFolder,
    splitIndexes: replacedIndexes,
    retiredIndexTopDocs: leavingFiles === undefined ? answer.retiredIndexTopDocs : [],
    message: options.message ?? '',
  },);
  if (oldTopDocs !== undefined) texts.set(oldTopDocs.path, oldTopDocs.text,);
  /**
   The paths this move removes, and no path it writes: a split whose target index stands at the path of the index it
   replaces writes that index and keeps it, because a path unlinked after its write leaves a folder with no index at all
   and a formatter handed a path that is no longer there.
   */
  const removedPaths: readonly string[] = removed.filter(function stillRemoved(path): boolean {
    return !texts.has(path,);
  },);
  return {
    sourceRoot,
    levelTake,
    folderPaths,
    moved,
    rewritten,
    texts,
    allowList,
    itemList,
    index: indexes.reports,
    splitIndexes: replacedIndexes,
    removed: removedPaths,
    linksMade: linkAnswer.made,
    removedLinks: linkAnswer.removed,
    widened,
    widenedFields,
    widening: wideningSummaryOf({
      widened,
      widenedFields,
    },),
    oldTopDocs,
    carried,
    rewrites: paths,
    childFolders,
  };
}

/**
 The page that keeps the top docs of the indexes a move replaced, with each record appended under the path of the index it
 keeps and the commit the move is made on.

 An old index's `What:`/`Why:` paragraph is carried into no new index, because it speaks of a folder that no longer stands,
 and no sentence of it may be lost: the move appends it to
 `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md` in the same commit as the move
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 7: what the index of a target folder opens with, and
 what becomes of an old index's top doc").

 @param options - the crate's root, the folder this move was handed, each index the split answered, the whole top doc of
 each index the move retires without carrying a line of it, and the message the move's one commit is made with

 @returns the page's path and new text with the count of records appended, and nothing when no index was replaced

 @example
 ```ts
 const page = await planOldTopDocs({ crateRoot, oldFolder: 'lock', splitIndexes, retiredIndexTopDocs: [], message });
 ```
 */
async function planOldTopDocs({ crateRoot, oldFolder, splitIndexes, retiredIndexTopDocs, message, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly retiredIndexTopDocs: readonly RetiredIndexTopDoc[];
  readonly message: string;
}): Promise<{ readonly path: string; readonly text: string; readonly paragraphs: number; } | undefined> {
  /**
   Each record the page holds: the paragraph a replaced index gave back, under the folder this move was handed, and the
   whole top doc of each index the move retires, under the path that index stood at. A text two records hold stands once.
   */
  const records: readonly { readonly source: string; readonly text: string; }[] = [...new Map<string, string>([
    ...splitIndexes.map(function paragraphOf(split): [string, string] {
      return [split.oldParagraph, split.source,];
    },),
    ...retiredIndexTopDocs.map(function retired(one): [string, string] {
      return [one.topDoc, one.source,];
    },),
  ],),].map(function record([text, source]): { readonly source: string; readonly text: string; } {
    return { source, text, };
  },).filter(function isParagraph(record): boolean {
    return record.text.trim() !== '';
  },);
  if (records.length === 0) return undefined;
  /**
   The page's own path under the crate's root.
   */
  const path = OLD_TOP_DOCS_PAGE;
  /**
   The page as it stands, which a move that replaces an index always holds already.
   */
  const before: string | null = await textOrNothing({ path: join(
    crateRoot,
    path,
  ), },);
  if (before === null) {
    throw new SourceFolderMoveRefusal(
      `this move replaces the index of '${oldFolder}', whose \`What:\`/\`Why:\` paragraph no new index carries, and the page that keeps it, '${path}', is not there: the move refuses rather than lose a sentence of the old index`,
    );
  }
  /**
   Each record, with the path of the index it keeps and the commit its move is made on.
   */
  const appended: readonly string[] = records.map(function entry(record): string {
    return [
      `### \`${record.source}\``,
      '',
      `The commit \`${message.split('\n',)[0] ?? ''}\` moved this folder.`,
      '',
      '````text',
      record.text,
      '````',
      '',
    ].join('\n',);
  },);
  return {
    path,
    text: `${before.replace(/\n+$/gu, '',)}\n\n${appended.join('\n',)}`,
    paragraphs: records.length,
  };
}

/**
 A manifest's text, with the paths of the crate's source root's own level rewritten.

 The crate's root files and its two test targets stand directly under `src/` once the level goes, and this move takes the
 level of every path under it: a `path` line's `src/<source root>/` becomes `src/`, because every folder with it moves.

 @param options - the manifest's text and the source root the move takes

 @returns the text with each of its paths rewritten

 @example
 ```ts
 manifestText({ text: 'path = "src/lib.rs"', sourceRoot: 'native' }); // 'path = "src/lib.rs"'
 ```
 */
function manifestText({ text, sourceRoot, }: {
  readonly text: string;
  readonly sourceRoot: string;
},): string {
  return text.split(`src/${sourceRoot}/`,).join('src/',);
}

/**
 One Rust file's text with every `include_str!`, `include_bytes!`, `include!` and `#[path]` that reaches outside `src/`
 brought back one level.

 A file under the source root moves up one level with every other file there, so a relative path to a file that also moves
 stays right and a relative path that leaves `src/` reaches one folder too high. The count of `../` such a path carries is
 compared with the number of segments between `src/` and the file's own folder: a path with that many, or more, leaves the
 source root, and loses one.

 @param options - the file's text and its path under the crate's root before the move

 @returns the text with each such path one `../` shorter

 @example
 ```ts
 dropOneParent({ text: 'include_str!("../../../README.md")', path: 'src/foundation/x_tests.rs' }); // 'include_str!("../../README.md")'
 ```
 */
function dropOneParent({ text, path, }: {
  readonly text: string;
  readonly path: string;
},): string {
  /**
   The number of segments between `src/` and the file's own folder, which is also the count of `../` that stands at `src/`.
   */
  const depth: number = dirname(path,).split('/',).length;
  return text.replace(
    /(include_(?:str|bytes)!\s*\(\s*"|include!\s*\(\s*"|#\[path = ")((?:\.\.\/)+)/gu,
    function oneLevelShorter(whole, head: string, ups: string): string {
      /**
       The count of `../` the path carries.
       */
      const count: number = ups.split('../',).length - 1;
      if (count < depth) return whole;
      return `${head}${ups.slice('../'.length,)}`;
    },
  );
}

/**
 The target one renamed link holds after the move, written relative to the folder the link now stands in.

 A link's target is a folder. A link that points at the folder this move splits takes the target folder its own new name
 spells, which is the only place that folder's path is written; every other link's target is another folder, which keeps
 its path with the source root's own level taken off it.

 @param options - the path the link pointed at, the link's new path, the crate's root, the moved folder's path under
 `src/`, the source root and whether this move takes the level

 @returns the target the link holds after the move, relative to the folder the link stands in

 @example
 ```ts
 linkTargetAfterTheMove({ oldTarget: '/repo/package/git-policy/cli/src/native/invocation', newLink: '/repo/package/git-policy/cli/src/a_group/the_lock/uses/invocation', crateRoot, sourceFolder: 'invocation', sourceRoot: 'native', levelTake: true });
 ```
 */
function linkTargetAfterTheMove({ oldTarget, newLink, crateRoot, sourceFolder, sourceRoot, levelTake, folderPaths }: {
  readonly oldTarget: string;
  readonly newLink: string;
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly folderPaths: ReadonlyMap<string, string>;
}): string {
  /**
   The folder the link pointed at, as a path under the crate's root.
   */
  const underTheCrate: string = relative(
    crateRoot,
    oldTarget,
  );
  /**
   The moved folder's own path under the crate's root, which a link to it names.
   */
  const movedFolder: string = `src/${sourceFolder}`;
  /**
   Whether the link pointed at the folder this move splits, or at something inside it.
   */
  const insideTheMove: boolean = underTheCrate === movedFolder || underTheCrate.startsWith(`${movedFolder}/`,);
  /**
   The folder the link points at after the move: the folder its own new name spells, and otherwise the same folder with
   the source root's level taken off it.
   */
  /**
   The target folder the link's own new name spells, which is the name of the folder the link now points at.
   */
  const spelled: string = lastSegment({ path: relative(
    crateRoot,
    newLink,
  ), },);
  const folder: string = insideTheMove
    ? join(
      crateRoot,
      'src',
      folderPaths.get(spelled,) ?? spelled,
    )
    : join(
      crateRoot,
      levelTake ? withoutLevel({ path: underTheCrate, sourceRoot, },) : underTheCrate,
    );
  return relative(
    dirname(newLink,),
    folder,
  );
}

/**
 One path under `src/` with the source root's level taken off it.

 @param options - the path and the source root the move takes

 @returns the path with the source root's folder removed from its front

 @example
 ```ts
 withoutLevel({ path: 'native/a_group/a_folder/x.rs', sourceRoot: 'native' }); // 'a_group/a_folder/x.rs'
 ```
 */
function withoutLevel({ path, sourceRoot, }: {
  readonly path: string;
  readonly sourceRoot: string;
},): string {
  /**
   The path of a file the crate's own reading names, which carries the crate's `src/` in front of the source root.
   */
  const underSrc: string = `src/${sourceRoot}/`;
  if (path.startsWith(underSrc,)) return `src/${path.slice(underSrc.length,)}`;
  const prefix: string = `${sourceRoot}/`;
  return path.startsWith(prefix,) ? path.slice(prefix.length,) : path;
}

/**
 One folder's path under `src/` after the move, as a line of the allow list writes it.

 Only the source root's own level moves beside the moved folder, so every other folder keeps its path with that one level
 taken off. A line whose two ends land in one folder tolerates nothing, because the folder rule reads a use inside one
 folder as no folder dependency at all (`layout_folder_uses.rs`, `group_by_folder`).

 @param options - the path the line writes, whether this move takes the level and the source root

 @returns the folder's path after the move, under `src/`

 @example
 ```ts
 folderAfterTheMove({ path: 'src/native/reader_folder', levelTake: true, sourceRoot: 'native' }); // 'src/reader_folder'
 ```
 */
function folderAfterTheMove({ path, levelTake, sourceRoot, }: {
  readonly path: string;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
},): string {
  /**
   The path with the crate's `src/` always in front of it, which a line of the list writes.
   */
  const underSrc: string = path.startsWith('src/',) ? path : `src/${path}`;
  return levelTake ? withoutLevel({ path: underSrc, sourceRoot, },) : underSrc;
}

/**
 The path of each target folder under `src/` after the move, read from where its files land.

 @param options - the placements the move writes

 @returns each target folder's path under `src/`

 @example
 ```ts
 targetFolderPaths({ placements }); // Map { 'the_lock' => 'a_group/the_lock' }
 ```
 */
function targetFolderPaths({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): ReadonlyMap<string, string> {
  /**
   Each target folder's own path, the folder in front of the file name.
   */
  const paths: Map<string, string> = new Map();
  for (const placement of placements)
    paths.set(placement.targetFolder, dirname(placement.target,),);
  return paths;
}

/**
 Every target folder the move writes, each once, in code unit order.

 @param options - the placements the move writes

 @returns each target folder's name

 @example
 ```ts
 targetsOf({ placements }); // ['the_lock']
 ```
 */
function targetsOf({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): readonly string[] {
  return [...new Set(placements.map(function targetOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted();
}

/**
 The module path a target folder's items are named by: its own segments under `src/`, joined by `::`.

 @param options - the target folder's own path under `src/`, as `folderPaths` reads it

 @returns the segments a `crate::` path names the folder by

 @example
 ```ts
 modulePrefixOf({ path: 'a_group/the_lock' }); // 'a_group::the_lock'
 modulePrefixOf({ path: 'the_lock' }); // 'the_lock'
 ```
 */
function modulePrefixOf({ path, }: {
  readonly path: string;
},): string {
  return path.split('/',).join('::',);
}

/**
 Every entry under the source root's folder that this move does not place, with the path it moves to.

 The level take renames every file, link and other entry of the source root's folder one level up, because the crate
 root's modules stand directly under `src/` once the level goes.

 @param options - the crate's root, the source root's path under `src/` and the placements the move writes

 @returns each entry's old path and its new one

 @example
 ```ts
 await levelMoves({ crateRoot, sourceRoot: 'native', placements });
 ```
 */
async function levelMoves({ crateRoot, sourceRoot, taken, }: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly taken: ReadonlySet<string>;
},): Promise<readonly MovedPath[]> {
  /**
   Each entry's own path under the source root's folder.
   */
  const entries: readonly string[] = await everyEntryUnder({
    folder: join(
      crateRoot,
      'src',
      sourceRoot,
    ),
  },);
  return entries.map(function oneLevelUp(path): MovedPath {
    return {
      from: `src/${sourceRoot}/${path}`,
      to: `src/${path}`,
    };
  },).filter(function notAlreadyCarried(path): boolean {
    return !taken.has(path.from,);
  },);
}

/**
 Every entry below one folder, files, links and the rest alike, each once.

 @param options - the folder to walk and, for a nested call, the path of that folder under the one the walk started at

 @returns each entry's path under the folder the walk started at, in code unit order

 @example
 ```ts
 await everyEntryUnder({ folder: '/repo/package/git-policy/cli/src' });
 ```
 */
async function everyEntryUnder({ folder, below = '', }: {
  readonly folder: string;
  readonly below?: string | undefined;
},): Promise<readonly string[]> {
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   Every entry's own path, and what each folder below holds.
   */
  const paths: string[] = [];
  for (const entry of entries) {
    const path: string = below === '' ? entry.name : `${below}/${entry.name}`;
    if (entry.isDirectory()) {
      paths.push(...await everyEntryUnder({
        folder: join(
          folder,
          entry.name,
        ),
        below: path,
      },),);
      continue;
    }
    paths.push(path,);
  }
  return paths.toSorted();
}

/**
 Every file the rewrite reads: the crate's sources and ledgers, its two release documents, and the TypeScript and
 `mise.toml` paths of the folders that name sources.

 @param options - the move's options, which name the crate and the folders beside it

 @returns every file's absolute path, each once

 @example
 ```ts
 const paths = await filesToRewrite({ options });
 ```
 */
async function filesToRewrite({ options, }: {
  readonly options: MoveOptions;
},): Promise<readonly string[]> {
  const { crateRoot, } = options;
  /**
   The crate's own sources and the two lists beside them, walked once.
   */
  const own: readonly string[] = (await sourceTreeFiles({
    root: join(
      crateRoot,
      'src',
    ),
  },)).filter(function isRead(path): boolean {
    if (path.endsWith('items_nameable_from_outside_release.txt',)) return false;
    if (path.endsWith('.json',)) return !path.includes('/word_merge_corpus/',);
    return path.endsWith('.rs',) || path.endsWith('.txt',);
  },);
  /**
   The TypeScript and `mise.toml` files of this package's harness folders.
   */
  const harness: string[] = [join(
    crateRoot,
    'mise.toml',
  ),];
  for (const folder of ['bin', 'e2e',]) {
    const root: string = join(
      crateRoot,
      folder,
    );
    if (!existsSync(root,)) continue;
    for (const path of await sourceTreeFiles({ root, },))
      if (path.endsWith('.ts',) || path.endsWith('.toml',) || (folder === 'e2e' && path.endsWith('.md',))) harness.push(path,);
  }
  /**
   The same for every folder beside the crate that names this crate's sources, such as the fuzz drivers.
   */
  for (const beside of options.besideTheCrate ?? []) {
    if (!existsSync(beside,)) continue;
    for (const path of await sourceTreeFiles({ root: beside, },))
      if (path.endsWith('.ts',) || path.endsWith('.toml',)) harness.push(path,);
  }
  /**
   The crate's own prose and data outside `src/`, which name source paths too: its two release documents, its design
   page, its Clippy configuration and its test image's recipe. A `.json` file under `src/` is one of these when it is not
   a fixture of another program's bytes.
   */
  const prose: readonly string[] = [join(
    crateRoot,
    'clippy.toml',
  ), join(
    crateRoot,
    'DESIGN.md',
  ), join(
    crateRoot,
    'native-test-base.Containerfile',
  ),];
  return [
    ...own,
    ...harness,
    ...prose,
    join(
      crateRoot,
      'README.md',
    ),
    join(
      crateRoot,
      'SPEC.md',
    ),
    /**
     The manifest, whose `[lib]` and `[[test]]` `path` lines name the crate's root files and its test targets: a `path`
     line follows the file it names on every move, not only on the move that takes the source root's level.
     */
    join(
      crateRoot,
      'Cargo.toml',
    ),
    /**
     The file rule's list, whose `index-item` keys hold a source path and a `crate::` path alike, both of which a move
     rewrites. The folder rule's list is the move's own to write (`planAllowList`), so it is not read here.
     */
    join(
      crateRoot,
      'layout-allow-list',
      'file-rule.txt',
    ),
  ].filter(function first(path, position, all): boolean {
    return all.indexOf(path,) === position;
  },).filter(function notThisTool(path): boolean {
    /**
     The two files of this tool itself: its own source, whose TSDoc examples and ledger of the paths a move met are its own
     sentences rather than a program's references to the crate, and its own unit test file, whose fixture strings spell the
     folders and crate paths of the made-up crates its controls build. A move rewrites no path in either, and no string of
     one is a second spelling of a folder the move carries.
     */
    return !THIS_TOOLS_OWN_FILES.some(function isThisTool(file): boolean {
      return path === join(
        crateRoot,
        'bin',
        file,
      );
    },);
  },);
}

/**
 The last segment of a path.

 @param path - a path with at least one segment

 @returns everything after the last slash

 @example
 ```ts
 lastSegment({ path: 'lock' }); // 'lock'
 ```
 */
function lastSegment({ path, }: {
  readonly path: string;
},): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}

/**
 Whether one path is a file only tests compile, which the crate's layout rules never read as a module of the folder.

 A file whose own name ends `_tests.rs` or `_test.rs`, one named `tests.rs`, and one standing in a folder named `tests`
 are the four shapes the module tree leaves out (`package/linter/monochromatic-lint/src/layout_module_tree.rs`, its top
 doc).

 @param options - the file's path under the crate's root

 @returns whether only tests compile the file

 @example
 ```ts
 isATestFile({ path: 'src/native/lock/index_lock_tests.rs' }); // true
 isATestFile({ path: 'src/native/lock/index_lock.rs' }); // false
 ```
 */
function isATestFile({ path }: {
  readonly path: string;
},): boolean {
  /**
   The path's segments, the last of which is the file's own name.
   */
  const segments: readonly string[] = path.split('/',);
  /**
   The file's own name.
   */
  const name: string = segments.at(-1,) ?? '';
  if (name.endsWith('_tests.rs',) || name.endsWith('_test.rs',) || name === 'tests.rs') return true;
  return segments.slice(0, -1,).includes('tests',);
}

/**
 The text of one file as the crate's layout rules read it: no test file at all, and no item `#[cfg(test)]` gates.

 The two layout rules read production code only (`package/linter/monochromatic-lint/src/layout_source_facts.rs`, its top
 doc): a file only tests compile is no module of the folder, and an item marked for test builds is skipped with
 everything inside it. A line an allow-list entry is written for must rest on a use that reading can see, so every proof
 and every folder-use reading a move makes goes through this text.

 @param options - the file's text and its path under the crate's root

 @returns the text the rules read, and empty for a file only tests compile

 @example
 ```ts
 productionTextOf({ text: 'pub fn a() {}\n#[cfg(test)]\nmod b;\n', path: 'src/native/lock/x.rs' }); // 'pub fn a() {}\n'
 ```
 */
function productionTextOf({ text, path }: {
  readonly text: string;
  readonly path: string;
},): string {
  if (isATestFile({ path, },)) return '';
  /**
   The lines the rules read, in the file's own order.
   */
  const kept: string[] = [];
  /**
   The file's lines, and the position the walk stands at.
   */
  const lines: readonly string[] = text.split('\n',);
  let at = 0;
  while (at < lines.length) {
    /**
     The line's own text, without the spaces in front of it.
     */
    const line: string = lineOf({ lines, position: at, },).trim();
    if (!line.startsWith('#[cfg(test)]',)) {
      kept.push(lineOf({ lines, position: at, },),);
      at += 1;
      continue;
    }
    at += 1;
    /**
     The attributes that stand between the gate and the item it gates, on lines of their own.
     */
    while (at < lines.length
      && lineOf({ lines, position: at, },).trim().startsWith('#[',)
      && !lineOf({ lines, position: at, },).includes('{',)
      && !lineOf({ lines, position: at, },).includes(';',)) at += 1;
    if (at >= lines.length) break;
    /**
     The item's first line, which the walk drops with its body.
     */
    at += 1;
    /**
     How many braces stand open inside the item's body, which a `use` or a `mod` line never opens.
     */
    let open: number = 0;
    let scanned: number = at - 1;
    while (scanned < lines.length) {
      for (const character of lineOf({ lines, position: scanned, },)) {
        if (character === '{') open += 1;
        if (character === '}') open -= 1;
      }
      if (open <= 0) break;
      scanned += 1;
    }
    at = Math.max(
      at,
      scanned + 1,
    );
  }
  return kept.join('\n',);
}

/**
 The rewritten text of one file, with every module path and source path the moved folder's names stand for.

 @param options - the file's text, the old folder's name, the placements, the path rewrites, the re-export rewrites,
 whether the bare name is rewritten, and whether the file is a page that names every target folder

 @returns the text with every path rewritten

 @example
 ```ts
 const next = rewriteText({ text, folder: 'lock', placements, paths, bareFolder: true });
 ```
 */
export function rewriteText({ text, folder, sourceFolder = folder, placements, paths, reexports = [], superRewrites = [], pathAttributes = [], includes = new Map(), bracedUses = [], declaredPairs = [], bareFolder, theFolderGoes = true, namesEveryTargetFolder = false, }: {
  readonly text: string;
  readonly folder: string;
  readonly sourceFolder?: string | undefined;
  readonly placements: readonly FilePlacement[];
  readonly paths: readonly PathRewrite[];
  readonly reexports?: readonly PathRewrite[] | undefined;
  readonly superRewrites?: readonly PathRewrite[] | undefined;
  readonly pathAttributes?: readonly PathRewrite[] | undefined;
  readonly includes?: ReadonlyMap<string, string> | undefined;
  readonly bracedUses?: readonly PathRewrite[] | undefined;
  /**
   The folder-and-module pairs of the names a `#[path]` line declares, which no placement is keyed by.
   */
  readonly declaredPairs?: readonly PathRewrite[] | undefined;
  readonly bareFolder: boolean;
  readonly theFolderGoes?: boolean | undefined;
  readonly namesEveryTargetFolder?: boolean | undefined;
},): string {
  /**
   The text as each `super::` path, each `#[path]` value, each re-exported name and each source path rewrites it, longest
   old path first.
   */
  let next: string = useNamesKept({
    text,
    folder,
    placements,
  },);
  /**
   Every include rewrites its literal wherever the macro writes it, on one line or on the three lines a formatter lays a
   long call out over: the literal stands in a group of whitespace after the macro's name, and the whitespace the file
   wrote stays as it is, so a call formatted across lines stays formatted that way.
   */
  for (const [named, rewritten] of includes) {
    for (const macro of ['include_str!', 'include_bytes!', 'include!',]) {
      next = next.replaceAll(
        new RegExp(`(${macro}\\(\\s*)"${escapeForRegExp({ text: named, },)}"`, 'gu',),
        `$1"${rewritten}"`,
      );
    }
  }
  /**
   One path as the file writes it, replaced only where it stands whole, and a folder's list of every target folder written
   only in a page that names every one of them: a folder named as the beginning of a longer path is a different folder, and
   a quoted filesystem path a folder's name stands in is left as it is.
   */
  function onePath({ text, path }: {
    readonly text: string;
    readonly path: PathRewrite;
  },): string {
    if (path.aListOfEveryTargetFolder === true && !namesEveryTargetFolder) return text;
    if (path.aWholePath !== true) return replaceWholePath({ text, from: path.from, to: path.to, },);
    return text.replace(
      new RegExp(
        `(?<![A-Za-z0-9_-])${escapeForRegExp({ text: path.from, },)}(?![A-Za-z0-9_*-])`,
        'gu',
      ),
      function standsFor(): string {
        return path.to;
      },
    );
  }
  for (const path of [...pathAttributes, ...superRewrites, ...paths,]) next = onePath({ text: next, path, },);
  /**
   The folder-and-module pairs a path writes, which a move of some files rewrites before the paths that introduce new
   `crate::` paths: a `super::` rewrite writes a sibling's own crate path, and a pair read again would rewrite the segment
   it just wrote into the doubled path `crate::<shelf>::<shelf>::<folder>::<module>`.
   */
  function pairsOf(text: string,): string {
    let pairs = text;
    /**
     A move of some files rewrites the pairs of the files it carries: a file that stays stands where its own crate path
     already names it, and rewriting that path against itself writes the shelf's segment twice.
     */
    for (const placement of theFolderGoes ? placements : placements.filter(function leaves(one): boolean {
      return one.source !== one.target;
    },)) {
      /**
       The folders between the moved folder and the file, which a file of a nested folder carries in its crate path: a
       module of `health/doctor_zfs_route` is named `health::doctor_zfs_route::<module>`, not `health::<module>`.
       */
      const nested: string = relative(
        sourceFolder,
        dirname(placement.source,),
      );
      const named: string = [
        ...nested === '' ? [] : nested.split('/',),
        placement.module,
      ].join('::',);
      pairs = pairs.replaceAll(
        new RegExp(
          `(?<![A-Za-z0-9_])${escapeForRegExp({ text: `${folder}::${named}`, },)}(?![A-Za-z0-9_])`,
          'gu',
        ),
        modulePathOf({ placement, },),
      );
    }
    /**
     The names a `#[path]` line declares, which no placement is keyed by: a file whose own name is the stem of the file the
     line names is declared under the name the line gives, and a path that names the declared name reaches the file's own
     target folder.
     */
    for (const declared of declaredPairs) {
      pairs = replaceWholePath({
        text: pairs,
        from: declared.from,
        to: declared.to,
      },);
    }
    return pairs;
  }
  /**
   Each carried line's own paths are replaced only where they stand whole, and a quoted filesystem path a folder's name
   stands in is left as it is: `replaceWholePath` holds both rules for every rewrite here.

   A page that names every target folder takes the rewrite of a folder whose files land in several of them, and a file
   that names one folder leaves that list as it stands.
   */
  for (const path of [...bracedUses, ...pathAttributes, ...superRewrites, ...paths,]) next = onePath({ text: next, path, },);
  /**
   The re-exported names and the moved indexes' own paths are rewritten after the module paths above: a folder's own path
   stands at the beginning of every `folder::module` pair, and a rewrite of it that ran first would leave the module's name
   where the pair's module was meant, so the module rewrite would meet no pair at all.
   */
  /**
   The folder-and-module pairs come before the re-exported names: a folder's own path stands at the beginning of every
   `folder::module` pair, so a rewrite of it that ran first would leave the module's name where the pair's module was
   meant, and the pair rewrite would meet no pair at all.
   */
  next = pairsOf(next,);
  for (const path of reexports) {
    next = replaceWholePath({
      text: next,
      from: path.from,
      to: path.to,
    },);
  }
  const first: FilePlacement | undefined = placements[0];
  if (theFolderGoes && first !== undefined && placements.every(function oneFolder(placement): boolean {
    return placement.targetFolder === first.targetFolder && placement.shelf === first.shelf;
  },)) {
    /**
     The segments the folder is named by after the move.
     */
    const targetPath: string = folderPathOfPlacement({ placement: first, },);
    /**
     The folder itself, named as a path: `use crate::<folder>::{ A, B };` puts the path on one line and its items on the
     lines below, and `use crate::<folder>::<item>;` names an item the folder re-exports, so neither is a
     `folder::module` pair this move's other rewrite reaches. A path left as it was names a folder the crate no longer
     holds.

     The segments this target folder is named by are written in front of the folder once: the module rewrites above may
     already have put them there, and a folder named under its own new segments takes no second one.
     */
    next = next.replaceAll(`crate::${folder}::`, `crate::${targetPath}::`,);
    next = next.replaceAll(
      new RegExp(
        `(?<![A-Za-z0-9_:])${escapeForRegExp({ text: folder, },)}::`,
        'gu',
      ),
      `${targetPath}::`,
    );
    if (bareFolder) next = next.replaceAll(
      `\`${folder}\``,
      `\`${first.targetFolder}\``,
    );
  }
  return next;
}

/**
 Every Rust source of one crate, keyed by its path under the crate's root, read once for a run.

 A dry run answers every folder's widenings and a real run answers one folder's, and both need every source file's text
 because a user of an item can stand in any folder. The reading is kept per crate's root, so a sweep of every folder reads
 the tree once.

 @param options - the crate's root

 @returns each source file's text, keyed by its path under the crate's root

 @example
 ```ts
 const sources = await sourceTextsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
const SOURCE_TEXTS: Map<string, ReadonlyMap<string, string>> = new Map();
async function sourceTextsOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   The tree already read for this crate's root, which a sweep of every folder reads once.
   */
  const held: ReadonlyMap<string, string> | undefined = SOURCE_TEXTS.get(crateRoot,);
  if (held !== undefined) return held;
  /**
   Every source file's text, keyed by its path under the crate's root.
   */
  const texts: Map<string, string> = new Map();
  for (const path of await sourceTreeFiles({ root: join(
    crateRoot,
    'src',
  ), },)) {
    if (!path.endsWith('.rs',)) continue;
    texts.set(
      `src/${relative(
        join(
          crateRoot,
          'src',
        ),
        path,
      )}`,
      await readFile(
        path,
        'utf8',
      ),
    );
  }
  SOURCE_TEXTS.set(
    crateRoot,
    texts,
  );
  return texts;
}

/**
 Every item one move widens, read from the tree without writing anything.

 @param options - the crate's root, the files the move places and the source root's path under `src/`

 @returns every item the move widens, each with the proof that a user reaches it from another target folder

 @example
 ```ts
 const widened = await wideningsOf({ crateRoot, placements, sourceRoot: 'native' });
 ```
 */
export async function wideningsOf({ crateRoot, placements, movedSources, }: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly movedSources?: ReadonlySet<string> | undefined;
}): Promise<{ readonly widened: readonly Widened[]; readonly fields: readonly WidenedField[]; }> {
  /**
   Every Rust source of the crate, which a user of an item can stand in.
   */
  const sources: ReadonlyMap<string, string> = await sourceTextsOf({ crateRoot, },);
  /**
   The target folder of each placed file, keyed by its path under the crate's root.
   */
  const folderOf: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [string, string] {
    return [`src/${placement.source}`, placement.targetFolder,];
  },),);
  const widened: Widened[] = [];
  const fields: WidenedField[] = [];
  for (const placement of placements) {
    if (!placement.source.endsWith('.rs',)) continue;
    /**
     The file's own text, and nothing when the reading holds none.
     */
    const text: string | undefined = sources.get(`src/${placement.source}`,);
    if (text === undefined) continue;
    const one = widenedTextOf({
      text,
      source: `src/${placement.source}`,
      placement,
      folderOf,
      oldSourceText: sources,
      ...(movedSources === undefined ? {} : { movedSources, }),
    },);
    widened.push(...one.widened,);
    fields.push(...one.fields,);
  }
  return {
    widened,
    fields,
  };
}

/**
 One item a file declares `pub(super)` or `pub(in <path>)`, with the line it stands on.

 Only an item whose name a path can reach is read: a function, a constant, a static, a type, a struct, an enum, a trait, a
 union, a module or a `macro_rules!` body. A `use` item declares no item of its own and is left out.

 @param options - the file's text, as the tree holds it before the move

 @returns each narrow item, in the order the text declares them

 @example
 ```ts
 narrowItemsOf({ text: 'pub(super) fn read_text() {}' }); // [{ line: 1, item: 'read_text' }]
 ```
 */
function narrowItemsOf({ text, }: {
  readonly text: string;
},): readonly { readonly line: number; readonly item: string; }[] {
  /**
   The words a declaration writes between its visibility and the name it declares.
   */
  const between: RegExp = /^(?:(?:async|unsafe|const|extern(?:\s+"[^"]*")?)\s+)*(?:fn|const|static|type|struct|enum|trait|union|mod)\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The shape a `macro_rules!` body declares its name with.
   */
  const macro: RegExp = /^macro_rules!\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   The visibility a widened item must not carry any more.
   */
  const narrow: RegExp = /^pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+/u;
  /**
   Each narrow item, in the text's line order.
   */
  const items: { readonly line: number; readonly item: string; }[] = [];
  for (const [at, line,] of text.split('\n',).entries()) {
    /**
     The line's own text, which an indented declaration writes with spaces in front of it.
     */
    const trimmed: string = line.trimStart();
    if (!trimmed.startsWith('pub(',)) continue;
    /**
     The declaration without its visibility, and nothing when the line carries no narrow visibility.
     */
    const rest: string = trimmed.replace(narrow, '',);
    if (rest === trimmed) continue;
    /**
     The name the declaration writes, and nothing when the line declares no named item.
     */
    const name: string | undefined = between.exec(rest,)?.groups?.['name'] ?? macro.exec(rest,)?.groups?.['name'];
    if (name === undefined) continue;
    items.push({
      line: at + 1,
      item: name,
    },);
  }
  return items;
}

/**
 The module path a file's own name gives it under the source root, as a `crate::` path writes it.

 @param options - the file's path under `src/`

 @returns the segments, with `mod` dropped from a folder's index and the `.rs` extension taken off a file's own name

 @example
 ```ts
 modulePathOfFile({ path: 'lock/mod.rs' }); // ['lock']
 ```
 */
function modulePathOfFile({ path, }: {
  readonly path: string;
},): readonly string[] {
  /**
   The path's segments, the first of which is the source root's own name.
   */
  const segments: string[] = path.split('/',);
  /**
   The file's own name, which the last segment carries.
   */
  const last: string = segments.at(-1,) ?? '';
  if (last === 'mod.rs') segments.pop();
  else segments[segments.length - 1] = last.replace(/\.rs$/u, '',);
  return segments;
}

/**
 The first file of another target folder that names one item, with the folder it stands in.

 The reading is the move's own proof, and it is a word match: a file names an item when its text holds the item's name as a
 whole word, with no letter, digit or underscore touching it. That reading is an upper bound a compiler would narrow: it
 counts a file that names another module's item of the same name. The move prints the user it took, so a reader checks the
 one line, and an item widened where no user needed it is one a later round narrows again.

 @param options - the item's name, the path of the file that declares it, the target folder each placed file goes to, the
 declaring file's own target folder, and every source file's text

 @returns the user's path under the crate's root and its folder after the move, and nothing when no file of another folder
 names the item

 @example
 ```ts
 const user = userInAnotherFolderOf({ item: 'read_text', declaring: 'src/a/b.rs', folderOf: new Map(), here: 'the_lock', oldSourceText: new Map() });
 ```
 */
function userInAnotherFolderOf({ item, declaring, folderOf, here, oldSourceText, movedSources, }: {
  readonly item: string;
  readonly declaring: string;
  readonly folderOf: ReadonlyMap<string, string>;
  readonly here: string;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedSources?: ReadonlySet<string> | undefined;
}): { readonly usedBy: string; readonly folder: string; } | undefined {
  /**
   The item's own name as a whole word, with no letter, digit or underscore touching it.
   */
  const word: RegExp = new RegExp(`(?<![A-Za-z0-9_])${item}(?![A-Za-z0-9_])`, 'u',);
  /**
   Every source file, in path order, so two runs name one user.
   */
  const paths: readonly string[] = [...oldSourceText.keys(),].toSorted();
  for (const path of paths) {
    if (!path.endsWith('.rs',) || path === declaring) continue;
    /**
     The file's own text, which the item's name is read from.
     */
    const text: string | undefined = oldSourceText.get(path,);
    if (text === undefined || !word.test(text,)) continue;
    /**
     The file's path under `src/`.
     */
    const underSource: string = path.replace(/^src\//u, '',);
    /**
     The folder the user stands in after the move: the target folder this move gives it, and otherwise the folder it
     stands in now.
     */
    const folder: string = folderOf.get(path,) ?? (dirname(underSource,) === '.' ? '' : dirname(underSource,));
    if (folder === here) continue;
    /**
     A move of some files widens only a relation it changes: a file and its user that already stood in two folders are no
     subject of this move, and a folder's move reads every relation anew because the folder itself leaves.
     */
    if (movedSources !== undefined) {
      const hereBefore: string = dirname(declaring.replace(/^src\//u, '',),);
      const userBefore: string = dirname(underSource,);
      if (userBefore !== hereBefore) continue;
    }
    return { usedBy: path, folder, };
  }
  return undefined;
}

/**
 A moved file's text with every item a user reaches from another target folder widened to `pub(crate)`.

 An item declared `pub(super)` or `pub(in <path>)` reaches only the subtree of the module that holds it, and a move that
 lands a user of it in another target folder puts that user outside the subtree: the compiler then refuses the item as
 private (thirteen `E0624` errors when the folder `index` was really moved). The move widens such an item and prints the
 proof, and a later round narrows it again.

 @param options - the file's text after its paths were rewritten, the file's path under the crate's root before the move,
 the placement of the file, the folder each placed file goes to, and the old text of every source file

 @returns the text with each proved item widened, and every item widened with its proof

 @example
 ```ts
 const { text, widened } = widenedTextOf({ text, source: 'src/lock/index_lock.rs', placement, folderOf, oldSourceText });
 ```
 */
export function widenedTextOf({ text, source, placement, folderOf, oldSourceText, movedSources, }: {
  readonly text: string;
  readonly source: string;
  readonly placement: FilePlacement;
  readonly folderOf: ReadonlyMap<string, string>;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedSources?: ReadonlySet<string> | undefined;
}): { readonly text: string; readonly widened: readonly Widened[]; readonly fields: readonly WidenedField[]; } {
  /**
   The file's own text before the rewrite, which the declarations and their users are read from.
   */
  const before: string = oldSourceText.get(source,) ?? text;
  /**
   The items this file declares narrowly.
   */
  const narrow: readonly { readonly line: number; readonly item: string; }[] = narrowItemsOf({ text: before, },);
  if (narrow.length === 0) return { text, widened: [], fields: [], };
  /**
   The text's own lines, which a widened declaration is written on the line it stood on.
   */
  const lines: string[] = text.split('\n',);
  const widened: Widened[] = [];
  for (const item of narrow) {
    /**
     The user that reaches the item from another target folder after the move, and nothing when every user lands beside
     it.
     */
    const user = userInAnotherFolderOf({
      item: item.item,
      declaring: source,
      folderOf,
      here: placement.targetFolder,
      oldSourceText,
      ...(movedSources === undefined ? {} : { movedSources, }),
    },);
    if (user === undefined) continue;
    /**
     The line the declaration stands on, which the rewrite leaves at the same number.
     */
    const at: number = item.line - 1;
    /**
     The rewritten line, with the narrow visibility widened and the item's own name left as it stands.
     */
    const line: string | undefined = lines[at];
    if (line === undefined) continue;
    lines[at] = line.replace(/pub\(\s*(?:super|crate|in\s+[^)]*)\)/u, 'pub(crate)',);
    if (lines[at] === line) continue;
    widened.push({
      file: source,
      line: item.line,
      item: item.item,
      usedBy: user.usedBy,
      folder: user.folder,
    },);
  }
  /**
   Every restricted field of a type this file writes `pub(crate)`, which takes that visibility too: a field is reached
   through the value of its type and no path names it, and after a move `super` is another module, so a user landing in
   another target folder would lose the field. A type that keeps a narrower visibility keeps its fields.
   */
  const fields: WidenedField[] = [];
  const widenedNames: ReadonlySet<string> = new Set(widened.map(function nameOf(one): string {
    return one.item;
  },),);
  for (const field of restrictedFieldsOf({ text: before, },)) {
    /**
     Whether the type the field belongs to is `pub(crate)` or wider: the one this rule widened, and the one the file
     already writes so. A type that keeps a narrower visibility keeps its fields.
     */
    const typeIsWide: boolean = widenedNames.has(field.type,)
      || field.typeVisibility === 'pub(crate)'
      || field.typeVisibility === 'pub';
    if (!typeIsWide) continue;
    const at: number = field.line - 1;
    const line: string | undefined = lines[at];
    if (line === undefined) continue;
    lines[at] = line.replace(/pub\(\s*(?:super|crate|in\s+[^)]*)\)/u, 'pub(crate)',);
    if (lines[at] === line) continue;
    fields.push({
      file: source,
      line: field.line,
      type: field.type,
    },);
  }
  if (widened.length === 0 && fields.length === 0) return { text, widened: [], fields: [], };
  return {
    text: lines.join('\n',),
    widened,
    fields,
  };
}

/**
 Every restricted field of one text, with the type it belongs to.

 @param options - the file's text

 @returns each field a `pub(super)`, `pub(crate)` or `pub(in ...)` restricts, with its type

 @example
 ```ts
 restrictedFieldsOf({ text: 'pub(crate) struct Kept {\n    pub(super) field: u8,\n}' });
 ```
 */
function restrictedFieldsOf({ text, }: {
  readonly text: string;
},): readonly { readonly line: number; readonly field: string; readonly type: string; readonly typeVisibility: string; }[] {
  /**
   A type a field can belong to, with the visibility the line gives it.
   */
  const aType: RegExp = /^(?<visibility>pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s+(?<type>[A-Za-z_][A-Za-z0-9_]*)/u;
  /**
   A field, with the visibility that restricts it.
   */
  const aField: RegExp = /^\s+pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+(?<field>[A-Za-z_][A-Za-z0-9_]*)\s*:/u;
  const fields: { readonly line: number; readonly field: string; readonly type: string; readonly typeVisibility: string; }[] = [];
  /**
   The type the walk stands in, and the visibility that type is written with.
   */
  let type = '';
  let typeVisibility = '';
  for (const [at, line,] of text.split('\n',).entries()) {
    const typeHere = aType.exec(line,);
    if (typeHere !== null) {
      type = typeHere.groups?.['type'] ?? '';
      typeVisibility = (typeHere.groups?.['visibility'] ?? '').trim();
    }
    const fieldHere = aField.exec(line,);
    if (fieldHere === null || type === '') continue;
    fields.push({
      line: at + 1,
      field: fieldHere.groups?.['field'] ?? '',
      type,
      typeVisibility,
    },);
  }
  return fields;
}

/**
 The module path one placed file is named by after the move.

 A file of a group's folder takes the shelf's segment, and a file of an entry or of the crate's root takes none.

 @param options - the file's placement

 @returns the segments that name it after the move, joined by `::`

 @example
 ```ts
 modulePathOf({ placement }); // 'a_group::the_lock::index_lock'
 ```
 */
function modulePathOf({ placement, }: {
  readonly placement: FilePlacement;
},): string {
  return `${placement.modulePath}::${placement.targetModule}`;
}

/**
 The segments that name the folder one placed file stands in after the move.

 @param options - the file's placement

 @returns the folder's segments, joined by `::`

 @example
 ```ts
 folderPathOfPlacement({ placement }); // 'a_group::the_lock'
 ```
 */
function folderPathOfPlacement({ placement, }: {
  readonly placement: FilePlacement;
},): string {
  return placement.modulePath;
}

/**
 A text with every character a regular expression reads as syntax escaped.

 @param text - the text to escape

 @returns the text with `\`, `.`, `*`, `+`, `?`, `(`, `)`, `[`, `]`, `{`, `}`, `|`, `^` and `$` escaped

 @example
 ```ts
 escapeForRegExp({ text: 'a.b' }); // 'a\\.b'
 ```
 */
function escapeForRegExp({ text, }: {
  readonly text: string;
},): string {
  return text.replaceAll(/[$()*+.?[\\\]^{|}]/gu, '\\$&',);
}

/**
 The source paths a moved file's old path stands under, longest old path first.

 A line may name a file with the package's `src/` in front of it, with the source root's `native/` in front of it, or
 with neither, as a ledger under `source_guard/` writes it, so each placement's old path is written with both prefixes.
 Each source folder's own path is rewritten to the target folders its files land in, one path when they share one and one
 path each when they do not, and only where the path ends, so no longer path beneath a folder the move does not carry is
 rewritten. The source root's own level is rewritten whole when this move takes it.

 @param options - the placements, the old folder's name, the folder's path under `src/`, the source root and whether
 this move takes the level

 @returns each old path with the new one, longest path first

 @example
 ```ts
 const paths = rewritePaths({ placements, oldFolder: 'lock', sourceFolder: 'lock', sourceRoot: 'native', levelTake: false });
 ```
 */
function rewritePaths({ placements, oldFolder, sourceFolder, sourceRoot, levelTake, theFolderGoes, }: {
  readonly placements: readonly FilePlacement[];
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly theFolderGoes: boolean;
},): readonly PathRewrite[] {
  /**
   Each moved file's old path as a line writes it, with the two prefixes the crate and its ledgers use.
   */
  const paths: PathRewrite[] = [];
  for (const placement of placements) {
    const oldFile: string = lastSegment({ path: placement.source, },);
    const newFile: string = lastSegment({ path: placement.target, },);
    const oldDirectory: string = dirname(placement.source,);
    const newDirectory: string = dirname(placement.target,);
    for (const prefix of ['src/', '',]) {
      paths.push({
        from: `${prefix}${oldDirectory}/${oldFile}`,
        to: `${prefix}${newDirectory}/${newFile}`,
      },);
    }
    if (oldFile !== newFile) {
      paths.push({
        from: `#[path = "${oldFile}"]`,
        to: `#[path = "${newFile}"]`,
      },);
    }
  }
  /**
   The target folders each source folder's own files land in, keyed by the folder's path under `src/`.

   A folder is where its files stand, so a line that names the folder names the folders its files stand in: one path when
   they share one target folder, and one path for each of them when they do not, because no single path then says where
   every file of it went. A group folder's move carries every file under it, so each folder beneath it is read here too.
   */
  const homes: Map<string, string[]> = new Map();
  for (const placement of placements) {
    /**
     The folder the file stands in before the move and the one it lands in.
     */
    const from: string = dirname(placement.source,);
    const to: string = dirname(placement.target,);
    /**
     The target folders this folder's files land in, which a second file of the folder adds nothing to.
     */
    const targets: string[] | undefined = homes.get(from,);
    if (targets === undefined) homes.set(from, [to,],);
    else if (!targets.includes(to,)) targets.push(to,);
  }
  if (theFolderGoes) {
    for (const [folder, targets,] of homes) {
      if (targets.includes('.',)) continue;
      /**
       The folders this folder's files stand in, each as a line writes it.
       */
      const written: readonly string[] = targets.toSorted().map(function underSource(target): string {
        return `src/${target}/`;
      },);
      paths.push({
        from: `src/${folder}/`,
        to: written.join(', ',),
        aWholePath: true,
        aListOfEveryTargetFolder: true,
      },);
    }
    /**
     The moved folder's own files' one target folder, which a note that names the folder rather than the path a file of
     it stands at is rewritten to.
     */
    const own: readonly string[] | undefined = homes.get(sourceFolder,);
    const only: string | undefined = own?.length === 1 && !own.includes('.',) ? own[0] : undefined;
    if (only !== undefined) {
      /**
       The folder as a note names it without the crate's `src/` and without the source root's own level.
       */
      const bare: string = sourceRoot !== '' && only.startsWith(`${sourceRoot}/`,)
        ? only.slice(sourceRoot.length + 1,)
        : only;
      paths.push({
        from: `${oldFolder}/`,
        to: `${bare}/`,
        aWholePath: true,
      },);
    }
  }
  if (levelTake) {
    /**
     The source root's path as a line writes it, with the crate's `src/` in front and without it.
     */
    paths.push({
      from: `src/${sourceRoot}`,
      to: 'src',
    },);
  }
  return paths.toSorted(function longestFirst(left, right): number {
    return right.from.length - left.from.length;
  },);
}

/**
 Every folder one move carries away, read from the whole-path rewrites it makes.

 A folder's own path stands in the rewrite list twice, once from the crate's root and once as a note names it, and a folder
 whose files land in several target folders is written as a list of them: both are folded into the one folder here. The
 old paths that stand under the folder are kept beside it, because a file that writes one of them names the folder. Its
 path under `src/` is the rewrite from the crate's root that names it, which is the whole path a note's rewrite writes
 only as the folder's own name.

 @param options - the path rewrites the move makes, longest old path first

 @returns each carried folder once, in the order the rewrites name them

 @example
 ```ts
 const carried = carriedFoldersOf({ paths });
 ```
 */
function carriedFoldersOf({ paths, }: {
  readonly paths: readonly PathRewrite[];
},): readonly CarriedFolder[] {
  /**
   Each carried folder's own name, in the order the rewrites name it.
   */
  const names: string[] = [];
  /**
   Each folder's own path under the crate's `src/`, keyed by the folder's own name: only the rewrite from the crate's root
   spells it, and the rewrite a note's sentence needs writes the folder's own name alone. The name answers the one folder a
   bare rewrite could name alone, which stands at the top of `src/` and is spelled by the name it has.
   */
  const underSrc: Map<string, string> = new Map();
  /**
   The paths each folder's files stand under after the move, keyed by the folder's own name.
   */
  const after: Map<string, Set<string>> = new Map();
  for (const path of paths) {
    if (path.aWholePath !== true) continue;
    /**
     The folder path without the slash a whole path ends in, whose last segment is the folder's own name.
     */
    const folder: string = path.from.endsWith('/',) ? path.from.slice(0, -1,) : path.from;
    const name: string = lastSegment({ path: folder, },);
    if (name === '') continue;
    if (!names.includes(name,)) names.push(name,);
    if (path.from.startsWith('src/',)) underSrc.set(name, folder.slice('src/'.length,),);
    const targets: Set<string> = after.get(name,) ?? new Set();
    for (const target of path.to.split(', ',)) {
      const under: string = target.endsWith('/',) ? target.slice(0, -1,) : target;
      targets.add(under.startsWith('src/',) ? `${under}/` : `src/${under}/`,);
    }
    after.set(name, targets,);
  }
  /**
   Every old path the move rewrites, without the slash a folder's own path ends in.
   */
  const oldPaths: readonly string[] = paths.map(function oldPath(path): string {
    return path.from.endsWith('/',) ? path.from.slice(0, -1,) : path.from;
  },);
  return names.map(function carriedFolder(name): CarriedFolder {
    return {
      from: name,
      pathUnderSrc: underSrc.get(name,) ?? name,
      to: [...after.get(name,) ?? [],],
      under: oldPaths.filter(function underTheFolder(path): boolean {
        return path === name || path.startsWith(`${name}/`,) || path.includes(`/${name}/`,);
      },),
    };
  },);
}

/**
 The shapes a text writes one folder's own name in, besides the paths a move rewrites: a path segment, a module segment
 and an element of a run of quoted path segments.

 A path segment is read with the boundaries the move's own whole-path rewrite uses, and any character of a longer segment
 before it is no separator: a folder's files that land under a shelf keep the folder's own name as a segment there
 (`src/the_parts_of_a_root_scan/the_zfs_kernel_gate/gate_paths.rs`), `merge/word_merge_corpus/` stays when `merge/`'s files
 leave, `src/lock/index_lock.rs` is the path the rewrites list carries, and a name a longer segment carries (`config` in
 `~/.config/`) names no folder of this crate. A module segment is counted only under the
 crate's own name and at the folder's own module chain, so `std::process::Command` names another crate's module, a segment
 that names a folder standing inside this one names that folder rather than this one, so
 `crate::invocation::typed_network_command_relay::Relay` is no spelling of `invocation` while this move carries no part of
 the child, and a folder of the same name standing under another shelf is another folder, so
 `crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::x` is no spelling of
 `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`. A word is counted only where it stands as one
 element of a run of two or more quoted path segments that is a path's: a run whose segments name no part of a path is a
 command's argument array (`&["push", "--quiet", "origin", "main"]`), and a lone quoted word names no path at all.

 @param text - the file's own text
 @param name - the folder's own name
 @param crateChains - the module chains a `crate::` path spells the folder by, each as a `crate::` path joins it
 @param sourceRoot - the crate's source root, which a path of the crate begins at
 @param childFolders - the names of the folders standing directly inside the carried one

 @returns how many times the text writes each spelling, keyed by the spelling

 @example
 ```ts
 spellingsOfAFolderIn({ text: "join(root, 'src', 'native', 'lock')", name: 'lock', crateChains: ['lock'], sourceRoot: 'native', childFolders: new Set() }); // new Map([["a run's 'lock'", 1]])
 ```
 */
function spellingsOfAFolderIn({ text, name, crateChains, sourceRoot, childFolders, }: {
  readonly text: string;
  readonly name: string;
  readonly crateChains: readonly string[];
  readonly sourceRoot: string;
  readonly childFolders: ReadonlySet<string>;
},): ReadonlyMap<string, number> {
  /**
   How many times the text writes each spelling.
   */
  const found: Map<string, number> = new Map();
  /**
   The folder's own name as a pattern reads it.
   */
  const spelled: string = escapeForRegExp({ text: name, },);
  /**
   The folders standing inside this one, which a path names after it and which this move carries no part of.
   */
  const notAFolderInside: string = childFolders.size === 0
    ? ''
    : `(?!${[...childFolders,].map(function escaped(child): string {
      return escapeForRegExp({ text: child, },);
    },).join('|',)}::)`;
  /**
   Each spelling with the pattern that finds it, read with its own boundaries.
   */
  const patterns: readonly { readonly spelling: string; readonly pattern: RegExp; }[] = [
    {
      spelling: `${name}/`,
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own name is read from the move, so the pattern is built at run time and only a lookbehind spells the boundary; input: one text of one file a move reads; backtracking: one literal, one character class and two fixed-width lookarounds, so no repetition can nest
      pattern: new RegExp(`(?<![A-Za-z0-9_/.-])${spelled}/(?![A-Za-z0-9_*-])`, 'gu',),
    },
    ...crateChains.map(function cratePath(chain): { readonly spelling: string; readonly pattern: RegExp; } {
      return {
        spelling: `crate::${chain}::`,
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own module chain is read from the move, so the pattern is built at run time; input: one text of one file a move reads; backtracking: the chain and the names of the folders inside it are escaped literals, so nothing repeats and no character can be matched by two steps
        pattern: new RegExp(`crate::${escapeForRegExp({ text: chain, },)}::${notAFolderInside}`, 'gu',),
      };
    },),
  ];
  for (const { spelling, pattern, } of patterns) {
    const count: number = text.match(pattern,)?.length ?? 0;
    if (count > 0) found.set(spelling, (found.get(spelling,) ?? 0) + count,);
  }
  /**
   How many runs of quoted path segments write the folder's own name.
   */
  const runs: number = quotedPathRunsIn({ text, name, sourceRoot, },);
  if (runs > 0) found.set(`a run's '${name}'`, (found.get(`a run's '${name}'`,) ?? 0) + runs,);
  return found;
}

/**
 How many runs of quoted path segments write one folder's own name.

 A run is the quoted strings a line writes beside each other with commas between them, which is how a path is written as
 the segments it joins. A command's argument array is written the same way, so the folder's own name in a run is a
 spelling of a path in exactly two shapes: it stands after a segment the crate's paths begin at (`src`, the source root's
 own name, `.` or `..`), or the segments after it are the plain names of one path and the last of them is a file
 (`'source_folder', 'nested', 'first_module.rs'`). A word that names an absolute path elsewhere in the run is no part of
 the folder's path: `&["-C", "/nonexistent/repository", "push", "origin", "main"]` names a folder in no path, and neither
 does `&["push", "origin", "main"]`.

 @param text - the file's own text
 @param name - the folder's own name
 @param sourceRoot - the crate's source root, which a path of the crate begins at

 @returns how many runs of path segments write the folder's own name

 @example
 ```ts
 quotedPathRunsIn({ text: "&[\"push\", \"origin\", \"main\"]", name: 'push', sourceRoot: '' }); // 0
 ```
 */
function quotedPathRunsIn({ text, name, sourceRoot, }: {
  readonly text: string;
  readonly name: string;
  readonly sourceRoot: string;
},): number {
  /**
   How many runs of path segments write the folder's own name.
   */
  let runs: number = 0;
  /**
   Each run of two or more quoted strings standing beside each other, with the quote marks around each of them.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a run is a quoted string, a comma and another quoted string, which no index scan reads without writing the same matcher by hand; input: one text of one file a move reads; backtracking: each step consumes a quote, a run of non-quotes and a comma, so a step matches no character another step can
  const quotedRuns: IterableIterator<RegExpMatchArray> = text.matchAll(
    new RegExp(`(['"])[^'"]*\\1(?:\\s*,\\s*(['"])[^'"]*\\2)*`, 'gu',),
  );
  for (const run of quotedRuns) {
    /**
     The segments the run writes, without their quote marks.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the segments of the run are the quoted strings it holds, which this reads with the one matcher the run itself was found by; input: one run of one file's text; backtracking: a quote, non-quotes and the same quote, so every attempt stops at the first quote of the other kind
    const segments: readonly string[] = [...run[0].matchAll(new RegExp(`(['"])[^'"]*\\1`, 'gu',))]
      .map(function withoutItsQuotes(segment): string {
        return segment[0].slice(1, -1,);
      },);
    if (segments.length < 2) continue;
    /**
     Whether one of the folder's own names in this run is a spelling of a path, in one of the two shapes a path's folders
     are written in.
     */
    const spellsAPath: boolean = segments.some(function isTheFolderInAPath(segment, position): boolean {
      if (segment !== name) return false;
      /**
       The segment the run climbs into the folder from, when it writes one.
       */
      const root: string | undefined = segments[position - 1];
      if (root !== undefined && isARootOfAPath({ segment: root, sourceRoot, },)) return true;
      /**
       The segments the run writes after the folder, which are one path's plain names when it writes a deeper path.
       */
      const after: readonly string[] = segments.slice(position + 1,);
      if (after.length === 0 || !after.every(isAPlainPathName,)) return false;
      /**
       The last name of the path the run writes, which is the file when the run writes one.
       */
      const last: string | undefined = after.at(-1,);
      return last !== undefined && isAFileName({ segment: last, },);
    },);
    if (!spellsAPath) continue;
    runs++;
  }
  return runs;
}

/**
 The suffixes of the files a move reads, which end the path a run of quoted segments writes.

 `filesToRewrite` reads the crate's `.rs` and `.txt` sources, its `.json` data, and the `.toml` and `.md` files beside
 them; a run whose last segment ends at one of these writes a file.
 */
const THE_FILE_SUFFIXES_A_MOVE_READS = [
  '.json',
  '.md',
  '.rs',
  '.toml',
  '.txt',
] as const;

/**
 Whether one quoted segment of a run is a segment a path of this crate climbs in from: its `src`, the source root's own
 name, or the folder above a name.

 @param segment - the segment's own text
 @param sourceRoot - the crate's source root, which a path of the crate begins at

 @returns whether a path of this crate begins at the segment

 @example
 ```ts
 isARootOfAPath({ segment: 'native', sourceRoot: 'native' }); // true
 isARootOfAPath({ segment: '/nonexistent/repository', sourceRoot: '' }); // false
 ```
 */
function isARootOfAPath({ segment, sourceRoot, }: {
  readonly segment: string;
  readonly sourceRoot: string;
},): boolean {
  if (segment === 'src') return true;
  if (sourceRoot !== '' && segment === sourceRoot) return true;
  return segment === '.' || segment === '..';
}

/**
 Whether one quoted segment of a run is a plain name of a path, which a flag or a whole path written in one segment is not.

 @param segment - the segment's own text

 @returns whether the segment is one name of a path

 @example
 ```ts
 isAPlainPathName('nested'); // true
 isAPlainPathName('--quiet'); // false
 ```
 */
function isAPlainPathName(segment: string,): boolean {
  if (segment === '.' || segment === '..') return true;
  /**
   The segment's first character, which no flag and no hidden name begins at.
   */
  const first: string | undefined = segment[0];
  if (first === undefined || first === '-' || first === '.') return false;
  for (const character of segment) {
    if (character === '-' || character === '_' || character === '.') continue;
    if (character >= '0' && character <= '9') continue;
    if (character >= 'A' && character <= 'Z') continue;
    if (character >= 'a' && character <= 'z') continue;
    return false;
  }
  return true;
}

/**
 Whether one quoted segment of a run is a file the move reads, which ends the path a run writes.

 @param segment - the segment's own text

 @returns whether the segment names a file

 @example
 ```ts
 isAFileName({ segment: 'first_module.rs' }); // true
 isAFileName({ segment: 'main' }); // false
 ```
 */
function isAFileName({ segment, }: {
  readonly segment: string;
},): boolean {
  return THE_FILE_SUFFIXES_A_MOVE_READS.some(function endsWith(suffix): boolean {
    return segment.endsWith(suffix,);
  },);
}

/**
 The module chains a `crate::` path spells one folder by: the folder's own path under the source root's level, which is
 what a move rewrites, and, while the folder stands under that level, the same path with the level in front, which the
 crate's own module tree spells after `crate::` beside the first.

 A crate path names a folder by its own chain and no other: a chain of another shelf that ends in the folder's own name
 names that shelf's folder, and a path that ends in the folder's own name after any chain at all belongs to whichever
 folder the chain above it holds.

 @param path - the folder's own path under `src/` before the move
 @param sourceRoot - the crate's source root

 @returns each chain, as a `crate::` path joins its segments, and the empty text for a folder that is the source root itself,
 whose own chain under the level is empty and whose pattern therefore matches no text

 @example
 ```ts
 crateChainsOf({ path: 'safe_file_saving/saving_files_so_a_crash_leaves_no_half_file', sourceRoot: '' }); // ['safe_file_saving::saving_files_so_a_crash_leaves_no_half_file']
 crateChainsOf({ path: 'native/lock', sourceRoot: 'native' }); // ['lock', 'native::lock']
 ```
 */
function crateChainsOf({ path, sourceRoot, }: {
  readonly path: string;
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   The folder's own chain without the source root's level, which is what a `crate::` path spells.
   */
  const underTheRoot: string = modulePathOfFolder({ path, sourceRoot, },).split('/',).join('::',);
  /**
   The same path with the level in front, which is a second chain only while the folder stands under that level.
   */
  const carryingTheRoot: string = path.split('/',).join('::',);
  return carryingTheRoot === underTheRoot ? [underTheRoot,] : [underTheRoot, carryingTheRoot,];
}

/**
 Every moved path one file writes two ways, in the words the refusal names them by.

 A move rewrites the spellings of a path it knows: the path from the crate's root, the path as the source root spells it,
 and, for one file, the folders written beside each other as quoted segments. A file that writes one of those spellings and
 another the move does not reach names two places for one path, so the move refuses the file and writes nothing.

 A folder whose target folder keeps its own name is no disagreement: the name stands after the move by design, and the file
 names one place. A folder's files that land under a shelf keep the folder's own name as a path segment there, which is no
 second spelling either: a spelling that stands under a slash is part of a longer path, and a longer path is another
 folder's or a target folder's own. A crate path counts only at the moved folder's own module chain, so the folder of the
 same name that a target folder's own name puts under another shelf is another folder.

 @param options - the file's path, its text before the rewrite and after it, the folders the move carries, the path pairs
 it rewrites, the crate's source root and the folders standing inside each folder the move carries

 @returns one sentence for each path the file writes two ways after the rewrite, naming the file and both spellings

 @example
 ```ts
 const refused = spellingsThatDisagree({ path: 'bin/x.ts', before, after, carried, rewrites: paths, sourceRoot: 'native', childFolders: new Set() });
 ```
 */
export function spellingsThatDisagree({ path, before, after, carried, rewrites, sourceRoot, childFolders, }: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
  readonly carried: readonly CarriedFolder[];
  readonly rewrites: readonly PathRewrite[];
  readonly sourceRoot: string;
  readonly childFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   One sentence per path the file writes two ways, which is what the refusal names.
   */
  const answer: string[] = [];
  for (const folder of carried) {
    /**
     Whether the folder's own name stands after the move, which a target folder that keeps the name does by design.
     */
    const keepsItsName: boolean = folder.to.some(function sameName(target): boolean {
      return lastSegment({
        path: target.endsWith('/',) ? target.slice(0, -1,) : target,
      },) === folder.from;
    },);
    if (keepsItsName) continue;
    /**
     Whether the move rewrote one of the folder's own paths in this file, which is what makes the folder this file's to
     agree about.
     */
    const rewroteOne: boolean = folder.under.some(function fewer(from): boolean {
      return before.split(from,).length > after.split(from,).length;
    },);
    if (!rewroteOne) continue;
    /**
     The chains a `crate::` path spells the folder by.
     */
    const crateChains: readonly string[] = crateChainsOf({ path: folder.pathUnderSrc, sourceRoot, },);
    /**
     How many times the file wrote each spelling before the rewrite and after it.
     */
    const was: ReadonlyMap<string, number> = spellingsOfAFolderIn({ text: before, name: folder.from, crateChains, sourceRoot, childFolders, },);
    const now: ReadonlyMap<string, number> = spellingsOfAFolderIn({ text: after, name: folder.from, crateChains, sourceRoot, childFolders, },);
    if (was.size === 0 || now.size === 0) continue;
    answer.push([
      `'${path}' writes the folder '${folder.from}' two ways: this move rewrote its path`,
      `and left ${[...now.keys(),].join(', ',)} standing, where the folder's files stand at ${folder.to.join(', ',)} after this move;`,
      'a file that names one folder as two paths is refused, so nothing of this move is written.',
    ].join(' ',),);
  }
  /**
   The source root's own level, which a path from the crate's root carries and the source root's folders do not.
   */
  const level: string = sourceRoot === '' ? '' : `${sourceRoot}/`;
  for (const rewrite of rewrites) {
    if (!rewrite.from.startsWith('src/',)) continue;
    /**
     Whether the move rewrote this path in this file, which it did where the file wrote it and the rewrite took it away.
     */
    if (before.split(rewrite.from,).length <= after.split(rewrite.from,).length) continue;
    /**
     The path's text under `src/`, and the four spellings of the same path the pair list reaches only some of: with the
     source root's level taken off, with it doubled, and each of those without the crate's `src/`.
     */
    const rest: string = rewrite.from.slice('src/'.length,);
    const withoutTheLevel: string = rest.startsWith(level,) ? rest.slice(level.length,) : rest;
    const others: readonly string[] = [...new Set([
      `src/${withoutTheLevel}`,
      withoutTheLevel,
      `src/${level}${rest}`,
      `${level}${rest}`,
    ],),].filter(function another(spelling): boolean {
      if (spelling === rewrite.from) return false;
      /**
       The spelling read with the boundaries the move's own whole-path rewrite uses: a longer path beneath it names
       another folder, and a path segment under a slash is a target folder's own name after this move, so neither is a
       spelling of this one.
       */
      return new RegExp(
        `(?<![A-Za-z0-9_/.-])${escapeForRegExp({ text: spelling, },)}(?![A-Za-z0-9_*-])`,
        'u',
      ).test(after,);
    },);
    if (others.length === 0) continue;
    answer.push([
      `'${path}' writes one moved path two ways: this move rewrote '${rewrite.from}'`,
      `and left ${others.map(function quoted(spelling): string {
        return `'${spelling}'`;
      },).join(', ',)} standing, which name the same file;`,
      'a file left naming one path two ways is refused, so nothing of this move is written.',
    ].join(' ',),);
  }
  return answer;
}

/**
 One text whose `use` items keep the name a renamed module was written under.

 A file that writes `use crate::<folder>::<module>;` and names `<module>::<item>` in its body loses the name when the move
 renames the module where it lands: the path would name the new module and the body's bare name would name nothing. The
 item is written `<path> as <module>`, so the module's own name stays the name the file wrote and no line of a body
 changes.

 @param options - the text, the folder the move carries, and the placements

 @returns the text with each `use` item of a renamed module given the name the file wrote

 @example
 ```ts
 useNamesKept({ text: 'use crate::a::b;', folder: 'a', placements }); // 'use crate::a::b as b;'
 ```
 */
function useNamesKept({ text, folder, placements }: {
  readonly text: string;
  readonly folder: string;
  readonly placements: readonly FilePlacement[];
},): string {
  /**
   The text with each renamed module's own `use` item given its name.
   */
  let next: string = text;
  for (const placement of placements) {
    if (placement.module === placement.targetModule || placement.source.endsWith('/mod.rs',)) continue;
    /**
     The two shapes a file writes the module's path in: the moved folder's own pair, and a `super::` path beside it.
     */
    for (const named of [`${folder}::${placement.module}`, `super::${placement.module}`,]) {
      next = next.replace(
        new RegExp(
          `(?<![A-Za-z0-9_])(${escapeForRegExp({ text: named, },)})(\\s*;)`,
          'gu',
        ),
        `$1 as ${placement.module}$2`,
      );
    }
  }
  return next;
}

/**
 One text with one old path replaced by the path it stands for, only where the old path stands whole.

 A path written beside another path of a longer name shares that name's beginning: `super::fs_beneath` stands inside
 `super::fs_beneath_names`, and a replacement that ignores the end of a name rewrites the longer path into a name no
 module answers. One of the two paths ends at a separator, whose next character may be any name; every other one ends at
 a name's last character, and no name character may follow it.

 @param options - the text, the old path and the path it stands for

 @returns the text with every whole occurrence of the old path replaced

 @example
 ```ts
 replaceWholePath({ text: 'super::a_names', from: 'super::a', to: 'super::b' }); // 'super::a_names'
 ```
 */
function replaceWholePath({ text, from, to }: {
  readonly text: string;
  readonly from: string;
  readonly to: string;
},): string {
  /**
   Whether the old path ends at a separator, after which any character may stand.
   */
  const endsAtASeparator: boolean = /[:/."']$/u.test(from,);
  /**
   Whether the old path is a module path that names no crate of its own, which a crate-rooted line writes in front of
   `crate::` as well as bare.
   */
  const isAModulePath: boolean = from.endsWith('::',) && !from.startsWith('crate::',);
  /**
   Whether the old path is a folder's path with its slash, which stands inside a quoted filesystem path as well as in a
   Rust path: an `include_str!` literal the move already rewrote from its own folder must keep the way it spells, and a
   rewrite of the folder inside it would name a file the tree does not hold.
   */
  const isAFolderPath: boolean = from.endsWith('/',);
  /**
   The old path, as a search that only meets it where it stands whole. No path is met where a name character stands before
   it: a folder named `markdown` stands at the end of a module named `policy_markdown`, and a rewrite of the folder that
   met it there would rename the module's own name. A module path that already carries the target's own segments stands
   under them once, and the crate root's own `crate::` in front of it is written by the rule below instead.
   */
  /**
   Whether the old path names a module beside its file, which a `super::` or `self::` path writes. Such a path stands
   nowhere a colon stands before it: the second `super::` of a `super::super::<module>` path would otherwise be read as the
   beginning of the module's own path, and the rewrite would write one `super::` in front of a `crate::` path.
   */
  const isAModuleBesideItsFile: boolean = from.startsWith('super::',) || from.startsWith('self::',);
  const guardBefore: string = isAModulePath || isAModuleBesideItsFile ? '(?<![A-Za-z0-9_:])' : '(?<![A-Za-z0-9_])';
  const pattern: RegExp = new RegExp(
    `${guardBefore}${escapeForRegExp({ text: from, },)}${endsAtASeparator ? '' : '(?![A-Za-z0-9_])'}`,
    'gu',
  );
  /**
   The text whose crate-rooted form of the old path is written first, which a bare form may not reach again.
   */
  const rooted: string = isAModulePath
    ? text.replace(
      new RegExp(`crate::${escapeForRegExp({ text: from, },)}`, 'gu',),
      `crate::${to}`,
    )
    : text;
  if (!isAFolderPath) {
    return rooted.replace(pattern, function stand(): string {
      return to;
    },);
  }
  return rooted.replace(pattern, function stand(match: string, ...rest: unknown[]): string {
    /**
     The position the match stands at.
     */
    const at = rest.at(-2,);
    if ((typeof at) === 'number' && insideAQuotedLiteral({ text: rooted, at, },)) return match;
    return to;
  },);
}

/**
 Whether one position of a text stands inside a double-quoted literal, which a folder's own path in a quoted value does.

 @param options - the text and the position

 @returns whether an odd number of quotes stand before the position

 @example
 ```ts
 insideAQuotedLiteral({ text: 'include_str!("../a/")', at: 16 }); // true
 ```
 */
function insideAQuotedLiteral({ text, at }: {
  readonly text: string;
  readonly at: number;
},): boolean {
  /**
   The quotes written before the position.
   */
  let quotes = 0;
  for (let position = 0; position < at; position += 1) if (text[position] === '"') quotes += 1;
  return quotes % 2 === 1;
}

/**
 The relative `include_str!`, `include_bytes!` and `include!` paths one file needs rewritten.

 Each of those macros reads its path from the folder the file stands in, and a move changes that folder: a file that
 includes a sibling by name, or another folder's file by a relative path, names the wrong file once either end moves. The
 path is read again from the folder the file lands in, and written relative to it.

 @param options - the file's path under the crate's root before the move, the path it is written at, its text, and the old
 path of each file this move places

 @returns each literal with the literal it becomes, keyed by the literal the file writes now

 @example
 ```ts
 const rewrites = includeRewritesOf({ source: 'src/subvolume/subvolume_sha_tests.rs', newSource: 'src/sha/subvolume_sha_tests.rs', text, movedPaths });
 ```
 */
export function includeRewritesOf({ source, newSource, text, movedPaths, }: {
  readonly source: string;
  readonly newSource: string;
  readonly text: string;
  readonly movedPaths: ReadonlyMap<string, string>;
},): ReadonlyMap<string, string> {
  /**
   Every include the file writes, and the path each names.
   */
  const rewrites: Map<string, string> = new Map();
  for (const found of text.matchAll(/(?<name>include_str!|include_bytes!|include!)\s*\(\s*"(?<path>[^"]+)"\s*\)/gu,)) {
    /**
     The literal the file writes, which a path absolute on the filesystem is no subject of a move.
     */
    const named: string = found.groups?.['path'] ?? '';
    if (named === '' || named.startsWith('/',)) continue;
    /**
     The file the literal names as the tree holds it now, which this move carries when it places that file.
     */
    const target: string = join(dirname(source,), named,);
    const after: string = movedPaths.get(target,) ?? target;
    /**
     The literal that names the same file from the folder this file lands in.
     */
    const rewritten: string = relative(dirname(newSource,), after,).replaceAll('\\', '/',);
    if (rewritten !== named) rewrites.set(named, rewritten,);
  }
  return rewrites;
}

/**
 The `#[path]` values one moved file needs rewritten, because the file each names ends in another folder after the move.

 An attribute names a sibling by its bare file name, which resolves inside the folder the attribute's file stands in. A
 move that sends the two files to different target folders leaves that name pointing at nothing, so it becomes the
 sibling's path relative to the folder the attribute's file lands in, which is the one spelling Rust resolves for an
 attribute of a file outside the module tree's own folders.

 @param options - the file's path under the crate's root before the move, and the placements

 @returns each `#[path]` value with the value it becomes, longest first

 @example
 ```ts
 const rewrites = pathAttributeRewritesOf({ source: 'src/repair/package_repair_cargo.rs', placements });
 ```
 */
export async function pathAttributeRewritesOf({ source, placements, text = '', crateRoot, sourceRoot = '' }: {
  readonly source: string;
  readonly placements: readonly FilePlacement[];
  readonly text?: string;
  readonly crateRoot?: string | undefined;
  readonly sourceRoot?: string;
},): Promise<readonly PathRewrite[]> {
  /**
   The file's own placement, which only a moved file has.
   */
  const own: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
    return `src/${placement.source}` === source || source.endsWith(`/${placement.source}`,);
  },);
  if (own === undefined || own.source.endsWith('/mod.rs',)) return [];
  /**
   The folder the attribute's file lands in.
   */
  const ownFolder: string = dirname(own.target,);
  /**
   The folder the attribute's file stands in before the move, which a value that spells a path names the sibling from.
   */
  const stoodIn: string = dirname(own.source,);
  /**
   The rewrites a sibling's bare name and its path from the old folder take, which a value the file spells as a path is
   read beside.
   */
  const rewrites: readonly PathRewrite[] = placements
    .filter(function anotherFile(sibling): boolean {
      return !sibling.source.endsWith('/mod.rs',);
    },)
    .flatMap(function rewrite(sibling): readonly PathRewrite[] {
      /**
       The value the line becomes: the sibling's path from the folder the attribute's file lands in.
       */
      const value: string = relative(ownFolder, sibling.target,);
      /**
       The sibling's bare name, which an attribute beside the sibling writes.
       */
      const bare: string = lastSegment({ path: sibling.source, },);
      /**
       The sibling's path from the folder the attribute's file stands in before the move, which an attribute that spells
       a path writes, and which the bare form already stands for when the two are one.
       */
      const spelled: string = relative(stoodIn, sibling.source,);
      return [
        {
          from: `#[path = "${bare}"]`,
          to: `#[path = "${value}"]`,
        },
        ...spelled === bare ? [] : [{
          from: `#[path = "${spelled}"]`,
          to: `#[path = "${value}"]`,
        },],
      ];
    },)
    .filter(function namesAnotherFolder(rewrite): boolean {
      return rewrite.from !== rewrite.to;
    },)
    .toSorted(function longestFirst(left, right): number {
      return right.from.length - left.from.length;
    },);
  /**
   Each value the attribute's file spells as a path, which names a file an earlier move placed: the file's own name is
   what the value ends with, and the crate holds one file of that name after the earlier moves have run, so the value
   becomes that file's path from the folder the attribute's file lands in.
   */
  const spelled: PathRewrite[] = [];
  if (crateRoot !== undefined) {
    /**
     Every file under the crate's source root, read once for the values this file spells.
     */
    const sourceFiles: readonly string[] = await sourceTreeFiles({ root: join(
      crateRoot,
      'src',
    ), },);
    for (const found of text.matchAll(/#\[path = "(?<path>[^"]*\/[^"]*)"\]/gu,)) {
      /**
       The value the line writes, which names a file by a path rather than by a name beside it.
       */
      const named: string = found.groups?.['path'] ?? '';
      if (named === '') continue;
      /**
       The file's own name, which the value ends with.
       */
      const file: string = lastSegment({ path: named, },);
      /**
       Every file of the crate's source tree that answers that name, which one file answers once the earlier moves have
       run and which two answer while a sidecar's subject still stands.
       */
      const candidates: readonly string[] = sourceFiles.filter(function namedThat(path): boolean {
        return lastSegment({ path, },) === file;
      },);
      const [only,] = candidates;
      if (candidates.length !== 1 || only === undefined) continue;
      /**
       The file's path as the placement data and every placement carry it: under the source root, which is the folder the
       paths of a move are written from.
       */
      const target: string = relative(
        join(
          crateRoot,
          'src',
          sourceRoot,
        ),
        only,
      );
      /**
       The file's path as a placement writes it: a target carries the source root's own level, and a module path does not.
       */
      const placed: string = sourceRoot === '' ? target : `${sourceRoot}/${target}`;
      spelled.push({
        from: `#[path = "${named}"]`,
        to: `#[path = "${relative(ownFolder, placed,)}"]`,
      },);
    }
  }
  return [...spelled, ...rewrites,].toSorted(function longestFirst(left, right): number {
    return right.from.length - left.from.length;
  },);
}

/**
 The rewrites one braced `use` item needs, whose leaves all name modules of the folder that leave it.

 A braced item names the folder once and its leaves below it, `use crate::<folder>::{ first::First, second::Second };`, and a path that
 reads the folder's own prefix is no `folder::module` pair the move's other rewrites reach. Every leaf of such an item
 lands in one folder in a folder's move, so the prefix follows the folder; a move of some files carries the item only when
 every leaf it names leaves for one target folder, and it refuses the item otherwise rather than write a path that names a
 folder no leaf stands in.

 @param options - the file's text, its path, the old folder's name, every file of the folder placed and whether the folder
 goes

 @returns each braced item's own prefix with the folder that now carries its leaves

 @throws SourceFolderMoveRefusal when a braced item's leaves land in more than one folder, or one leaf is no placed module

 @example
 ```ts
 bracedUseRewritesOf({ text, source: 'src/native/reader/reader.rs', oldFolder: 'lock', placements, theFolderGoes: false });
 ```
 */
function bracedUseRewritesOf({ text, source, oldFolder, placements, theFolderGoes, }: {
  readonly text: string;
  readonly source: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly theFolderGoes: boolean;
},): readonly PathRewrite[] {
  if (theFolderGoes) return [];
  /**
   Every braced item whose path spells the old folder before its brace, with the leaves it names.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- the folder's own name is read from the row, so the pattern is built at run time; it matches one line of one file, `[^}]*` cannot cross a brace and the text is bounded by the file's size
  const braced: RegExp = new RegExp( // oxlint-disable-line no-restricted-syntax/no-regex -- the disable above names this constructor, which a multi-line call puts on the next line
    `(?<prefix>crate(?:::[A-Za-z_][A-Za-z0-9_]*)*::${escapeForRegExp({ text: oldFolder, },)}::\\{)(?<leaves>[^}]*)\\}`,
    'gu',
  );
  /**
   The rewrites, each keyed by the prefix the item writes.
   */
  const rewrites: PathRewrite[] = [];
  for (const found of text.matchAll(braced,)) {
    const prefix: string = found.groups?.['prefix'] ?? '';
    const leaves: readonly string[] = (found.groups?.['leaves'] ?? '')
      .split(',',)
      .map(function trimmed(leaf): string {
        return leaf.trim();
      },)
      .filter(function named(leaf): boolean {
        return leaf !== '';
      },);
    if (prefix === '') continue;
    /**
     The folders the item's leaves land in, each once.
     */
    const targets: Set<string> = new Set();
    for (const leaf of leaves) {
      const module: string = leaf.split('::',)[0]?.trim() ?? '';
      const placement: FilePlacement | undefined = placements.find(function isThis(one): boolean {
        return one.module === module && !one.source.endsWith('/mod.rs',);
      },);
      /**
       A leaf that is no module of the folder names a name the folder's own index re-exports, which stays where it stands
       when the folder keeps standing: the item's own folder is the folder the leaf belongs to.
       */
      targets.add(placement === undefined ? oldFolder : placement.targetFolder,);
    }
    /**
     An item whose every leaf stays in the folder it already names needs no rewrite: reading a whole tree meets such items
     everywhere, and a move that carries nothing there owes them nothing.
     */
    if (targets.size === 1 && targets.has(oldFolder,)) continue;
    if (targets.size !== 1) {
      throw new SourceFolderMoveRefusal(
        `'${source}' names the braced item '${prefix}${leaves.join(', ',)}}', whose leaves land in ${String(targets.size,)} folders (${[...targets,].join(', ')}): a braced item names one folder, so it is split by hand before this move`,
      );
    }
    const only: string = [...targets,][0] ?? '';
    const placement: FilePlacement | undefined = placements.find(function landsThere(one): boolean {
      return one.targetFolder === only && !one.source.endsWith('/mod.rs',);
    },);
    if (placement === undefined) continue;
    const to: string = `crate::${folderPathOfPlacement({ placement, },)}::{`;
    if (to === prefix) continue;
    rewrites.push({
      from: prefix,
      to,
    },);
  }
  return rewrites.toSorted(function longestFirst(left, right): number {
    return right.from.length - left.from.length;
  },);
}

/**
 The `super::` paths one moved file needs rewritten, because the sibling each names ends in another target folder.

 A module of a folder names a sibling with `super::<module>`, which resolves inside the folder. A move that sends the two
 files to different target folders leaves that path naming nothing, so it becomes the sibling's own `crate::` path
 (`doc/planning/cli-git-source-layout-target-tree.md`, step 2: imports are rewritten wherever they appear).

 @param options - the file's path under the crate's root before the move, and the placement

 @returns each `super::` path with the `crate::` path it stands for, longest first

 @example
 ```ts
 const rewrites = superRewritesOf({ source: 'src/native/split_folder/alpha.rs', answer });
 ```
 */
function superRewritesOf({ source, placements, }: {
  readonly source: string;
  readonly placements: readonly FilePlacement[];
},): readonly PathRewrite[] {
  /**
   The file's own placement, which only a moved file has.
   */
  const own: FilePlacement | undefined = placements.find(function isThis(placement): boolean {
    return `src/${placement.source}` === source || source.endsWith(`/${placement.source}`,);
  },);
  if (own === undefined || own.source.endsWith('/mod.rs',)) return [];
  /**
   The siblings that land in another target folder, whose path from this file becomes the sibling's own crate path.
   */
  const elsewhere: readonly PathRewrite[] = placements
    .filter(function anotherFolder(sibling): boolean {
      return sibling.module !== own.module
        && !sibling.source.endsWith('/mod.rs',)
        && (sibling.targetFolder !== own.targetFolder || sibling.shelf !== own.shelf);
    },)
    .map(function rewrite(sibling): PathRewrite {
      return {
        from: `super::${sibling.module}`,
        to: `crate::${folderPathOfPlacement({ placement: sibling, },)}::${sibling.targetModule}`,
      };
    },);
  /**
   The siblings that land beside this file under another module name, which `super::` still reaches: the name the
   declaration takes is the name a path uses, and a path left as it was names a module the file no longer declares.
   */
  const renamedBeside: readonly PathRewrite[] = placements
    .filter(function renamedHere(sibling): boolean {
      return sibling.module !== own.module
        && sibling.module !== sibling.targetModule
        && !sibling.source.endsWith('/mod.rs',)
        && sibling.targetFolder === own.targetFolder
        && sibling.shelf === own.shelf;
    },)
    .map(function rewrite(sibling): PathRewrite {
      return {
        from: `super::${sibling.module}`,
        to: `super::${sibling.targetModule}`,
      };
    },);
  return [...elsewhere, ...renamedBeside,]
    .toSorted(function longestFirst(left, right): number {
      return right.from.length - left.from.length;
    },);
}

/**
 The lines whose text changed between two readings of one file.

 @param options - the text before and the text after

 @returns the one-based numbers of the changed lines, in order

 @example
 ```ts
 changedLines({ before: 'a\nb\n', after: 'a\nc\n' }); // [2]
 ```
 */
export function changedLines({ before, after, }: {
  readonly before: string;
  readonly after: string;
},): readonly number[] {
  const was: readonly string[] = before.split('\n',);
  const now: readonly string[] = after.split('\n',);
  /**
   The changed lines, which a line's own number names.
   */
  const lines: number[] = [];
  for (let position = 0; position < Math.max(was.length, now.length); position += 1)
    if (was[position] !== now[position]) lines.push(position + 1,);
  return lines;
}

/**
 Every folder under the crate's source root that holds source files, including a group folder's own children.

 @param options - the crate's root and the source root's path under `src/`

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 const folders = await foldersUnder({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
async function foldersUnder({ crateRoot, sourceRoot, }: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   Each folder's path under `src/`.
   */
  const folders: string[] = [];
  for (const entry of await readdir(
    root,
    { withFileTypes: true, },
  )) {
    if (!entry.isDirectory()) continue;
    const path: string = join(
      root,
      entry.name,
    );
    const children = await readdir(
      path,
      { withFileTypes: true, },
    );
    if (children.some(function isRust(child): boolean {
      return child.isFile() && child.name.endsWith('.rs',);
    },)) folders.push(`${sourceRoot}/${entry.name}`,);
    for (const child of children) {
      if (child.isDirectory()) folders.push(`${sourceRoot}/${entry.name}/${child.name}`,);
    }
  }
  return folders.toSorted();
}

/**
 The names of the entries one folder holds, never read through a link.

 @param folder - the folder to list

 @returns the names of its entries, in code unit order

 @example
 ```ts
 const names = await entryNamesOf({ folder: '/repo/package/git-policy/cli/src/lock/uses' });
 ```
 */
async function entryNamesOf({ folder, }: {
  readonly folder: string;
},): Promise<readonly string[]> {
  return (await readdir(folder,)).toSorted();
}

/**
 The folders each target folder's moved files use, read from the rewritten text of the crate's sources.

 A use names a folder under `crate::`, with one segment for a folder of the source root and with two when the folder stands
 under a shelf (`crate::<shelf>::<folder>::`), so both shapes are read and the folder's own name is what the graph holds.

 @param options - the placements, the rewritten sources and the old folder's name

 @returns the folders each target folder uses, keyed by the target folder's name

 @example
 ```ts
 const used = foldersUsed({ placements, newSourceText, oldFolder: 'lock' });
 ```
 */
function foldersUsed({ placements, newSourceText, oldFolder, }: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly oldFolder: string;
},): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   The folders each target folder uses.
   */
  const used: Map<string, Set<string>> = new Map();
  for (const placement of placements) used.set(placement.targetFolder, new Set(),);
  for (const placement of placements) {
    /**
     The file's text as the move writes it, whose test files count here: a `uses/` link follows the code a folder holds,
     and the file that makes a test-only use is a file of the folder all the same.
     */
    const text: string = newSourceText.get(`src/${placement.source}`,) ?? '';
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::([a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      if (found[1] === oldFolder) continue;
      const name: string | undefined = found[1];
      if (name !== undefined) used.get(placement.targetFolder,)?.add(name,);
    }
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::[a-z_][a-z0-9_]*::([a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      const name: string | undefined = found[1];
      if (name !== undefined) used.get(placement.targetFolder,)?.add(name,);
    }
  }
  return used;
}

/**
 Whether a folder's own files use one target folder, read from the rewritten text.

 @param options - the rewritten sources, the folder's path under `src/`, the target folder's name and its path after the
 move

 @returns whether a file of that folder names the target folder after `crate::`

 @example
 ```ts
 usesFolder({ newSourceText, folder: 'health', target: 'the_lock', folderPaths });
 ```
 */
function usesFolder({ newSourceText, folder, target, modulePaths, }: {
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
  readonly modulePaths: ReadonlyMap<string, string>;
},): boolean {
  const prefix: string = modulePaths.get(target,) ?? target;
  for (const [path, text] of newSourceText) {
    if (!path.startsWith(`src/${folder}/`,)) continue;
    if (new RegExp(
      `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: prefix, },)}(?:::|;)`,
      'u',
    ).test(text,)) return true;
  }
  return false;
}

/**
 The `uses/` links the move renames: the links from the moved folder, and the links other folders hold to it.

 A link's own target is a folder. A folder the move splits into several target folders leaves one link per target whose
 files use that folder, and a folder that uses the moved folder gets one link per target whose files it uses.

 @param options - the crate's root, the folder's paths, the placement and the rewritten text of the crate's sources

 @returns each link's old path and new path

 @example
 ```ts
 const links = await linkMoves({ crateRoot, sourceFolder, oldFolder, answer, newSourceText });
 ```
 */
async function linkMoves({ crateRoot, sourceFolder, oldFolder, placements, newSourceText, sourceRoot, folderPaths, modulePaths, levelTake, leaving, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly leaving?: TheFilesLeaving | undefined;
},): Promise<{
  readonly links: readonly MovedPath[];
  readonly made: readonly MadeLink[];
  readonly removed: readonly string[];
}> {
  if (leaving !== undefined && !leaving.theFolderGoes) return linksOfTheFilesLeaving({
    crateRoot,
    sourceFolder,
    oldFolder,
    placements,
    newSourceText,
    sourceRoot,
    folderPaths,
    leaving,
  },);
  /**
   The target folders the move writes, each once.
   */
  const targets: readonly string[] = [...new Set(placements.map(function targetOf(placement): string {
    return placement.targetFolder;
  },),),];
  /**
   The folders each target folder's moved files use.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements,
    newSourceText,
    oldFolder,
  },);
  /**
   Every link the move renames.
   */
  const links: MovedPath[] = [];
  /**
   The moved folder's own links, each of which belongs to every target folder whose files use its target.
   */
  const oldUsesFolder: string = join(
    crateRoot,
    'src',
    sourceFolder,
    'uses',
  );
  if (existsSync(oldUsesFolder,)) {
    for (const entry of await entryNamesOf({ folder: oldUsesFolder, },)) {
      /**
       An entry named for one of this move's own target folders is the folder's link to the folder it becomes: an earlier
       move wrote it into this folder's `uses/`, and copying it into that target folder would make the folder use itself.
       */
      if (targets.includes(entry,)) continue;
      for (const target of targets) {
        if (usedByTarget.get(target,)?.has(entry,) !== true) continue;
        links.push({
          from: `src/${sourceFolder}/uses/${entry}`,
          to: `src/${folderPaths.get(target,) ?? target}/uses/${entry}`,
        },);
      }
    }
  }
  /**
   Every other folder's link to the moved folder, renamed to each target that folder's files use.
   */
  for (const folder of await foldersUnder({
    crateRoot,
    sourceRoot,
  },)) {
    if (folder === sourceFolder) continue;
    const oldLink: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
      oldFolder,
    );
    if (!existsSync(oldLink,)) continue;
    const used: readonly string[] = targets.filter(function usedHere(target): boolean {
      return usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths,
      },);
    },);
    const each: readonly string[] = used.length > 0 ? used : targets.slice(0, 1,);
    /**
     The link's own path after the level take, when this move takes the level.
     */
    const linkFolder: string = levelTake ? withoutLevel({
      path: folder,
      sourceRoot,
    },) : folder;
    for (const target of each) {
      links.push({
        from: `src/${folder}/uses/${oldFolder}`,
        to: `src/${linkFolder}/uses/${target}`,
      },);
    }
  }
  return {
    links,
    made: [],
    removed: [],
  };
}

/**
 The `uses/` links of a folder that keeps standing, and of the folders the files it loses land in.

 A folder that loses some of its files keeps every link one of the files it keeps uses, gains no link for a folder only a
 file that left used, and loses the link of a folder no file of it uses any more. Each target folder gains a link for
 every folder a file that landed in it uses, beside the links it already holds.

 @param options - the crate's root, the folder's paths, its placements, the rewritten text and the files that leave

 @returns the links the move removes, the links it writes at a path no link stood at, and no link it renames

 @example
 ```ts
 await linksOfTheFilesLeaving({ crateRoot, sourceFolder, oldFolder, placements, newSourceText, folderPaths, leaving });
 ```
 */
async function linksOfTheFilesLeaving({ crateRoot, sourceFolder, oldFolder, placements, newSourceText, sourceRoot, folderPaths, leaving, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly leaving: TheFilesLeaving;
},): Promise<{
  readonly links: readonly MovedPath[];
  readonly made: readonly MadeLink[];
  readonly removed: readonly string[];
}> {
  /**
   The target folders the files that leave land in, each once.
   */
  const targets: readonly string[] = [...new Set(placements.filter(function leaves(placement): boolean {
    return leaving.sources.includes(placement.source,);
  },).map(function targetOf(placement): string {
    return placement.targetFolder;
  },),),];
  /**
   The folder the files stayed in, and the folders their new text names.
   */
  const usedByTheFolder: ReadonlySet<string> = new Set([...foldersUsed({
    placements: placements.filter(function stays(placement): boolean {
      return !leaving.sources.includes(placement.source,);
    },),
    newSourceText,
    oldFolder,
  },).values(),].flatMap(function names(folders): readonly string[] {
    return [...folders,];
  },),);
  /**
   Each target folder's own path under `src/`, and the segments a `crate::` path names it by, read from the placements
   that land in it: a folder the tree did not hold has no entry of the crate's own to read either from.
   */
  const targetPaths: ReadonlyMap<string, string> = new Map(placements
    .filter(function leaves(placement): boolean {
      return leaving.sources.includes(placement.source,);
    },)
    .map(function pair(placement): [string, string] {
      return [
        placement.targetFolder,
        underSourceRoot({
          sourceFolder: sourceRoot,
          path: placement.modulePath.split('::',).join('/',),
        }),
      ];
    },),);
  const targetModules: ReadonlyMap<string, string> = new Map(placements
    .filter(function leaves(placement): boolean {
      return leaving.sources.includes(placement.source,);
    },)
    .map(function pair(placement): [string, string] {
      return [placement.targetFolder, placement.modulePath,];
    },),);
  /**
   The folders each target folder's files use, keyed by the target folder's name.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements: placements.filter(function leaves(placement): boolean {
      return leaving.sources.includes(placement.source,);
    },),
    newSourceText,
    oldFolder,
  },);
  const made: MadeLink[] = [];
  const removed: string[] = [];
  /**
   Each friend folder the folder's own links name: a link a file of the folder still uses stays where it stands, and a
   target folder whose files use the friend folder gains a link of its own. A link no file of the folder uses any more,
   and that no target folder's files use either, is removed.
   */
  /**
   The folder's own `uses/` folder, and no entry when it holds none: a folder of files that use nothing has no links.
   */
  const usesFolderPath: string = join(
    crateRoot,
    'src',
    sourceFolder,
    'uses',
  );
  for (const entry of existsSync(usesFolderPath,) ? await entryNamesOf({ folder: usesFolderPath, },) : []) {
    /**
     The link the folder holds, and the folder it points at, read from its own text: a link a move carries is written
     with the path the standing link already spells.
     */
    const at: string = join(
      crateRoot,
      'src',
      sourceFolder,
      'uses',
      entry,
    );
    const pointedAt: string = relative(
      join(
        crateRoot,
        'src',
      ),
      resolve(
        dirname(at,),
        await readlink(at,),
      ),
    );
    const each: readonly string[] = targets.filter(function usesIt(target): boolean {
      return usedByTarget.get(target,)?.has(entry,) === true;
    },);
    if (!usedByTheFolder.has(entry,) && each.length === 0) {
      removed.push(`src/${sourceFolder}/uses/${entry}`,);
    }
    for (const target of each) {
      made.push({
        path: `src/${targetPaths.get(target,) ?? (folderPaths.get(target,) ?? target)}/uses/${entry}`,
        to: pointedAt,
      },);
    }
  }
  /**
   Each other folder's link to the folder that keeps standing, which only gains the target folders the folder's files use.
   */
  for (const folder of await foldersUnder({
    crateRoot,
    sourceRoot,
  },)) {
    if (folder === sourceFolder) continue;
    const oldLink: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
      oldFolder,
    );
    if (!existsSync(oldLink,)) continue;
    for (const target of targets) {
      if (!usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths: targetModules,
      },)) continue;
      made.push({
        path: `src/${folder}/uses/${target}`,
        to: targetPaths.get(target,) ?? target,
      },);
    }
  }
  return {
    links: [],
    made,
    removed,
  };
}

/**
 What the folder rule's allow list becomes, and what the move did to each line.

 The rule matches a raw key line by its whole text, so a line naming the moved folder is rewritten where the folder's own
 path stands. A `missing-link` line whose link the move wrote is deleted, because the finding it tolerated is gone. A
 `uses` line whose endpoint named the moved folder becomes one line per target folder the use reaches, and every added
 line carries the files that made the use before the move.

 @param options - the crate's root, the old folder's name, the placement, the links and both readings of the sources

 @returns the file's new text and what the move did to it

 @throws SourceFolderMoveRefusal when a line naming the moved folder is a shape the tool does not rewrite

 @example
 ```ts
 const allowList = await planAllowList({ crateRoot, oldFolder, answer, links, oldSourceText, newSourceText });
 ```
 */
async function planAllowList({ crateRoot, oldFolder, sourceFolder, placements, links, removed, oldSourceText, newSourceText, folderPaths, modulePaths, levelTake, sourceRoot, group, splitIndexes, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly links: readonly MovedPath[];
  readonly removed: readonly string[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
},): Promise<{ readonly path: string; readonly text: string; readonly report: AllowListReport; }> {
  const path: string = join(
    crateRoot,
    'layout-allow-list',
    'folder-rule.txt',
  );
  const text: string = await readFile(
    path,
    'utf8',
  );
  const lines: readonly string[] = text.split('\n',);
  /**
   The lines before the list itself, which stay as they stand.
   */
  const headerEnd: number = lines.findIndex(function isData(line): boolean {
    return line !== '' && !line.startsWith('#',);
  },);
  const header: readonly string[] = lines.slice(
    0,
    headerEnd,
  );
  const data: readonly string[] = lines.slice(headerEnd,).filter(function isEntry(line): boolean {
    return line !== '';
  },);
  /**
   The new lines the move writes, each with what it reports.
   */
  const kept: string[] = [];
  const renamed: { from: string; to: readonly string[]; }[] = [];
  const emptied: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const line of data) {
    const next: { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } | undefined = allowLine({
      line,
      oldFolder,
      sourceFolder,
      placements,
      links,
      oldSourceText,
      newSourceText,
      folderPaths,
      modulePaths,
      crateRoot,
      sourceRoot,
      group,
      splitIndexes,
      levelTake,
    },);
    if (next === undefined) {
      kept.push(line,);
      continue;
    }
    if (next.lines.length === 0) {
      emptied.push(line,);
      continue;
    }
    if (next.lines.length > 0 && next.lines[0] !== line) {
      renamed.push({
        from: line,
        to: next.lines,
      },);
    }
    kept.push(...next.lines,);
    added.push(...next.added,);
  }
  /**
   One line with the source root's own level taken off every path, when this move takes it: a line names a folder of the
   crate, and every folder of the crate moves up with the level.
   */
  function withoutTheLevel(line: string): string {
    if (!levelTake) return line;
    return line.split(`src/${sourceRoot}/`,).join('src/',).split(`${sourceRoot}/`,).join('',);
  }
  /**
   Every `uses/` link the move leaves, each by the path it stands at after the move: a link the move renames takes its new
   path, and every other link keeps its own with the source root's level taken off when this move takes it.
   */
  const linkPaths: ReadonlySet<string> = new Set([
    ...(await linkPathsNow({ crateRoot, },)).map(function afterTheMove(path): string {
      /**
       The link's own new path, when this move renames it.
       */
      const renamed: MovedPath | undefined = links.find(function fromThatPath(link): boolean {
        return link.from === path;
      },);
      if (renamed !== undefined) return renamed.to;
      return levelTake ? withoutLevel({ path, sourceRoot, },) : path;
    },),
    ...links.map(function newPath(link): string {
      return link.to;
    },),
  ],);
  /**
   The path under `src/` each target folder has after the move, which a line's end names.
   */
  const targetPaths: ReadonlySet<string> = new Set([...new Set(folderPaths.values(),),].map(function underSrc(path): string {
    return `src/${path}`;
  },),);
  /**
   The list's `uses` and `missing-link` lines, read against the folder graph the move leaves.
   */
  const reconciled: { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; readonly deleted: readonly string[]; } = reconcileUseLines({
    lines: kept.map(withoutTheLevel,),
    graph: postMoveFolderGraph({
      placements,
      newSourceText,
      levelTake,
      sourceRoot,
      unlinked: new Set(removed,),
    },),
    targetPaths,
    linkPaths,
  },);
  const usedLines: readonly string[] = reconciled.lines;
  added.push(...reconciled.added,);
  emptied.push(...reconciled.deleted,);
  /**
   The line of the list each line the move writes in place of one stands on, which a refusal names: a reader finds the
   line the list holds now, not one the refused move would have written.
   */
  const stoodOn: ReadonlyMap<string, string> = new Map(renamed.flatMap(function eachLine(entry): readonly (readonly [string, string])[] {
    return entry.to.map(function standsOn(line): readonly [string, string] {
      return [withoutTheLevel(line,), withoutTheLevel(entry.from,),];
    },);
  },),);
  refuseLinesNamingAFolderTheMoveTookAway({
    lines: usedLines,
    stoodOn,
    placements,
    removed,
    oldSourceText,
    oldPath: folderAfterTheMove({
      path: `src/${sourceFolder}`,
      levelTake,
      sourceRoot,
    },),
    levelTake,
    sourceRoot,
  },);
  /**
   The lines the list holds after the move, each once: a list that names one finding twice is not a list the reader of
   an allow list accepts, and two old lines may empty into one new line, or into a line the list already holds.
   */
  const held: ReadonlySet<string> = new Set(usedLines.map(withoutTheLevel,),);
  const sorted: readonly string[] = [...held,].toSorted();
  /**
   The lines the list held before the move, which no second copy may name.
   */
  const stood: ReadonlySet<string> = new Set(data.map(withoutTheLevel,),);
  /**
   Each line the move wrote in place of one old line, with the lines the list gains: a line the list held already is no
   line this move added, and the old line's finding is answered where that line stands.
   */
  const renamedOnce: readonly { readonly from: string; readonly to: readonly string[]; }[] = renamed
    .map(function writtenLines(entry): { readonly from: string; readonly to: readonly string[]; } {
      return {
        from: entry.from,
        to: firstOfEach({
          values: entry.to.map(withoutTheLevel,).filter(function stands(line): boolean {
            return held.has(line,) && !stood.has(line,);
          },),
        },),
      };
    },);
  const deleted: readonly string[] = [...emptied, ...renamedOnce.filter(function lost(entry): boolean {
    return entry.to.length === 0;
  },).map(function from(entry): string {
    return entry.from;
  },),];
  const nextText: string = `${[...header, ...sorted,].join('\n',)}\n`;
  return {
    path: relative(
      crateRoot,
      path,
    ),
    text: nextText,
    report: {
      path: relative(
        crateRoot,
        path,
      ),
      beforeLines: data.length,
      afterLines: sorted.length,
      beforeByFirstWord: countByFirstWord({ lines: data, },),
      afterByFirstWord: countByFirstWord({ lines: sorted, },),
      renamed: renamedOnce.filter(function changed(entry): boolean {
        return entry.to.length > 0;
      },),
      deleted,
      added: reportAddedLines({
        added: added.map(function writtenLine(entry): AddedAllowLine {
          return {
            ...entry,
            line: withoutTheLevel(entry.line,),
          };
        },),
        held,
        stood,
      },),
    },
  };
}

/**
 The folders of the crate after the move, each use between two of them, and the file that makes it.

 The two layout rules read the folder graph of production code only, and they report a use inside one folder as no
 dependency at all. A move needs the same graph to know which of its lines a use still needs: a `uses` line tolerates a
 use only inside a loop, and a pair with a use and no `uses/` link needs a `missing-link` line.

 @param options - the crate's root, the placements, every source file's text after the move, the source root's level
 and the paths the move removes

 @returns the folder of each file, each folder's uses, and the file that makes each use

 @example
 ```ts
 const graph = postMoveFolderGraph({ crateRoot, placements, newSourceText, levelTake, sourceRoot, unlinked });
 ```
 */
function postMoveFolderGraph({ placements, newSourceText, levelTake, sourceRoot, unlinked, }: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
  readonly unlinked: ReadonlySet<string>;
}): {
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly edges: ReadonlyMap<string, ReadonlySet<string>>;
  readonly userOf: ReadonlyMap<string, string>;
  readonly movedOf: ReadonlyMap<string, string>;
} {
  /**
   The target folder each placed file lands in, keyed by the path the file stood at.
   */
  const placed: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [string, string] {
    return [`src/${placement.source}`, `src/${dirname(placement.target,)}`,];
  },),);
  /**
   The folder each file stands in after the move, keyed by the path it stood at.
   */
  const folderOfFile: Map<string, string> = new Map();
  for (const path of newSourceText.keys()) {
    /**
     A file the move removes stands nowhere after it, so it makes no folder and no use: an index a split reads away would
     otherwise keep the folder the move empties in the graph.
     */
    if (unlinked.has(path,)) continue;
    const here: string | undefined = placed.get(path,);
    if (here !== undefined) {
      folderOfFile.set(path, here,);
      continue;
    }
    /**
     The folder the file keeps, which its own path already names under `src/`, with the source root's own level taken off
     when this move takes it.
     */
    const kept: string = dirname(path,);
    folderOfFile.set(
      path,
      levelTake ? withoutLevel({ path: kept, sourceRoot, },) : kept,
    );
  }
  /**
   The module path each folder of the crate is named by after the move, keyed by that path.
   */
  const moduleFolders: Map<string, string> = new Map();
  for (const folder of new Set(folderOfFile.values(),)) {
    /**
     The folder's own segments under `src/`, which no `crate::` path writes the `src` of, and none of which names the
     source root either: a module path begins below it.
     */
    const segments: readonly string[] = modulePathOfFolder({
      path: folder.replace(/^src\//u, '',),
      sourceRoot,
    },).split('/',);
    moduleFolders.set(
      segments.join('::',),
      folder,
    );
  }
  /**
   Each folder's uses, and the file and the moved file that make each one.
   */
  const edges: Map<string, Set<string>> = new Map();
  const userOf: Map<string, string> = new Map();
  const movedOf: Map<string, string> = new Map();
  /**
   The file each module of a target folder is declared in, keyed by its module path.
   */
  const moduleOfFile: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [string, string] {
    return [[placement.modulePath, placement.targetModule,].filter(function isSegment(segment): boolean {
      return segment !== '';
    },).join('::',), `src/${placement.source}`,];
  },),);
  for (const [path, text] of newSourceText) {
    /**
     The file's folder after the move, and nothing when the move gives it none.
     */
    const here: string | undefined = folderOfFile.get(path,);
    if (here === undefined) continue;
    /**
     The file's text as the rules read it, which holds no test file and no item `#[cfg(test)]` gates.
     */
    const read: string = productionTextOf({ text, path, },);
    if (read === '') continue;
    for (const found of read.matchAll(/(?<![A-Za-z0-9_])crate::([a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)*)/gu,)) {
      /**
       The path the use names, and the folder it resolves to, which the longest folder prefix gives.
       */
      const named: string = found[1] ?? '';
      const segments: readonly string[] = named.split('::',);
      let there: string | undefined;
      let resolved = '';
      for (let at = segments.length; at > 0; at -= 1) {
        const candidate: string = segments.slice(0, at,).join('::',);
        const folder: string | undefined = moduleFolders.get(candidate,);
        if (folder === undefined) continue;
        there = folder;
        resolved = candidate;
        break;
      }
      if (there === undefined || there === here) continue;
      const held: Set<string> = edges.get(here,) ?? new Set();
      held.add(there,);
      edges.set(here, held,);
      /**
       The use's own key, which the file that makes it is recorded under.
       */
      const key: string = `${here} -> ${there}`;
      if (!userOf.has(key,)) userOf.set(key, path,);
      /**
       The moved file the use named, when the folder it resolved to is a target folder and the segment below it names a
       module of that folder.
       */
      const below: string = segments.slice(resolved.split('::',).length,).join('::',);
      const moved: string | undefined = below === '' ? undefined : moduleOfFile.get(`${resolved}::${below}`,);
      if (moved !== undefined && !movedOf.has(key,)) movedOf.set(key, moved,);
    }
  }
  return {
    folderOfFile,
    edges,
    userOf,
    movedOf,
  };
}

/**
 Whether one folder reaches another, which makes a use between two folders a use inside a loop.

 The folder rule tolerates a `uses` line only for a use inside a loop (`layout_allow_list.rs`, and
 `liveUseEntries`), so a pair whose second folder cannot reach its first is a pair no line may tolerate.

 @param options - each folder's uses, the folder the use leaves and the folder it reaches

 @returns whether the reached folder reaches the leaving folder

 @example
 ```ts
 reachesBack({ edges, from: 'src/a', to: 'src/b' });
 ```
 */
function reachesBack({ edges, from, to, }: {
  readonly edges: ReadonlyMap<string, ReadonlySet<string>>;
  readonly from: string;
  readonly to: string;
}): boolean {
  /**
   The folders still to walk, and the ones already seen.
   */
  const walk: string[] = [to,];
  const seen: Set<string> = new Set([to,],);
  while (walk.length > 0) {
    /**
     The folder this step leaves.
     */
    const here: string | undefined = walk.pop();
    if (here === undefined) continue;
    for (const next of edges.get(here,) ?? new Set()) {
      if (next === from) return true;
      if (seen.has(next,)) continue;
      seen.add(next,);
      walk.push(next,);
    }
  }
  return false;
}

/**
 Every `uses/` link the tree holds now, each by the path it stands at under the crate's root.

 A move needs the links the tree already holds to know which use a line can be a `missing-link` about: a link that
 stands answers the finding, and one that does not is what the line records.

 @param crateRoot - the crate's root

 @returns each link's path under the crate's root, in code unit order

 @example
 ```ts
 await linkPathsNow({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function linkPathsNow({ crateRoot, }: {
  readonly crateRoot: string;
}): Promise<readonly string[]> {
  /**
   Every entry under the crate's source root, which a link is one of.
   */
  const entries: readonly string[] = await everyEntryUnder({ folder: join(
    crateRoot,
    'src',
  ), },);
  const links: string[] = [];
  for (const path of entries) {
    if (!path.split('/').includes('uses',)) continue;
    if (await isALink({ path: join(
      crateRoot,
      'src',
      path,
    ), },)) links.push(`src/${path}`,);
  }
  return links;
}

/**
 The shelves one move's target folders stand under, each once, which is what a group folder the move carries away
 becomes.

 @param options - the move's placement and the path of each target folder

 @returns each shelf's path under `src/`, in code unit order

 @example
 ```ts
 shelvesOfTheMove({ placements, folderPaths }); // ['a_group_of_two_folders']
 ```
 */
function shelvesOfTheMove({ placements, folderPaths, }: {
  readonly placements: readonly FilePlacement[];
  readonly folderPaths: ReadonlyMap<string, string>;
},): readonly string[] {
  /**
   The folder each target folder stands in, which is the shelf, or no shelf when it stands directly under `src/`.
   */
  const shelves: ReadonlySet<string> = new Set(targetsOf({ placements, },).map(function shelfOf(target): string {
    return dirname(folderPaths.get(target,) ?? target,);
  },),);
  return [...shelves,].filter(function isAShelf(path): boolean {
    return path !== '.' && path !== '';
  },).toSorted();
}

/**
 The lines a `names-group` line becomes when the folder it names stands inside the folder the move carries away.

 A line `names-group <moved>/<nested> <group>` names a folder the move empties at its folder end, so the line is written
 for the target folders the nested folder's files land in, and only where a file that lands there names the group after the
 move: a line tolerates a finding that stands, and a target folder whose files name no group carries no line. When the
 line's group end names the moved folder too, that folder is gone with the group it stood for, so the groups the line can
 name are the shelves the move's target folders stand under.

 @param options - the line's words, the moved folder, the source folder's path, the placement, the rewritten sources, the
 target folders' paths, the crate's root, the source root and whether the move takes that root's own level

 @returns the lines the move writes, each beyond the first with the file pair that proves it

 @example
 ```ts
 const next = namesGroupOfAFolderInsideTheMovedOne({ words, oldPath, sourceFolder: 'native/parent_folder', ... });
 ```
 */
function namesGroupOfAFolderInsideTheMovedOne({ words, oldPath, sourceFolder, placements, newSourceText, folderPaths, crateRoot, sourceRoot, levelTake, }: {
  readonly words: readonly string[];
  readonly oldPath: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } | undefined {
  /**
   The nested folder the line's first end names, as its path under `src/`.
   */
  const named: string = wordOf({ words, position: 1, },);
  /**
   The nested folder's own path under the source folder, which its files' paths begin with.
   */
  const inside: string = named.slice(oldPath.length + 1,);
  /**
   This move's placements of the nested folder's files, which are the ones whose new folder the line is written for.
   */
  const moved: readonly FilePlacement[] = placements.filter(function isInTheNestedFolder(placement): boolean {
    return placement.source.startsWith(`${sourceFolder}/${inside}/`,);
  },);
  if (moved.length === 0) return undefined;
  /**
   The group the line names at its second end, and its path after the move.
   */
  const group: string = wordOf({ words, position: 2, },);
  const groupAfter: string = folderAfterTheMove({
    path: group,
    levelTake,
    sourceRoot,
  },);
  /**
   Whether this move carries the group folder away, which leaves only the shelves its children land under. A move of some
   of a folder's files leaves the folder standing with the files it keeps, and then the group the line names stands as it
   is.
   */
  const theGroupGoes: boolean = (group === oldPath || group.startsWith(`${oldPath}/`,))
    && !placements.some(function keepsAFileThere(placement): boolean {
      return `src/${placement.target}`.startsWith(`${groupAfter}/`,);
    },);
  /**
   The groups the line can name after the move: the group it names where that folder stands, and otherwise each shelf this
   move's target folders stand under, because the group folder's own children are the folders that land there.
   */
  const groups: readonly string[] = theGroupGoes
    ? shelvesOfTheMove({
      placements,
      folderPaths,
    },).map(function underSrc(shelf): string {
      return `src/${shelf}`;
    },)
    : [folderAfterTheMove({
      path: group,
      levelTake,
      sourceRoot,
    },),];
  const lines: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const target of targetsOf({ placements: moved, },)) {
    /**
     The path the target folder stands at after the move, which the line's folder end names.
     */
    const folder: string = `src/${folderPaths.get(target,) ?? target}`;
    for (const oneGroup of groups) {
      /**
       The files that land in that target folder and name the group after the move, which are the line's proof.
       */
      const proof: readonly string[] = filesNamingTheFolderAfterTheMove({
        placements: moved,
        target,
        folder: oneGroup,
        newSourceText,
        crateRoot,
        folderPaths,
        sourceRoot,
      },);
      if (proof.length === 0) continue;
      const line: string = `names-group ${folder} ${oneGroup}`;
      const first: boolean = lines.length === 0;
      lines.push(line,);
      if (first) continue;
      added.push({
        line,
        usedBy: proof,
        stoodBefore: proof,
      },);
    }
  }
  return {
    lines,
    added,
  };
}

/**
 The files of one target folder whose text after the move names a folder.

 @param options - the nested folder's placement, the target folder, the folder the line names and the rewritten sources

 @returns each file's path as the tree held it, in code unit order

 @example
 ```ts
 const files = filesNamingTheFolderAfterTheMove({ placements: moved, target: 'the_lock', folder: 'src/the_group', ... });
 ```
 */
function filesNamingTheFolderAfterTheMove({ placements, target, folder, newSourceText, crateRoot, folderPaths, sourceRoot, }: {
  readonly placements: readonly FilePlacement[];
  readonly target: string;
  readonly folder: string;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
},): readonly string[] {
  const files: string[] = [];
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    const standing: string = `src/${placement.source}`;
    if (!textNamesFolder({
      text: productionTextOf({
        text: newSourceText.get(standing,) ?? '',
        path: standing,
      },),
      folder: folder.replace(/^src\//u, '',),
      sourceRoot,
      crateRoot,
      folderPaths,
    },)) continue;
    files.push(standing,);
  }
  return files.toSorted();
}

/**
 Refuses every line the list would hold that names a path under the folder this move carries away and that no file stands
 under after the move.

 A line of the list may name a folder, a file or a link, and every word of it names something the tree holds: a word that
 names the folder the move empties is a line whose finding no longer stands, and a shape the tool cannot write. The move
 refuses it with the line's own text before its first write, so a later sweep stops on it rather than leaving it.

 @param options - the lines the list would hold, the line of the list each of them stands on, the move's placement, the
 paths it removes, both readings of the sources, the folder the move carries away and whether it takes the source root's
 own level

 @returns nothing

 @throws SourceFolderMoveRefusal when a line names a path under the moved folder that no file stands under after the move

 @example
 ```ts
 refuseLinesNamingAFolderTheMoveTookAway({ lines, stoodOn, placements, removed, oldSourceText, oldPath: 'src/native/parent_folder', levelTake: false, sourceRoot: 'native' });
 ```
 */
function refuseLinesNamingAFolderTheMoveTookAway({ lines, stoodOn, placements, removed, oldSourceText, oldPath, levelTake, sourceRoot, }: {
  readonly lines: readonly string[];
  readonly stoodOn: ReadonlyMap<string, string>;
  readonly placements: readonly FilePlacement[];
  readonly removed: readonly string[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly oldPath: string;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
},): void {
  /**
   The files this move carries to another path or removes, each by the path it stands at now.
   */
  const carried: ReadonlySet<string> = new Set([
    ...placements.filter(function anotherPath(placement): boolean {
      return placement.source !== placement.target;
    },).map(function underCrate(placement): string {
      return `src/${placement.source}`;
    },),
    ...removed,
  ],);
  /**
   Every path a file of the crate stands at after the move: a placed file at its target, and every other file where the
   move leaves it.
   */
  const standing: readonly string[] = [
    ...[...oldSourceText.keys(),].filter(function keepsItsPath(path): boolean {
      return !carried.has(path,);
    },).map(function afterTheMove(path): string {
      return levelTake ? withoutLevel({ path, sourceRoot, },) : path;
    },),
    ...placements.map(function atItsTarget(placement): string {
      return `src/${placement.target}`;
    },),
  ];
  for (const line of lines) {
    /**
     A `group-file` line records a file a group folder may not hold, and the branch that reads it keeps the line while the
     file stays, so its group word is left as that branch writes it.
     */
    if (line.startsWith('group-file ',)) continue;
    for (const word of line.split(' ',)) {
      if (word !== oldPath && !word.startsWith(`${oldPath}/`,)) continue;
      /**
       A link's own path, and a file's, are written by the line's own branch: what no branch rewrote is a folder.
       */
      const segments: readonly string[] = word.split('/',);
      if (segments.includes('uses',)) continue;
      if (segments.at(-1,)?.includes('.',) === true) continue;
      if (standing.some(function underIt(path): boolean {
        return path.startsWith(`${word}/`,);
      },)) continue;
      throw new SourceFolderMoveRefusal(
        anAllowListLineTheMoveCannotWrite({ line: stoodOn.get(line,) ?? line, word, }),
      );
    }
  }
}

/**
 One list's `uses` and `missing-link` lines, read against the folder graph the move leaves.

 A `uses` line tolerates a use only inside a loop, and a `missing-link` line records a pair whose use holds no link. A
 split makes uses between target folders visible and leaves others where they were, so every line about a pair with a
 target folder at either end is read again: one whose pair holds no use, or a `uses` line whose pair is in no loop, is
 dead and is dropped; and a pair with a use and no `uses` line, or no link, gains the line it needs.

 @param options - the list's lines after the move, the folder graph, the target folders' paths, the links that stand and
 the crate's root

 @returns the lines the list keeps, each line the reconciliation adds with its proof, and each line it drops

 @example
 ```ts
 reconcileUseLines({ lines, graph, targetPaths, linkPaths });
 ```
 */
function reconcileUseLines({ lines, graph, targetPaths, linkPaths, }: {
  readonly lines: readonly string[];
  readonly graph: ReturnType<typeof postMoveFolderGraph>;
  readonly targetPaths: ReadonlySet<string>;
  readonly linkPaths: ReadonlySet<string>;
}): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; readonly deleted: readonly string[]; } {
  /**
   Whether a link stands at one folder's `uses/` entry after the move.
   */
  function linked({ from, to }: { readonly from: string; readonly to: string }): boolean {
    return linkPaths.has(`${from}/uses/${lastSegment({ path: to, },)}`,);
  }
  /**
   The lines the list keeps, the lines dropped, and the lines added with their proofs.
   */
  const kept: string[] = [];
  const dropped: string[] = [];
  const added: AddedAllowLine[] = [];
  /**
   The `uses` and `missing-link` lines the list holds after the reconciliation, so a pair takes one line of each kind.
   */
  const holds: Set<string> = new Set();
  for (const line of lines) {
    /**
     The line's words, and the two folder ends a `uses` or a `missing-link` line carries.
     */
    const words: readonly string[] = line.split(' ',);
    const twoEnded: boolean = (words[0] === 'uses' || words[0] === 'missing-link')
      && words.length >= 4 && words[2] === '->';
    if (!twoEnded) {
      kept.push(line,);
      continue;
    }
    /**
     The folders the line's two ends name, each as a path under `src/`.
     */
    const from: string = wordOf({ words, position: 1, },);
    const to: string = wordOf({ words, position: 3, },);
    if (from === to) {
      dropped.push(line,);
      continue;
    }
    /**
     Whether the line is about a pair this move can speak of: one whose use a target folder is at either end of.
     */
    const involved: boolean = targetPaths.has(from,) || targetPaths.has(to,);
    if (!involved) {
      kept.push(line,);
      holds.add(line,);
      continue;
    }
    /**
     Whether the pair holds a use after the move, and whether that use is inside a loop.
     */
    const used: boolean = graph.edges.get(from,)?.has(to,) === true;
    const looped: boolean = used && reachesBack({
      edges: graph.edges,
      from,
      to,
    },);
    /**
     Whether a `uses/` link answers the pair, which is what a `missing-link` line may not be written for.
     */
    const hasLink: boolean = linked({ from, to, },);
    if (words[0] === 'uses') {
      if (!looped) {
        dropped.push(line,);
        continue;
      }
      kept.push(line,);
      holds.add(line,);
      continue;
    }
    if (!used || hasLink) {
      dropped.push(line,);
      continue;
    }
    kept.push(line,);
    holds.add(line,);
  }
  /**
   Every pair the split speaks of, which gains the line its use needs.
   */
  const pairs: readonly (readonly [string, string])[] = [...graph.edges,].flatMap(function ofOne(entry): readonly (readonly [string, string])[] {
    const [from, targets,] = entry;
    return [...targets,].map(function pair(to): readonly [string, string] {
      return [from, to,];
    },);
  },);
  for (const [from, to] of pairs) {
    if (from === to) continue;
    if (!targetPaths.has(from,) && !targetPaths.has(to,)) continue;
    /**
     Whether the pair's use is inside a loop, and whether a link answers it.
     */
    const looped: boolean = reachesBack({
      edges: graph.edges,
      from,
      to,
    },);
    const hasLink: boolean = linked({ from, to, },);
    /**
     The proof of both lines: the file that makes the use, and the moved file it named.
     */
    const using: string = graph.userOf.get(`${from} -> ${to}`,) ?? '';
    const named: string = graph.movedOf.get(`${from} -> ${to}`,) ?? using;
    if (using === '') continue;
    if (looped) {
      /**
       The line the loop's edge needs, which the list may already hold.
       */
      const line = `uses ${from} -> ${to}`;
      if (!holds.has(line,)) {
        holds.add(line,);
        kept.push(line,);
        added.push({
          line,
          usedBy: [using,],
          stoodBefore: [named,],
        },);
      }
    }
    if (hasLink) continue;
    /**
     The line the pair's missing link needs, which the list may already hold.
     */
    const line = `missing-link ${from} -> ${to}`;
    if (holds.has(line,)) continue;
    holds.add(line,);
    kept.push(line,);
    added.push({
      line,
      usedBy: [using,],
      stoodBefore: [named,],
    },);
  }
  return {
    lines: kept,
    added,
    deleted: dropped,
  };
}

/**
 The entries of one list, each kept once, in the order they came.

 @param options - the values to keep

 @returns the values with every repeat after the first left out

 @example
 ```ts
 firstOfEach({ values: ['a', 'b', 'a'] }); // ['a', 'b']
 ```
 */
function firstOfEach({ values, }: {
  readonly values: readonly string[];
},): readonly string[] {
  /**
   The values as they came, each once.
   */
  const kept: string[] = [];
  const seen: Set<string> = new Set<string>();
  for (const value of values) {
    if (seen.has(value)) continue;
    seen.add(value,);
    kept.push(value,);
  }
  return kept;
}

/**
 Every line the move wrote, each once, with only the lines the list now holds that it did not hold before.

 A line two old lines emptied into stands once, so the report names one line the move added; a line the list already held
 is no line the move added, so the report leaves it out.

 @param options - the lines the move reported, the lines the list holds and the lines it held before

 @returns each added line once, in the order the move wrote them

 @example
 ```ts
 reportAddedLines({ added, held, stood });
 ```
 */
function reportAddedLines({ added, held, stood, }: {
  readonly added: readonly AddedAllowLine[];
  readonly held: ReadonlySet<string>;
  readonly stood: ReadonlySet<string>;
},): readonly AddedAllowLine[] {
  /**
   The lines the move added, each once.
   */
  const reported: AddedAllowLine[] = [];
  const written: Set<string> = new Set<string>();
  for (const entry of added) {
    if (!held.has(entry.line,) || stood.has(entry.line,) || written.has(entry.line,)) continue;
    written.add(entry.line,);
    reported.push(entry,);
  }
  return reported;
}

/**
 The count of each first word in one list's lines.

 @param lines - the list's data lines

 @returns the count of each first word, in code unit order

 @example
 ```ts
 countByFirstWord({ lines: ['uses a -> b', 'link p q'] }); // { link: 1, uses: 1 }
 ```
 */
function countByFirstWord({ lines, }: {
  readonly lines: readonly string[];
},): Readonly<Record<string, number>> {
  /**
   The count of each first word.
   */
  const counts: Record<string, number> = {};
  for (const line of lines) {
    const word: string = wordOf({ words: line.split(' ',), position: 0, },);
    counts[word] = (counts[word] ?? 0) + 1;
  }
  return Object.fromEntries(Object.entries(counts,).toSorted(function byWord(left, right): number {
    return left[0] < right[0] ? -1 : 1;
  },),);
}

/**
 Whether a line the move reads may stand as the text the move would write for it.

 A line whose text does not change records the use it recorded where it stood, so it stands without a pair to prove it:
 a move of the folder that holds the line's ends carries no file of them, and the line as it is says what it said. A line
 whose text changes is written only where a file pair of the tree proves the use the new line records.

 @param options - the line as it stood, the line the move would write, and the pair's proof

 @returns whether the move writes the line

 @example
 ```ts
 lineMayStand({ stood: 'missing-link a -> b', next: 'missing-link a -> b', proof: { usedBy: [], stoodBefore: [] } }); // true
 ```
 */
function lineMayStand({ stood, next, proof }: {
  readonly stood: string;
  readonly next: string;
  readonly proof: { readonly usedBy: readonly string[]; };
},): boolean {
  return next === stood || proof.usedBy.length > 0;
}

/**
 The words a line of the allow list the move cannot write is refused with.

 A line of the list records a use, a missing link or a name of a group, and the move rewrites it only where it can say
 what the line becomes. A line it cannot write stops the move before its first write, with the line's whole text and the
 folder its words name, and with the two ways a person writes it: by hand, for the folder the use lands in, or by moving
 the folder the line names as a folder of its own.

 @param options - the line as the list held it, and the folder its words name in a shape the move does not rewrite

 @returns the sentence the move stops with

 @example
 ```ts
 anAllowListLineTheMoveCannotWrite({ line: 'missing-link a -> b', word: 'b' }); // a refusal naming both
 ```
 */
function anAllowListLineTheMoveCannotWrite({ line, word }: {
  readonly line: string;
  readonly word: string;
},): string {
  return `'layout-allow-list/folder-rule.txt' holds the line '${line}', which names '${word}' in a shape this tool does not rewrite: no file pair of the tree proves the use the line records, so write the line by hand for the folder its use lands in, or move the folder the line names as a folder of its own`;
}

/**
 The lines one allow-list line becomes, or nothing when the line does not name the moved folder.

 A line names the folder only as a whole path segment of its own words, so `link
 src/worktree_clone_removal_cancel/uses/testing` names the folder `worktree_clone_removal_cancel` and no part of it is the
 folder `worktree`.

 @param options - the line, the old folder's name, the placement, the links, both readings of the sources, the group
 record and the indexes a split answered

 @returns the lines it becomes, with the added ones and their proofs, or nothing when it names neither the folder nor a
 file of it

 @throws SourceFolderMoveRefusal when the line names the folder in a shape the tool does not rewrite

 @example
 ```ts
 const next = allowLine({ line, oldFolder, answer, links, oldSourceText, newSourceText });
 ```
 */
function allowLine({ line, oldFolder, sourceFolder, placements, links, oldSourceText, newSourceText, folderPaths, modulePaths, crateRoot, sourceRoot, group, splitIndexes, levelTake, }: {
  readonly line: string;
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly links: readonly MovedPath[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly levelTake: boolean;
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } | undefined {
  /**
   The old folder's path as the allow list spells it, which is relative to the package.
   */
  const oldPath: string = `src/${sourceFolder}`;
  /**
   Whether one of the line's own words is the folder's path or stands under it.
   */
  if (!line.split(' ',).some(function namesTheFolder(word): boolean {
    return word === oldPath || word.startsWith(`${oldPath}/`,);
  },)) return undefined;
  const words: readonly string[] = line.split(' ',);
  /**
   Whether both ends of a two-ended line are the moved folder itself: the rule reads a use inside one folder as no folder
   dependency at all, so no line can tolerate it and the split writes none for it.
   */
  if ((words[0] === 'uses' || words[0] === 'missing-link')
    && wordOf({ words, position: 1, },) === oldPath
    && words.at(-1,) === oldPath) return { lines: [], added: [], };
  /**
   The target folders this move writes, each once.
   */
  const eachTarget: readonly string[] = targetsOf({ placements, },);
  /**
   The folders each target folder's moved files use after the move, which a `missing-link` line is rewritten by.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements,
    newSourceText,
    oldFolder,
  },);
  if (words[0] === 'missing-link' && words[2] === '->' && words[3] === oldPath) {
    /**
     The folder the missing link stands for, which the line names first.
     */
    const other: string = words[1] ?? '';
    /**
     The folder the link comes from, as its path under `src/` is written.
     */
    const folder: string = other.replace(/^src\//u, '',);
    /**
     The target folders whose files that folder uses, and whose link the move has not written.
     */
    const open: readonly string[] = eachTarget.filter(function usedHere(target): boolean {
      if (!usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths,
      },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
      if (`src/${folderPaths.get(target,) ?? target}` === folderAfterTheMove({
        path: other,
        levelTake,
        sourceRoot,
      },)) return false;
      return !links.some(function linkHere(link): boolean {
        return link.to === `${other}/uses/${target}`;
      },);
    },);
    /**
     The line each target folder's own finding is written as.
     */
    const lines: readonly string[] = open.map(function one(target): string {
      return `missing-link ${other} -> src/${folderPaths.get(target,) ?? target}`;
    },);
    return provedAllowLines({
      lines,
      proofs: open.map(function proofOf(target: string) {
        return useProof({
          placements,
          oldSourceText,
          folder,
          target,
          movedEnd: 'right',
          crateRoot,
          splitIndexes,
          sourceRoot,
        },);
      },),
    },);
  }
  if (words[0] === 'missing-link' && words[2] === '->' && words[1] === oldPath) {
    /**
     The folder the moved folder's files use, as the line names it last.
     */
    const other: string = words[3] ?? '';
    /**
     The folder that use is made of, as its path under `src/` is written.
     */
    const folder: string = other.replace(/^src\//u, '',);
    /**
     The target folders whose files use that folder, and whose link the move has not written.
     */
    const open: readonly string[] = eachTarget.filter(function usedHere(target): boolean {
      if (!targetUsesFolder({
        placements,
        newSourceText,
        target,
        folder,
        crateRoot,
        folderPaths,
        sourceRoot,
      },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
      if (`src/${folderPaths.get(target,) ?? target}` === folderAfterTheMove({
        path: other,
        levelTake,
        sourceRoot,
      },)) return false;
      return !links.some(function linkHere(link): boolean {
        return link.to === `src/${folderPaths.get(target,) ?? target}/uses/${folder}`;
      },);
    },);
    const lines: readonly string[] = open.map(function one(target): string {
        return `missing-link src/${folderPaths.get(target,) ?? target} -> ${other}`;
      },);
      const proofs: readonly { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }[] = open.map(function proofOf(target: string) {
          return useProof({
            placements,
            oldSourceText,
            folder,
            target,
            movedEnd: 'left',
            crateRoot,
            splitIndexes,
            sourceRoot,
          },);
        },);
      return provedAllowLines({ lines, proofs });
  }
  if (words[0] === 'missing-link' && words[2] === oldPath) {
    const folder: string = wordOf({ words, position: 1, },).replace(/^src\//u, '',);
    const targets: readonly string[] = targetsOf({ placements, },).filter(function usedHere(target): boolean {
      if (!usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths,
      },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
      return `src/${folderPaths.get(target,) ?? target}` !== folderAfterTheMove({
        path: wordOf({ words, position: 1, },),
        levelTake,
        sourceRoot,
      },);
    },);
    const open: readonly string[] = targets.filter(function notLinked(target): boolean {
      return !links.some(function linkHere(link): boolean {
        return link.to === `${words[1]}/uses/${target}`;
      },);
    },);
    if (open.length === 0) return { lines: [], added: [], };
    const lines: readonly string[] = open.map(function one(target): string {
        return `missing-link ${words[1]} -> src/${folderPaths.get(target,) ?? target}`;
      },);
      const proofs: readonly { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }[] = open.map(function proofOf(target: string) {
          return useProof({
            placements,
            oldSourceText,
            folder,
            target,
            movedEnd: 'left',
            crateRoot,
            splitIndexes,
            sourceRoot,
          },);
        },);
      return provedAllowLines({ lines, proofs });
  }
  const second: string = words.length > 1 ? wordOf({ words, position: 1, },) : '';
  if (words[0] === 'link' && second.startsWith(`${oldPath}/uses/`,)) {
    const entry: string = second.slice(`${oldPath}/uses/`.length,);
    const targets: readonly string[] = targetsOf({ placements, },).filter(function usedHere(target): boolean {
      return foldersUsed({
        placements,
        newSourceText,
        oldFolder,
      },).get(target,)?.has(entry,) === true;
    },);
    const lines: readonly string[] = targets.map(function one(target): string {
        return [`link`, `src/${folderPaths.get(target,) ?? target}/uses/${entry}`, ...words.slice(2,),].join(' ',);
      },);
      const proofs: readonly { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }[] = targets.map(function proofOf(target: string) {
          return useProof({
            placements,
            oldSourceText,
            folder: entry,
            target,
            movedEnd: 'left',
            crateRoot,
            splitIndexes,
            sourceRoot,
          },);
        },);
      return provedAllowLines({ lines, proofs });
  }
  if (words[0] === 'link' && second.endsWith(`/uses/${oldFolder}`,)) {
    /**
     Each link the move renames, with the target folder it lands in.
     */
    const renamed: readonly { readonly line: string; readonly target: string; }[] = links
      .filter(function fromThatFolder(link): boolean {
        return link.from === second;
      },)
      .map(function one(link): { readonly line: string; readonly target: string; } {
        return {
          line: [`link`, link.to, ...words.slice(2,),].join(' ',),
          target: eachTarget.find(function landsThere(target): boolean {
            return link.to === `src/${folderPaths.get(target,) ?? target}/uses/${oldFolder}`;
          },) ?? '',
        };
      },);
    const lines: readonly string[] = renamed.map(function one(link): string {
        return link.line;
      },);
      const proofs: readonly { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }[] = renamed.map(function proofOf(link: { readonly line: string; readonly target: string; }) {
          return useProof({
            placements,
            oldSourceText,
            folder: second.slice(0, -`/uses/${oldFolder}`.length,),
            target: link.target,
            movedEnd: 'right',
            crateRoot,
            splitIndexes,
            sourceRoot,
          },);
        },);
      return provedAllowLines({ lines, proofs });
  }
  if (words[0] === 'uses' && words.length === 4
    && wordOf({ words, position: 2, },) === '->' && wordOf({ words, position: 3, },) === oldPath) {
    return splitUseLine({
      other: second,
      placements,
      oldSourceText,
      movedEnd: 'right',
      folderPaths,
      crateRoot,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if (words[0] === 'uses' && words.length === 4
    && wordOf({ words, position: 2, },) === '->' && second === oldPath) {
    return splitUseLine({
      other: wordOf({ words, position: 3, },),
      placements,
      oldSourceText,
      movedEnd: 'left',
      folderPaths,
      crateRoot,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if (words[0] === 'names-group' && second.startsWith(`${oldPath}/`,)) {
    return namesGroupOfAFolderInsideTheMovedOne({
      words,
      oldPath,
      sourceFolder,
      placements,
      newSourceText,
      folderPaths,
      crateRoot,
      sourceRoot,
      levelTake,
    },);
  }
  if (words[0] === 'names-group' && second === oldPath) {
    /**
     The group the line's folder names, as its path under `src/`.
     */
    const groupPath: string = wordOf({ words, position: 2, },).replace(/^src\//u, '',);
    /**
     The one target the folder takes, whose own path the line is renamed to.
     */
    const each: readonly string[] = targetsOf({ placements, },);
    const only: string | undefined = each.length === 1 ? each[0] : undefined;
    if (only !== undefined) {
      return {
        lines: [[`names-group`, `src/${folderPaths.get(only,) ?? only}`, ...words.slice(2,),].join(' ',),],
        added: [],
      };
    }
    /**
     One line for each target folder whose moved files name the group itself, each with the file that named it.

     A folder that names a group is a finding of its own, so a target folder whose files name the group keeps the
     finding under its own name, and a target folder whose files do not name it carries none.
     */
    const kept: string[] = [];
    const proofs: AddedAllowLine[] = [];
    for (const target of each) {
      const proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } = namesGroupProof({
        placements,
        oldSourceText,
        target,
        groupPath,
        crateRoot,
        sourceRoot,
      },);
      if (proof.usedBy.length === 0) continue;
      const next: string = [`names-group`, `src/${folderPaths.get(target,) ?? target}`, ...words.slice(2,),].join(' ',);
      kept.push(next,);
      proofs.push({
        line: next,
        usedBy: proof.usedBy,
        stoodBefore: proof.stoodBefore,
      },);
    }
    return {
      lines: kept,
      added: proofs,
    };
  }
  if (words[0] === 'names-group' && wordOf({ words, position: 2, },) === oldPath) {
    /**
     The one folder each target folder this move writes stands under, which is a shelf the group folder becomes. A group
     folder whose files land under several shelves becomes each of them, so the line becomes one per shelf.
     */
    const groupShelves: readonly string[] = shelvesOfTheMove({
      placements,
      folderPaths,
    },);
    if (groupShelves.length > 0) {
      /**
       The line's other end, which follows the source root's level as every other folder line does.
       */
      const otherAfter: string = folderAfterTheMove({
        path: wordOf({ words, position: 1, },),
        levelTake,
        sourceRoot,
      },);
      return {
        lines: groupShelves.map(function each(shelf): string {
          return ['names-group', otherAfter, `src/${shelf}`, ...words.slice(3,),].join(' ',);
        },),
        added: [],
      };
    }
  }
  if (words[0] === 'summary-missing' && second === oldPath) {
    /**
     The shelves the group folder becomes, which is one line each: the summary of a shelf that took the group's files owes
     its own link, and a group whose files land under two shelves leaves two summaries.
     */
    const shelves: readonly string[] = shelvesOfTheMove({
      placements,
      folderPaths,
    },);
    if (shelves.length > 0) {
      return {
        lines: shelves.map(function each(shelf): string {
          return ['summary-missing', `src/${shelf}`, ...words.slice(2,),].join(' ',);
        },),
        added: [],
      };
    }
  }
  if (words[0] === 'summary-missing' && words[2] === oldPath) {
    return summaryMissingLines({
      words,
      group: words[1] ?? '',
      placements,
      oldSourceText,
      folderPaths,
      crateRoot,
      sourceRoot,
      groupRecord: group,
      splitIndexes,
      levelTake,
    },);
  }
  if (words[0] === 'group-file' && second === oldPath) {
    /**
     The file the group folder holds, as the line names it.
     */
    const file: string = wordOf({ words, position: 2, },);
    /**
     Where the move sends that file, and nothing when the file is no part of this move.
     */
    const placement: FilePlacement | undefined = placements.find(function isFile(entry): boolean {
      return entry.source === `${sourceFolder}/${file}`;
    },);
    if (placement === undefined || placement.source === placement.target) {
      return {
        lines: [line,],
        added: [],
      };
    }
    return {
      lines: [],
      added: [],
    };
  }
  if (words[0] === 'unused-link' && second.startsWith(`${oldPath}/uses/`,)) {
    /**
     A link the moved folder held and nothing used. The move writes a link only where a target folder's files use its
     entry, so no target folder carries an unused one.
     */
    return {
      lines: [],
      added: [],
    };
  }
  if (words[0] === 'glob' && second.startsWith(`${oldPath}/`,)) {
    const file: string = second.slice(`${oldPath}/`.length,);
    const placement: FilePlacement | undefined = placements.find(function isFile(entry): boolean {
      return lastSegment({ path: entry.source, },) === file;
    },);
    if (placement === undefined) return undefined;
    return {
      lines: [[`glob`, `src/${placement.target}`, ...words.slice(2,),].join(' ',),],
      added: [],
    };
  }
  if ((words[0] === 'uses' || words[0] === 'missing-link') && words[2] === '->' && words.length === 4) {
    /**
     Each end of the line, as the line writes it: a word spelling the moved folder or a folder inside it is an end this
     move carries.
     */
    const left: string = words[1] ?? '';
    const right: string = words[3] ?? '';
    const leftIsInside: boolean = left.startsWith(`${oldPath}/`,);
    const rightIsInside: boolean = right.startsWith(`${oldPath}/`,);
    if (leftIsInside || rightIsInside) {
      /**
       One end names a folder inside the moved one, which this move carries with the folder that holds it, and the other
       stands where it is: the line becomes one for each target folder the nested folder's files take, and the
       reconciliation writes the final pair from the folder graph.
       */
      const movedEnd: 'left' | 'right' = leftIsInside ? 'left' : 'right';
      const nested: string = (leftIsInside ? left : right).slice(oldPath.length + 1,);
      const nestedPlacements: readonly FilePlacement[] = placements.filter(function isInTheNestedFolder(placement): boolean {
        return placement.source.startsWith(`${sourceFolder}/${nested}/`,);
      },);
      const other: string = leftIsInside ? right : left;
      const folder: string = other.replace(/^src\//u, '',);
      /**
       The line each target folder the nested folder's files take needs, the first taking the old line's place and the
       rest reported as added with the pair that proves them.
       */
      const written: string[] = [];
      const added: AddedAllowLine[] = [];
      for (const target of targetsOf({ placements: nestedPlacements, },)) {
        const named: string = `src/${folderPaths.get(target,) ?? target}`;
        const next: string = movedEnd === 'right' ? `${words[0]} ${other} -> ${named}` : `${words[0]} ${named} -> ${other}`;
        const proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } = useProof({
          placements: nestedPlacements,
          oldSourceText,
          folder,
          target,
          movedEnd,
          crateRoot,
          splitIndexes,
          sourceRoot,
        },);
        if (!lineMayStand({ stood: line, next, proof, },)) continue;
        if (written.length === 0) {
          written.push(next,);
          continue;
        }
        written.push(next,);
        added.push({
          line: next,
          usedBy: proof.usedBy,
          stoodBefore: proof.stoodBefore,
        },);
      }
      if (written.length > 0) {
        return {
          lines: written,
          added,
        };
      }
    }
  }
  throw new SourceFolderMoveRefusal(
    anAllowListLineTheMoveCannotWrite({ line, word: oldPath, }),
  );
}

/**
 One fan-out's lines, with the file pair that proves each line beyond the first.

 The first line takes the old line's place, so its finding is answered where it stands: the link or the use it records is the
 one the move wrote. Each line beyond the first is a line the list gains, and the list takes no line for a use the tree did
 not hold: a fan-out whose pair stands only in a test file or under `#[cfg(test)]` proves nothing, and that line is dropped
 rather than written without a pair.

 @param options - the lines the fan-out wrote, and the proof of each in the same order

 @returns the lines the list keeps, and each line beyond the first with its proof

 @example
 ```ts
 const proved = provedAllowLines({ lines, proofs });
 ```
 */
function provedAllowLines({ lines, proofs, }: {
  readonly lines: readonly string[];
  readonly proofs: readonly { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }[];
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } {
  /**
   The line that takes the old line's place, and nothing when the fan-out wrote none.
   */
  const first: string | undefined = lines[0];
  /**
   Each line beyond the first whose pair proves it, with that pair.
   */
  const proved: readonly { readonly line: string; readonly proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }; }[] = lines.slice(1,).flatMap(function one(line, position): readonly { readonly line: string; readonly proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; }; }[] {
    const proof = proofs[position + 1];
    if (proof === undefined || proof.usedBy.length === 0) return [];
    return [{ line, proof, },];
  },);
  return {
    lines: first === undefined ? [] : [first, ...proved.map(function line(one): string {
      return one.line;
    },),],
    added: proved.map(function added(one): AddedAllowLine {
      return {
        line: one.line,
        usedBy: one.proof.usedBy,
        stoodBefore: one.proof.stoodBefore,
      };
    },),
  };
}

/**
 One `uses` line whose endpoint named the moved folder, split into one line per target folder the use reaches.

 @param options - the line, the folder at its other end, the placement, both readings and which end moved

 @returns the lines the use becomes, with each added line's proof

 @example
 ```ts
 const next = splitUseLine({ other, answer, oldSourceText, movedEnd: 'right', sourceRoot });
 ```
 */
function splitUseLine({ other, placements, oldSourceText, movedEnd, folderPaths, crateRoot, splitIndexes, sourceRoot, levelTake, }: {
  readonly other: string;
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedEnd: 'left' | 'right';
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } {
  /**
   The folder at the line's other end, as this crate's sources are keyed.
   */
  const folder: string = other.replace(/^src\//u, '',);
  /**
   The other end's path after the move, which a target folder's own path is compared with: a line whose two ends land in
   one folder tolerates nothing, so the split writes none for it.
   */
  const otherAfter: string = folderAfterTheMove({
    path: other,
    levelTake,
    sourceRoot,
  },);
  /**
   Each target folder the use reaches, with the proof for the line it needs.
   */
  const written: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const target of targetsOf({ placements, },)) {
    /**
     The target folder's own path after the move, which one line of the split names.
     */
    const named: string = `src/${folderPaths.get(target,) ?? target}`;
    if (named === otherAfter) continue;
    const proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } = useProof({
      placements,
      oldSourceText,
      folder,
      target,
      movedEnd,
      crateRoot,
      splitIndexes,
      sourceRoot,
    },);
    if (proof.usedBy.length === 0) continue;
    const next: string = movedEnd === 'right' ? `uses ${other} -> ${named}` : `uses ${named} -> ${other}`;
    if (written.length === 0) {
      written.push(next,);
      continue;
    }
    written.push(next,);
    added.push({
      line: next,
      usedBy: proof.usedBy,
      stoodBefore: proof.stoodBefore,
    },);
  }
  /**
   No target folder's files make the use, so the finding the line records is gone and the line goes with it: a moved
   folder's code that names another folder only in a file the layout rules never read proves nothing.
   */
  if (written.length === 0) return { lines: [], added: [], };
  return {
    lines: written,
    added,
  };
}

/**
 The files that made one folder-to-folder use before the move, and the moved files it named.

 @param options - the placement, the old sources, the folder at the use's other end, the target and which end moved

 @returns the files that use, and the moved file each use named

 @example
 ```ts
 const proof = useProof({ answer, oldSourceText, folder, target, movedEnd: 'right' });
 ```
 */
function useProof({ placements, oldSourceText, folder, target, movedEnd, crateRoot, splitIndexes, sourceRoot, belowOnly = false, }: {
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
  readonly movedEnd: 'left' | 'right';
  readonly crateRoot: string;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly sourceRoot: string;
  readonly belowOnly?: boolean | undefined;
},): { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } {
  /**
   The files that made the use, and the moved files each named.
   */
  const usedBy: string[] = [];
  const stoodBefore: string[] = [];
  /**
   The moved files of this target folder, which are the ones either end of the use can name.
   */
  const movedModules: readonly FilePlacement[] = placements.filter(function landsHere(placement): boolean {
    return placement.targetFolder === target;
  },);
  if (movedEnd === 'right') {
    /**
     The names the moved files carry before the move, each written after `crate::`, with the file that stood there.
     */
    const movedNames: readonly { readonly name: string; readonly stoodAt: string; }[] = [
      ...movedModules.map(function modulePath(placement): { readonly name: string; readonly stoodAt: string; } {
        /**
         The folder chain the file stands behind, which a `mod.rs` is its folder's own module for and every other file
         adds its own segment to.
         */
        const chain: string = modulePathOfFolder({
          path: dirname(placement.source,),
          sourceRoot,
        },).split('/',).join('::',);
        return {
          name: placement.module === 'mod' ? chain : `${chain}::${placement.module}`,
          stoodAt: `src/${placement.source}`,
        };
      },),
      ...splitIndexes.filter(function inThatFolder(split): boolean {
        return split.targetFolder === target;
      },).flatMap(function reexported(split): readonly { readonly name: string; readonly stoodAt: string; }[] {
        return split.reexportedNames.map(function each(name): { readonly name: string; readonly stoodAt: string; } {
          return {
            name: `${modulePathOfFolder({
              path: dirname(split.source,),
              sourceRoot,
            },).split('/',).join('::',)}::${name}`,
            stoodAt: `src/${split.source}`,
          };
        },);
      },),
    ];
    for (const [path, text] of oldSourceText) {
      if (!path.startsWith(`src/${folder}/`,)) continue;
      if (belowOnly && dirname(path,) === `src/${folder}`) continue;
      /**
       The file's text as the layout rules read it, which holds no test file and no item `#[cfg(test)]` gates.
       */
      const read: string = productionTextOf({ text, path, },);
      if (read === '') continue;
      for (const named of movedNames) {
        if (!new RegExp(
          `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: named.name, },)}(?![A-Za-z0-9_])`,
          'u',
        ).test(read,)) continue;
        if (!usedBy.includes(path,)) usedBy.push(path,);
        if (!stoodBefore.includes(named.stoodAt,)) stoodBefore.push(named.stoodAt,);
      }
    }
    return {
      usedBy: usedBy.toSorted(),
      stoodBefore: stoodBefore.toSorted(),
    };
  }
  for (const placement of movedModules) {
    /**
     The moved file's path as the tree held it, and its text as the layout rules read it.
     */
    const standing: string = `src/${placement.source}`;
    const text: string = productionTextOf({
      text: oldSourceText.get(standing,) ?? '',
      path: standing,
    },);
    if (text === '') continue;
    if (!textNamesFolder({
      text,
      folder,
      sourceRoot,
      crateRoot,
    },)) continue;
    usedBy.push(standing,);
    stoodBefore.push(standing,);
  }
  return {
    usedBy: usedBy.toSorted(),
    stoodBefore: stoodBefore.toSorted(),
  };
}

/**
 The files a `names-group` line is written for, and the moved files that named the group.

 A folder names a group when one of its files names the group's own module: a path whose segment under `crate::` and the
 group's path resolves to a module file that stands directly in the group folder, or to the group's index itself. A path
 whose next segment names a folder inside the group names that folder, not the group.

 @param options - the placement, both readings of the sources, the target folder, the group's path and the crate's root

 @returns the files that named the group, and the moved files they stand in

 @example
 ```ts
 const proof = namesGroupProof({ placements, oldSourceText, target: 'the_lock', groupPath: 'invocation', crateRoot });
 ```
 */
function namesGroupProof({ placements, oldSourceText, target, groupPath, crateRoot, sourceRoot, }: {
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly groupPath: string;
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } {
  /**
   The files that named the group, and the moved files they stand in.
   */
  const usedBy: string[] = [];
  const stoodBefore: string[] = [];
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    /**
     The file's path as the tree held it, and the text it held there.
     */
    const standing: string = `src/${placement.source}`;
    const text: string = productionTextOf({
      text: oldSourceText.get(standing,) ?? '',
      path: standing,
    },);
    if (!textNamesFolder({
      text,
      folder: groupPath,
      sourceRoot,
      crateRoot,
    },)) continue;
    usedBy.push(standing,);
    stoodBefore.push(standing,);
  }
  return {
    usedBy: usedBy.toSorted(),
    stoodBefore: stoodBefore.toSorted(),
  };
}

/**
 Whether one text names a folder: the folder's own module, or a module file that stands directly in it.

 The linter reads a use of a module whose file stands in a folder as a use of that folder, and a use of a folder inside it
 as a use of that folder. So a path whose next segment names a folder is no use of the folder above it.

 @param options - the text, the folder's path under `src/` and the crate's root

 @returns whether the text names the folder

 @example
 ```ts
 textNamesFolder({ text: 'use crate::invocation::action::Action;', folder: 'invocation', crateRoot }); // true
 textNamesFolder({ text: 'use crate::invocation::typed_network_command_relay::Relay;', folder: 'invocation', crateRoot }); // false
 ```
 */
function textNamesFolder({ text, folder, sourceRoot, crateRoot, folderPaths = new Map(), }: {
  readonly text: string;
  readonly folder: string;
  readonly sourceRoot: string;
  readonly crateRoot: string;
  readonly folderPaths?: ReadonlyMap<string, string> | undefined;
},): boolean {
  if (folder === '') return false;
  /**
   The folder's path as a `crate::` path writes it: the source root's own level is no part of a module path.
   */
  const prefix: string = `crate::${modulePathOfFolder({
    path: folder,
    sourceRoot,
  },).split('/',).join('::',)}`;
  if (new RegExp(
    `${escapeForRegExp({ text: prefix, },)}(?![A-Za-z0-9_:])`,
    'u',
  ).test(text,)) return true;
  for (const found of text.matchAll(new RegExp(
    `${escapeForRegExp({ text: `${prefix}::`, },)}([A-Za-z_][A-Za-z0-9_]*)`,
    'gu',
  ))) {
    /**
     The path segment that stands under the folder here.
     */
    const name: string | undefined = found[1];
    if (name === undefined) continue;
    if (isFolderInside({
      folder,
      name,
      crateRoot,
      folderPaths,
    },)) continue;
    return true;
  }
  return false;
}

/**
 A folder's path with the source root's own level taken off it, which is how a `crate::` path names it.

 @param options - the folder's path under `src/` and the source root's path under `src/`

 @returns the folder's path as a module path writes it

 @example
 ```ts
 modulePathOfFolder({ path: 'native/invocation', sourceRoot: 'native' }); // 'invocation'
 modulePathOfFolder({ path: 'invocation', sourceRoot: '' }); // 'invocation'
 ```
 */
function modulePathOfFolder({ path, sourceRoot, }: {
  readonly path: string;
  readonly sourceRoot: string;
},): string {
  if (sourceRoot === '') return path;
  /**
   The source root's own path, which a folder under it carries in front of its module path.
   */
  const prefix: string = `${sourceRoot}/`;
  return path.startsWith(prefix,) ? path.slice(prefix.length,) : path;
}

/**
 Whether a folder holds a child folder of one name, in the tree the move meets or the tree it writes.

 A path whose next segment names a folder inside names that folder, not the folder above it. A target folder the move
 writes does not stand on disk while the move is planned, so the target folders' own paths are asked beside the tree.

 @param options - the folder's path under `src/`, the one name, the crate's root and each target folder's path

 @returns whether a folder of that name stands inside the folder, now or after the move

 @example
 ```ts
 isFolderInside({ folder: 'invocation', name: 'typed_network_command_relay', crateRoot, folderPaths }); // true
 ```
 */
function isFolderInside({ folder, name, crateRoot, folderPaths, }: {
  readonly folder: string;
  readonly name: string;
  readonly crateRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
},): boolean {
  /**
   The folder the name spells under the folder, as the tree holds it now.
   */
  const below: string = join(
    crateRoot,
    'src',
    folder,
    name,
  );
  if (existsSync(below,) && statSync(below,).isDirectory()) return true;
  /**
   The path the name stands at under the folder, which a target folder the move writes may give it.
   */
  const afterTheMove: string = `${folder}/${name}`;
  return [...folderPaths.values(),].some(function targetThere(path): boolean {
    return path === afterTheMove;
  },);
}

/**
 The names of the source folders that stand directly inside one folder, which a move of that folder carries no part of.

 A folder's own `uses/` folder holds links and no source, so it names no module and is no folder inside. A folder that
 stands nowhere answers no name, which is what a move of a folder an earlier move already took away reads.

 @param crateRoot - the crate's root
 @param folder - the folder's path under `src/`

 @returns the name of each folder standing directly inside the folder

 @example
 ```ts
 const children = await sourceFoldersInside({ crateRoot, folder: 'invocation' }); // Set { 'typed_network_command_relay' }
 ```
 */
async function sourceFoldersInside({ crateRoot, folder, }: {
  readonly crateRoot: string;
  readonly folder: string;
},): Promise<ReadonlySet<string>> {
  /**
   The name of each folder standing directly inside the folder.
   */
  const names: Set<string> = new Set();
  /**
   The folder itself, which a move reads before its first rename.
   */
  const below: string = join(
    crateRoot,
    'src',
    folder,
  );
  /**
   The folder's own entries, which a folder that stands nowhere answers no name for.
   */
  let entries: readonly Dirent[];
  try {
    entries = await readdir(below, { withFileTypes: true, },);
  }
  catch (error) {
    /**
     A folder that stands nowhere answers no name, which is what a move of a folder an earlier move took away reads.
     */
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return names;
    throw error;
  }
  for (const entry of entries) {
    if (!entry.isDirectory() || entry.name === 'uses') continue;
    names.add(entry.name,);
  }
  return names;
}

/**
 The lines one `summary-missing` line becomes: one line for each entry the group's summary now owes a link to.

 A group's summary links each entry a folder inside the group uses. A folder the move splits into several target folders
 is used through each target folder that a folder inside the group names, and the entry of a target folder is the outermost
 group above it, or the folder itself outside every group. So the old line becomes one line per entry, each proved by the
 file that used the moved folder and the moved file it named, and no line stands for an entry the group's folders do not
 use.

 @param options - the line, its words, the group and the moved folder, the placement, both readings of the sources, the
 target folders' paths, the crate's root, the source root and the group record

 @returns the lines it becomes, each with the file pair that proves the use stood before the move

 @example
 ```ts
 const next = summaryMissingLines({ words, group: 'src/invocation', sourceFolder: 'command', placements, oldSourceText, folderPaths, crateRoot, sourceRoot: '', groupRecord: group, splitIndexes });
 ```
 */
function summaryMissingLines({ words, group, placements, oldSourceText, folderPaths, crateRoot, sourceRoot, groupRecord, splitIndexes, levelTake, }: {
  readonly words: readonly string[];
  readonly group: string;
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly groupRecord: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly levelTake: boolean;
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } {
  /**
   The group's path under `src/`, whose folders inside it make the uses a summary records.
   */
  const groupFolder: string = group.replace(/^src\//u, '',);
  /**
   Every group folder the move's target folders may stand under, each as a path under `src/`.
   */
  const groups: readonly string[] = groupPathsOf({
    group: groupRecord,
    sourceRoot,
    levelTake,
  },);
  /**
   The proof of each entry the summary owes a link to, keyed by the entry's path under `src/`.
   */
  const proofs: Map<string, { readonly usedBy: string[]; readonly stoodBefore: string[]; }> = new Map();
  for (const target of targetsOf({ placements, },)) {
    /**
     The files that use a module of this target folder, and the moved files they named.
     */
    const proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } = useProof({
      placements,
      oldSourceText,
      folder: groupFolder,
      target,
      movedEnd: 'right',
      crateRoot,
      splitIndexes,
      sourceRoot,
      belowOnly: true,
    },);
    if (proof.usedBy.length === 0) continue;
    /**
     The entry the target folder belongs to after the move.
     */
    const entry: string = entryOf({
      path: folderPaths.get(target,) ?? target,
      groups,
    },);
    /**
     The proof this entry already holds, or an empty one.
     */
    const known: { readonly usedBy: string[]; readonly stoodBefore: string[]; } = proofs.get(entry,) ?? {
      usedBy: [],
      stoodBefore: [],
    };
    for (const path of proof.usedBy) if (!known.usedBy.includes(path,)) known.usedBy.push(path,);
    for (const path of proof.stoodBefore) if (!known.stoodBefore.includes(path,)) known.stoodBefore.push(path,);
    proofs.set(entry, known,);
  }
  /**
   One line for each entry, in code unit order of its path.
   */
  const written: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const [entry, proof] of [...proofs,].toSorted(function byPath(left, right): number {
    return left[0] < right[0] ? -1 : 1;
  },)) {
    /**
     The line the entry's finding takes.
     */
    const next: string = [`summary-missing`, words[1], `src/${entry}`, ...words.slice(3,),].join(' ',);
    written.push(next,);
    added.push({
      line: next,
      usedBy: proof.usedBy,
      stoodBefore: proof.stoodBefore,
    },);
  }
  return {
    lines: written,
    added,
  };
}

/**
 Every group folder the target tree holds, each as a path under `src/`.

 A group is a folder whose index is a `mod.rs` and that holds a source folder. The target tree's shelves of more than one
 folder are groups, and a lifted library's own folder holds the library's target folders, so it is one too. A folded
 library's folder stands under a shelf that is already a group.

 @param options - the group record and the source root

 @returns each group folder's path under `src/`

 @example
 ```ts
 groupPathsOf({ group, sourceRoot: '' }); // ['the_background_commit_helper', ...]
 ```
 */
function groupPathsOf({ group, sourceRoot, levelTake, }: {
  readonly group: TheGroupOfEachTargetFolder;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): readonly string[] {
  /**
   Each group folder's path under `src/`.
   */
  const paths: string[] = [];
  /**
   The path one shelf or library folder stands at beside the target folders the move writes, which a level take lifts
   with every other entry of the source root.
   */
  function pathOf(name: string): string {
    return levelTake ? name : underSourceRoot({
      sourceFolder: sourceRoot,
      path: name,
    },);
  }
  for (const [name, shelf] of group.shelves) {
    if (shelf.kind === 'group') paths.push(pathOf(name,),);
  }
  for (const library of group.libraries.values()) {
    if (library.holds_target_folders && library.stands === 'lifted') paths.push(pathOf(library.spelled_as,),);
  }
  return paths;
}

/**
 The entry a folder belongs to: the outermost group above it, or the folder itself outside every group.

 @param options - the folder's path under `src/` and every group folder's path under `src/`

 @returns the entry's path under `src/`

 @example
 ```ts
 entryOf({ path: 'reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save', groups }); // 'reading_what_a_commit_would_save'
 ```
 */
function entryOf({ path, groups, }: {
  readonly path: string;
  readonly groups: readonly string[];
},): string {
  /**
   The groups the folder stands in or is, the outermost first.
   */
  const above: readonly string[] = groups.filter(function holds(group): boolean {
    return path === group || path.startsWith(`${group}/`,);
  },).toSorted(function shortestFirst(left, right): number {
    return left.split('/',).length - right.split('/',).length;
  },);
  return above[0] ?? path;
}

/**
 Whether one target folder's moved files use a folder, read from the text they take there.

 @param options - the placement, the rewritten sources, the target folder, the folder's path under `src/` and the crate's
 root

 @returns whether a file of the target folder names the folder

 @example
 ```ts
 targetUsesFolder({ placements, newSourceText, target: 'the_lock', folder: 'health/doctor_zfs_route', crateRoot, folderPaths });
 ```
 */
function targetUsesFolder({ placements, newSourceText, target, folder, crateRoot, folderPaths, sourceRoot, }: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly folder: string;
  readonly crateRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
},): boolean {
  return placements.some(function landsHereAndNames(placement): boolean {
    if (placement.targetFolder !== target) return false;
    /**
     The placement's own path as the tree holds it, which decides whether the file is one only tests compile.
     */
    const standing: string = `src/${placement.source}`;
    return textNamesFolder({
      text: productionTextOf({
        text: newSourceText.get(standing,) ?? '',
        path: standing,
      },),
      folder,
      sourceRoot,
      crateRoot,
      folderPaths,
    },);
  },);
}

/**
 The published-name list's new text, with each key whose folder the move renamed rewritten in place.

 @param options - the crate's root, the old folder's name and the placement

 @returns the file's path, its new text, its line count and the number of keys the move renamed

 @example
 ```ts
 const list = await planItemList({ crateRoot, oldFolder, answer });
 ```
 */
async function planItemList({ crateRoot, oldFolder, placements, sourceRoot, newPathOf, levelTake, oldModulePath, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly sourceRoot: string;
  readonly newPathOf: ReadonlyMap<string, string>;
  readonly levelTake: boolean;
  readonly oldModulePath?: string | undefined;
},): Promise<{ readonly path: string; readonly text: string; readonly lines: number; readonly renamed: number; }> {
  /**
   The list's path before the move, and after it: the level take renames the folder the list stands in with every other
   entry of the source root.
   */
  const before: string = join(
    crateRoot,
    'src',
    sourceRoot,
    'source_guard',
    'items_nameable_from_outside_release.txt',
  );
  const path: string = join(
    crateRoot,
    newPathOf.get(relative(
      crateRoot,
      before,
    ),) ?? (levelTake
      ? withoutLevel({
        path: relative(
          crateRoot,
          before,
        ),
        sourceRoot,
      },)
      : relative(
        crateRoot,
        before,
      )),
  );
  const text: string = await readFile(
    before,
    'utf8',
  );
  /**
   The lines, each rewritten where its key names a moved module.
   */
  const lines: readonly string[] = text.split('\n',);
  let renamed = 0;
  const next: readonly string[] = lines.map(function rewritten(line): string {
    /**
     A move of some files rewrites a name the folder's whole crate path publishes, which is what this crate's list writes:
     the folder stands under a shelf, so its own name is no first segment of the path.
     */
    if (oldModulePath !== undefined) {
      let after: string = line;
      for (const placement of placements) {
        if (placement.source === placement.target) continue;
        after = after.replaceAll(
          `${oldModulePath}::${placement.module}`,
          `${modulePathOf({ placement, },)}`,
        );
      }
      if (after !== line) renamed += 1;
      return after;
    }
    /**
     The line's first word, which is the module path that publishes the name.
     */
    const first: string = line.split(' ',)[0] ?? '';
    /**
     The module path's segments, the first of which is the folder the move renames.
     */
    const segments: readonly string[] = first.split('::',);
    if (segments[0] !== oldFolder) return line;
    for (let at = 1; at < segments.length; at += 1) {
      /**
       The file module this segment names, and nothing when the segment names a folder.
       */
      const placement: FilePlacement | undefined = placements.find(function isModule(entry): boolean {
        return entry.module === segments[at];
      },);
      if (placement === undefined) continue;
      renamed += 1;
      /**
       The name's module path after the move: the target folder's own segments, the file's new module name, and the
       segments below the file's module the name carries, such as a type a constant belongs to.
       */
      const path: string = [
        placement.modulePath,
        placement.targetModule,
        ...segments.slice(at + 1,),
      ].filter(function isSegment(segment): boolean {
        return segment !== '';
      },).join('::',);
      return `${path}${line.slice(first.length,)}`;
    }
    return line;
  },);
  /**
   The list's own text, whose comment lines name source paths the level take rewrites with every other line.
   */
  const written: string = levelTake
    ? manifestText({
      text: next.join('\n',),
      sourceRoot,
    },)
    : next.join('\n',);
  return {
    path: relative(
      crateRoot,
      path,
    ),
    text: written,
    lines: next.length - 1,
    renamed,
  };
}

/**
 The planning data's own text with each item row renamed for a module this move renames, and nothing when no key changes.

 The data keys one row of a single item `<module>::<item>`, and a move that carries a module's file to another name leaves
 that key naming a module the tree no longer holds: the next folder's reading refuses such a row by name. A row is a
 decision about where one item goes, so it is renamed rather than deleted.

 @param options - the move's options, which name the data file, and the files the move places

 @returns the data's text with every row of a renamed module renamed, and nothing when it holds none

 @example
 ```ts
 const rows = await rewrittenItemRows({ options, placements });
 ```
 */
async function rewrittenItemRows({ options, placements, }: {
  readonly options: MoveOptions;
  readonly placements: readonly FilePlacement[];
},): Promise<string | undefined> {
  /**
   The data file's text before the move.
   */
  const before: string = await readFile(
    options.dataPath,
    'utf8',
  );
  let next: string = before;
  for (const placement of placements) {
    if (placement.module === placement.targetModule) continue;
    /**
     Each key of the module's own items, whose `"` in front of it is what keeps a target folder's own name untouched.
     */
    next = next.replaceAll(
      `"${placement.module}::`,
      `"${placement.targetModule}::`,
    );
  }
  return next === before ? undefined : next;
}

/**
 Each target folder's index, with the file list the move writes there and the order both readings give.

 The moved index keeps its hand-written top doc. Its list is written only where it names a file the target folder does not
 hold, leaves one out, or lists a file before a file it uses; the order written is then the dependency order the top-doc
 rule reads, and the block's own order is reported beside it.

 An index the folder's own index was split into is written whole where its target folder holds no index, so its own top doc
 and its own list stand. Where the target folder already holds one, that index keeps its top doc, its `mod` lines and its
 `use` items, and gains the carried items after them and the carried list entries in the dependency order of every file the
 folder holds after the move.

 @param options - the crate's root, the placement, the blocks, the rewritten sources, the indexes a split answered, the
 group file and the planning data, whose folder table names a child folder that already stands at its own target

 @returns each folder's report, the index text the move writes, each one-folder index merged into a standing index, and the
 paragraph of each index the move retires without carrying a line of it

 @example
 ```ts
 const indexes = await planIndexes({ crateRoot, placements, blocks, newSourceText, splitIndexes });
 ```
 */
async function planIndexes({
  crateRoot,
  placements,
  blocks,
  newSourceText,
  splitIndexes,
  group,
  data,
  rewrittenTexts,
  leaving,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly rewrittenTexts: ReadonlyMap<string, string>;
  readonly leaving?: TheFilesLeaving | undefined;
},): Promise<{
  readonly reports: readonly IndexReport[];
  readonly texts: ReadonlyMap<string, string>;
  readonly merged: readonly SplitIndexPlacement[];
}> {
  /**
   The files a `#[cfg(test)]` declaration mounts, which the layout rules read as no module of the folder they stand in.
   */
  const testOnly: ReadonlySet<string> = testOnlyNamesOf({ texts: newSourceText, },);
  const texts: Map<string, string> = new Map();
  /**
   Each target folder's report, and the text the move writes for its index.
   */
  const reports: IndexReport[] = [];
  /**
   Each one-folder index this move merged into an index that already stood, which the page of replaced top docs keeps the
   paragraph of.
   */
  const merged: SplitIndexPlacement[] = [];
  if (leaving !== undefined && !leaving.theFolderGoes) {
    const indexes = await theIndexesOfTheFilesLeaving({
      crateRoot,
      placements,
      blocks,
      newSourceText,
      group,
      rewrittenTexts,
      leaving,
      testOnly,
    },);
    return {
      reports: indexes.reports,
      texts: indexes.texts,
      merged: [],
    };
  }
  for (const target of targetsOf({ placements, },)) {
    /**
     Every index this move lands in the target folder, which is one index for a folder of one target and can be two when
     the move's walk reads a folder inside the moved one, as a parent folder and its child folder are.
     */
    const indexesHere: readonly FilePlacement[] = placements.filter(function isIndex(placement): boolean {
      return placement.targetFolder === target && placement.target.endsWith('/mod.rs',);
    },);
    if (indexesHere.length === 0) continue;
    /**
     The index the folder's index is read from: the one whose source folder is the target folder's own, and otherwise the
     shallowest, so the order the walk found them in decides nothing.
     */
    const indexMoved: FilePlacement = [...indexesHere,].toSorted(function baseFirst(left, right): number {
      /**
       Whether each index's source folder is the target folder's own name.
       */
      const leftIsTheFolder: boolean = lastSegment({ path: dirname(left.source,), },) === target;
      const rightIsTheFolder: boolean = lastSegment({ path: dirname(right.source,), },) === target;
      if (leftIsTheFolder !== rightIsTheFolder) return leftIsTheFolder ? -1 : 1;
      return left.source.length - right.source.length;
    },)[0] ?? indexesHere[0] as FilePlacement;
    /**
     Every other index the move lands here, whose `mod` lines and `use` items the folder's index carries after its own.
     */
    const otherIndexes: readonly FilePlacement[] = indexesHere.filter(function isAnother(placement): boolean {
      return placement !== indexMoved;
    },);
    /**
     The files of the target folder, each with the module it declares after the move.
     */
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target,
      testOnly,
    },);
    const block: TargetBlock | undefined = blocks.get(target,);
    const blockOrder: readonly string[] = block === undefined ? [] : block.files.map(function nameOf(row): string {
      return row.name;
    },);
    const path: string = `src/${indexMoved.target}`;
    /**
     The index the target folder already holds, read before anything moves: an earlier move's index, or an index the tree
     held before any move. A file that already stands at its own target holds itself, and no merge is made of it.
     */
    const standing: string | null = indexMoved.source === indexMoved.target
      ? null
      : await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },);
    if (standing !== null || otherIndexes.length > 0) {
      /**
       The index the folder's top doc and list are read from: the index that already stands, and otherwise the base
       index's own text, which one move of a parent folder and a child folder writes for the first time.
       */
      const base: string = standing ?? await readFile(
        join(
          crateRoot,
          'src',
          indexMoved.source,
        ),
        'utf8',
      );
      /**
       Every index this merge replaces, read as one index for the one target folder it lands in: an index that already
       stands is replaced by the merge, and an index this move carries is replaced by the folder's one index.
       */
      const replacing: readonly FilePlacement[] = standing === null ? otherIndexes : [indexMoved, ...otherIndexes,];
      const carried: SplitIndexPlacement[] = [];
      for (const each of replacing) {
        const split: ReturnType<typeof splitIndex> = splitIndex({
          file: {
            path: each.source,
            module: each.module,
            text: await readFile(
              join(
                crateRoot,
                'src',
                each.source,
              ),
              'utf8',
            ),
            sidecar: false,
            testTarget: false,
            declaredBy: [],
          },
          placements,
          group,
          data,
        },);
        if ('refusals' in split) throw new SourceFolderMoveRefusal(split.refusals.join('\n',),);
        /**
         This folder's own index for the target folder, and nothing when the splitting module placed none there.
         */
        const one: SplitIndexPlacement | undefined = split.indexes.find(function isHere(here): boolean {
          return here.targetFolder === target;
        },);
        /**
         An index whose every line belongs to a folder of the target folder itself contributes no line here: the folder's
         own index is the target's, and a group folder's index is merged into it with nothing added.
         */
        if (one === undefined) continue;
        carried.push(one,);
      }
      /**
       The names this move writes into the folder, which a list entry the base index already holds names too.
       */
      const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
        return file.name;
      },),);
      /**
       The files the base index lists that still stand beside it, which the merged list names too.
       */
      const beside: readonly TargetFolderFile[] = await filesStandingBeside({
        crateRoot,
        folderPath: dirname(path,),
        listed: indexListOf({ text: base, },),
        writing,
      },);
      /**
       The list the merged index holds: the dependency order of every file the folder holds after the move, whichever
       folder's move wrote it.
       */
      const writtenOrder: readonly string[] = dependencyOrder({ files: [
        ...files,
        ...beside,
      ], },);
      /**
       The entry lines the base index already carries, and the ones every index this merge replaces carries.
       */
      const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: base, },);
      const carriedEntries: ReadonlyMap<string, readonly string[]> = new Map(carried.flatMap(function entries(one): readonly (readonly [string, readonly string[]])[] {
        return [...docEntriesOf({ text: one.text, },),];
      },),);
      const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
        const held: readonly string[] | undefined = own.get(name,)
          ?? carriedEntries.get(name,);
        if (held !== undefined) return held;
        return [entryLine({
          name,
          sentence: sentenceOfBlock({ block, name, },),
        },),];
      },);
      /**
       The index the move writes: the standing index's top doc and list, with this folder's `mod` lines and `use` items
       after its own.
       */
      texts.set(
        path,
        mergedIndex({
          standing: indexWithEntries({
            text: base,
            entries,
          },),
          carried: carried.flatMap(function lines(one): readonly string[] {
            return carriedLinesOf({ text: one.text, },);
          },),
        },),
      );
      reports.push({
        path,
        blockOrder,
        writtenOrder,
        wroteList: true,
        jobSentence: block?.jobSentence,
        usesRow: block?.usesRow,
      },);
      merged.push(...carried,);
      continue;
    }
    const writtenOrder: readonly string[] = dependencyOrder({ files, },);
    /**
     The moved index's text as the move rewrote it: its own path rewrites stand there, and a text read from disk would
     write the folder the index left in front of every path the rewrite already answered.
     */
    const text: string = newSourceText.get(`src/${indexMoved.source}`,)
      ?? await readFile(
        join(
          crateRoot,
          'src',
          indexMoved.source,
        ),
        'utf8',
      );
    const listed: readonly string[] = indexListOf({ text, },);
    const wrong: boolean = listed.length !== writtenOrder.length
      || writtenOrder.some(function outOfOrder(name, position): boolean {
        return listed[position] !== name;
      },);
    const report: IndexReport = {
      path,
      blockOrder,
      writtenOrder,
      wroteList: wrong,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    };
    reports.push(report,);
    if (!wrong) continue;
    texts.set(
      path,
      indexWithList({
        text,
        order: writtenOrder,
        block,
      },),
    );
  }
  for (const split of splitIndexes) {
    /**
     The new index's path under the crate's root, and the block the target tree's page gives its folder.
     */
    const path: string = `src/${split.target}`;
    /**
     The block the target tree's page gives this folder, and the sentence and `uses/` row a report prints.
     */
    const block = blocks.get(split.targetFolder,);
    /**
     The file the target folder already holds for its index, and nothing when the folder holds none.
     */
    const standing = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    /**
     The files of the target folder after the move, each with the module it declares then.
     */
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target: split.targetFolder,
      testOnly,
    },);
    /**
     The names this move writes into the folder, which a list entry it already holds names too.
     */
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
    /**
     The files the standing index lists that still stand beside it, which the list of a merged index must name too.
     */
    const beside: readonly TargetFolderFile[] = standing === null
      ? []
      : await filesStandingBeside({
        crateRoot,
        folderPath: dirname(path,),
        listed: indexListOf({ text: standing, },),
        writing,
      },);
    /**
     The entry lines the standing index already carries, and the ones the split carries, each keyed by its file.
     */
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing ?? '', },);
    /**
     The entry lines the new index's own text carries, keyed by the file each names.
     */
    const carried: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: split.text, },);
    /**
     The list the written index holds: the dependency order of every file the folder holds after the move.
     */
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
    /**
     The entry each file's own list line, which an entry the standing index already carries keeps as it stands.
     */
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      /**
       The entry the standing index or the split already carries for this file.
       */
      const held: readonly string[] | undefined = own.get(name,)
        ?? carried.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({ block, name, },),
      },),];
    },);
    /**
     The index the move writes: the splitting module's own text where the folder holds no index, and the standing index
     with the carried items after its own and the list of every file where it holds one.
     */
    const written: string = standing === null
      ? split.text
      : mergedIndex({
        standing: indexWithEntries({
          text: standing,
          entries,
        },),
        carried: split.carried,
      },);
    texts.set(
      path,
      written,
    );
    reports.push({
      path,
      blockOrder: namesOfBlock({ block, },),
      writtenOrder,
      wroteList: standing !== null,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    },);
  }
  /**
   Each child folder that lands inside a target folder this move writes an index for, declared in that index.

   A child folder's `mod` line is dropped from the index it left, because a folder that leaves the crate root for a shelf
   is declared by the shelf's index or by the crate root. A child folder that stays inside its parent lands in the parent's
   own target folder, which is the one folder that declares it, and no other line declares it anywhere.
   */
  for (const [path, text] of texts) {
    /**
     The target folder's own path under the crate's root, which a child folder's own index stands inside.
     */
    const folder: string = dirname(path,).replace(/^src\//u, '',);
    for (const child of placements) {
      if (!child.target.endsWith('/mod.rs',) || child.target === path) continue;
      /**
       The child folder's own path, which stands inside this target folder.
       */
      const inside: string = dirname(child.target,);
      if (dirname(inside,) !== folder) continue;
      /**
       The name the folder is declared by, which its own last segment gives.
       */
      const name: string = lastSegment({ path: inside, },);
      if (new RegExp(`\\bmod ${name};`, 'u',).test(text,)) continue;
      texts.set(
        path,
        `${text.endsWith('\n',) ? text : `${text}\n`}\npub mod ${name};\n`,
      );
    }
  }
  return {
    reports,
    texts,
    merged,
  };
}

/**
 The two indexes a move of some files rewrites: the folder they leave, which keeps standing, and each target folder they
 land in.

 A folder that keeps some of its files keeps its own index, and no sentence of its top doc is replaced: the move takes the
 `mod` lines, the `pub use` items and the list entries of the modules that leave, and every other line stays as it stands.
 The folder a module lands in gains that module's `mod` line and its `pub use` items, and its list is written in the
 dependency order of every file it holds. A target folder the tree did not hold gets its index as a folder's first move
 writes one, its top doc being the sentence the group file gives the folder.

 @param options - the crate's root, the placements of the folder, the target tree's blocks, the rewritten sources, the
 group file, the texts the move already rewrote and the files that leave

 @returns one report for each index the move writes, and each index's new text

 @throws SourceFolderMoveRefusal when a target folder receives no `mod` line, or is a folder no record gives a sentence for

 @example
 ```ts
 await theIndexesOfTheFilesLeaving({ crateRoot, placements, blocks, newSourceText, group, rewrittenTexts, leaving, testOnly });
 ```
 */
async function theIndexesOfTheFilesLeaving({ crateRoot, placements, blocks, newSourceText, group, rewrittenTexts, leaving, testOnly, }: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly group: TheGroupOfEachTargetFolder;
  readonly rewrittenTexts: ReadonlyMap<string, string>;
  readonly leaving: TheFilesLeaving;
  readonly testOnly: ReadonlySet<string>;
},): Promise<{
  readonly reports: readonly IndexReport[];
  readonly texts: ReadonlyMap<string, string>;
}> {
  /**
   The placements of the files that leave, and of the files the folder keeps.
   */
  const leavingPlacements: readonly FilePlacement[] = placements.filter(function leaves(placement): boolean {
    return leaving.sources.includes(placement.source,);
  },);
  /**
   The old index's path and the text it holds after this move's rewrites, or nothing when the folder holds no index.
   */
  const oldIndexPath: string = `src/${leaving.folder}/mod.rs`;
  const oldText: string | null = await textOrNothing({ path: join(
    crateRoot,
    oldIndexPath,
  ), },);
  if (oldText === null) return {
    reports: [],
    texts: new Map(),
  };
  const oldNext: string = rewrittenTexts.get(oldIndexPath,)
    ?? oldText;
  /**
   The old index, read into the items and the list entries it holds.
   */
  const parsed = parseOldIndex({ text: oldNext, },);
  /**
   The placement of each module that leaves, keyed by the module's name, which the carried lines are read by.
   */
  const leavingModules: ReadonlyMap<string, DeclaredModulePlacement> = new Map(leavingPlacements.map(function pair(placement): [string, DeclaredModulePlacement] {
    return [
      placement.module,
      {
        targetFolder: placement.targetFolder,
        targetModule: placement.targetModule,
      },
    ];
  },),);
  /**
   The `mod` lines and the `pub use` items of the modules that leave, each already renamed for its target folder.
   */
  const carried = carriedItemsOf({
    parsed,
    placements: leavingModules,
  },);
  const reports: IndexReport[] = [];
  const texts: Map<string, string> = new Map();
  for (const target of [...new Set(leavingPlacements.map(function folderOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted()) {
    /**
     A file of the folder that lands here, whose own folder is the target folder this index stands in.
     */
    const indexPlacement: FilePlacement | undefined = leavingPlacements.find(function landsHere(placement): boolean {
      return placement.targetFolder === target;
    },);
    if (indexPlacement === undefined) continue;
    const path: string = `src/${dirname(indexPlacement.target,)}/mod.rs`;
    const block: TargetBlock | undefined = blocks.get(target,);
    const files: readonly TargetFolderFile[] = filesOfTargetFolder({
      placements,
      newSourceText,
      target,
      testOnly,
    },);
    const writing: ReadonlySet<string> = new Set(files.map(function nameOf(file): string {
      return file.name;
    },),);
    const standing: string | null = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (standing === null) {
      /**
       The folder's own index, as a folder's first move writes one: the group file's sentence, the linter's marker, the
       entries of the files that land here, and the `mod` lines and `pub use` items they carry.
       */
      const split = oneIndexPerTargetFolder({
        text: oldNext,
        folder: leaving.folder,
        placements: leavingModules,
        preambles: preamblesOf({
          placements: leavingPlacements,
          group,
        },),
      },);
      const reported: string | undefined = split.reportedTargetFolders.find(function isHere(report): boolean {
        return report.targetFolder === target;
      },)?.message;
      if (reported !== undefined) throw new SourceFolderMoveRefusal(reported,);
      const one = split.indexes.find(function isHere(index): boolean {
        return index.targetFolder === target;
      },);
      if (one === undefined) {
        throw new SourceFolderMoveRefusal(
          `the file ${indexPlacement.source} lands in the target folder '${target}', and the index read from '${leaving.folder}/mod.rs' placed no line there`,
        );
      }
      texts.set(path, one.text,);
      reports.push({
        path,
        blockOrder: namesOfBlock({ block, },),
        writtenOrder: dependencyOrder({ files, },),
        wroteList: true,
        jobSentence: block?.jobSentence,
        usesRow: block?.usesRow,
      },);
      continue;
    }
    /**
     The files the standing index lists that still stand beside it, whose order the top-doc rule reads.
     */
    const beside: readonly TargetFolderFile[] = await filesStandingBeside({
      crateRoot,
      folderPath: dirname(path,),
      listed: indexListOf({ text: standing, },),
      writing,
    },);
    const writtenOrder: readonly string[] = dependencyOrder({ files: [
      ...files,
      ...beside,
    ], },);
    const own: ReadonlyMap<string, readonly string[]> = docEntriesOf({ text: standing, },);
    const entries: readonly (readonly string[])[] = writtenOrder.map(function entry(name): readonly string[] {
      const held: readonly string[] | undefined = own.get(name,);
      if (held !== undefined) return held;
      return [entryLine({
        name,
        sentence: sentenceOfBlock({
          block,
          name,
        },),
      },),];
    },);
    texts.set(
      path,
      mergedIndex({
        standing: indexWithEntries({
          text: standing,
          entries,
        },),
        carried: [
          ...carried.mods,
          ...carried.uses,
        ].filter(function landsHere(item): boolean {
          return item.targetFolder === target;
        },).toSorted(function inTheBodyOrder(left, right): number {
          return left.order - right.order;
        },).flatMap(function linesOf(item): readonly string[] {
          return item.lines;
        },),
      },),
    );
    reports.push({
      path,
      blockOrder: namesOfBlock({ block, },),
      writtenOrder,
      wroteList: true,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    },);
  }
  /**
   The lines the old folder's index loses: the `mod` line of each module that leaves with the comment lines above it, its
   `pub use` items, and its list entry, which the list is written again without.
   */
  const lost: Set<number> = new Set();
  for (const item of parsed.items) {
    const whole: string = item.kind === 'use' ? item.lines.join('\n',) : item.declaration;
    const named: boolean = item.kind === 'mod'
      ? leaving.modules.includes(item.name,)
      : leaving.modules.some(function namesIt(module): boolean {
        return whole.includes(`${module}::`,);
      },);
    if (!named) continue;
    const first: number = item.line - item.block.length;
    const last: number = item.kind === 'use' ? item.line + item.lines.length - 1 : item.line;
    for (let at = first; at <= last; at += 1) lost.add(at,);
  }
  const kept: readonly string[] = oldNext.split('\n',).filter(function stays(_line, position): boolean {
    return !lost.has(position + 1,);
  },);
  const entries: readonly (readonly string[])[] = parsed.entries
    .filter(function notLeaving(entry): boolean {
      return entry.file === undefined || !leaving.sources.includes(`${leaving.folder}/${entry.file}`,);
    },)
    .map(function linesOf(entry): readonly string[] {
      return entry.lines;
    },);
  texts.set(
    oldIndexPath,
    indexWithEntries({
      text: kept.join('\n',),
      entries,
    },),
  );
  return {
    reports,
    texts,
  };
}

/**
 Every file one `#[cfg(test)]` declaration mounts, keyed by the folder the mounting file stands in and the file's name.

 A sidecar a production file mounts under `#[cfg(test)]` is no module of the folder: the layout rules read production
 code only, so the module tree holds no such file and an index that lists it names a file the rule does not read.

 @param options - every source file's text after the move, keyed by the path it stood at

 @returns each mounted file's `folder/name`, the folder being the mounting file's own folder before the move

 @example
 ```ts
 testOnlyNamesOf({ texts }); // Set { 'src/native/source_folder/odd_guest_tests.rs' }
 ```
 */
function testOnlyNamesOf({ texts, }: {
  readonly texts: ReadonlyMap<string, string>;
},): ReadonlySet<string> {
  /**
   Each file a test-only declaration mounts.
   */
  const names: Set<string> = new Set();
  for (const [path, text] of texts) {
    if (!path.endsWith('.rs',) || isATestFile({ path, },)) continue;
    /**
     The file's lines, which the gate and the declaration stand in.
     */
    const lines: readonly string[] = text.split('\n',);
    for (let at = 0; at < lines.length; at += 1) {
      if (lineOf({ lines, position: at, },).trim() !== '#[cfg(test)]') continue;
      /**
       The file the gate mounts, by its `#[path]` value or by the module name a `mod` line gives.
       */
      let mounted = '';
      for (let next = at + 1; next < lines.length && next <= at + 3; next += 1) {
        /**
         The line under the gate, without the spaces in front of it.
         */
        const line: string = lineOf({ lines, position: next, },).trim();
        /**
         The `#[path]` value the gate writes, which is the file's own name relative to the mounting file.
         */
        const pathAttribute: string | undefined = /^#\[path = "([^"]+)"\]$/u.exec(line,)?.[1];
        if (pathAttribute !== undefined) {
          mounted = pathAttribute.split('/',).at(-1,) ?? '';
          continue;
        }
        /**
         The module a `mod` line declares, which is its own file beside the mounting file.
         */
        const module: string | undefined = /^(?:pub(?:\([^)]*\))?\s+)?mod ([a-z0-9_]+);$/u.exec(line,)?.[1];
        if (module !== undefined) {
          if (mounted === '') mounted = `${module}.rs`;
          break;
        }
        if (!line.startsWith('#[',)) break;
      }
      if (mounted !== '') names.add(`${dirname(path,)}/${mounted}`,);
    }
  }
  return names;
}

/**
 The files one target folder holds after the move, each with the module it declares then.

 A test file is no entry of an index's list, so the folder's own controls stand out of the order the list reads.

 @param options - the placements this move writes, the rewritten sources and the target folder's name

 @returns each file's name, module and rewritten text, in the order the walk placed them

 @example
 ```ts
 filesOfTargetFolder({ placements, newSourceText, target: 'the_lock' });
 ```
 */
function filesOfTargetFolder({
  placements,
  newSourceText,
  target,
  testOnly,
}: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly testOnly: ReadonlySet<string>;
},): readonly TargetFolderFile[] {
  /**
   Each file of the folder this move writes, and no index and no file the layout rules read as no module of the folder: a
   file only tests compile, and a sidecar another file mounts under `#[cfg(test)]`.
   */
  const here: readonly FilePlacement[] = placements.filter(function landsHere(placement): boolean {
    if (placement.targetFolder !== target) return false;
    if (placement.target.endsWith('/mod.rs',)) return false;
    if (placement.targetModule.endsWith('_tests',) || placement.targetModule.endsWith('_test',)) return false;
    return !testOnly.has(`src/${dirname(placement.source,)}/${lastSegment({ path: placement.target, },)}`,);
  },);
  return here.map(function one(placement): TargetFolderFile {
    return {
      name: lastSegment({ path: placement.target, },),
      module: placement.targetModule,
      text: newSourceText.get(`src/${placement.source}`,) ?? '',
    };
  },);
}

/**
 The files an index standing at a target folder lists that still stand beside it.

 An index the move finds already standing belongs to the folder's earlier moves, and its list names files this move does
 not write: their own text is what tells the merged list the order the top-doc rule reads.

 @param options - the crate's root, the folder's path under the crate's root, the names the index lists and the names this
 move writes

 @returns each file that stands there, with the module it declares

 @example
 ```ts
 await filesStandingBeside({ crateRoot, folderPath: 'src/the_lock', listed, writing });
 ```
 */
async function filesStandingBeside({
  crateRoot,
  folderPath,
  listed,
  writing,
}: {
  readonly crateRoot: string;
  readonly folderPath: string;
  readonly listed: readonly string[];
  readonly writing: ReadonlySet<string>;
},): Promise<readonly TargetFolderFile[]> {
  /**
   The names this move does not write, each read beside the standing index.
   */
  const names: readonly string[] = listed.filter(function notWritten(name): boolean {
    return !writing.has(name,);
  },);
  /**
   Each file's text, and nothing for a name the folder no longer holds.
   */
  const texts: readonly (string | null)[] = await Promise.all(names.map(function readOne(name): Promise<string | null> {
    return textOrNothing({ path: join(
      crateRoot,
      folderPath,
      name,
    ), },);
  },),);
  /**
   Each file that stands there, with the module it declares.
   */
  const files: TargetFolderFile[] = [];
  for (const [at, name,] of names.entries()) {
    /**
     The file's own text, and nothing when the folder no longer holds it.
     */
    const text = texts[at];
    if (text === null || text === undefined) continue;
    files.push({
      name,
      module: stripRustExtension({ name, },),
      text,
    },);
  }
  return files;
}

/**
 The names one target tree block lists, in the order it lists them, and none when the page gives the folder no block.

 @param block - the folder's block, and nothing when the page holds none

 @returns each file name the block lists

 @example
 ```ts
 namesOfBlock({ block }); // ['alpha.rs', 'beta.rs']
 ```
 */
function namesOfBlock({ block, }: {
  readonly block?: TargetBlock | undefined;
},): readonly string[] {
  if (block === undefined) return [];
  return block.files.map(function nameOf(row): string {
    return row.name;
  },);
}

/**
 The sentence the target tree's block gives one file, and empty when no block gives it one.

 @param block - the folder's block, and nothing when the page holds none

 @param name - the file's name

 @returns the block's sentence for the file

 @example
 ```ts
 sentenceOfBlock({ block, name: 'alpha.rs' }); // 'The alpha module of the fixture.'
 ```
 */
function sentenceOfBlock({ block, name, }: {
  readonly block?: TargetBlock | undefined;
  readonly name: string;
},): string {
  if (block === undefined) return '';
  return block.files.find(function named(row): boolean {
    return row.name === name;
  },)?.sentence ?? '';
}

/**
 One text without the newlines it ends with.

 @param text - the text to cut

 @returns the text up to its last line that holds a character, and empty when it holds none

 @example
 ```ts
 withoutTrailingNewlines({ text: 'a\n\n' }); // 'a'
 ```
 */
function withoutTrailingNewlines({ text, }: {
  readonly text: string;
},): string {
  /**
   The position after the text's last character that is no newline.
   */
  let end: number = text.length;
  while (end > 0 && (text[end - 1] === '\n' || text[end - 1] === '\r')) end -= 1;
  return text.slice(0, end,);
}

/**
 One file's name without `.rs`, which is the module it declares.

 @param name - the file's name

 @returns the name without the extension, and the name as it stands when it ends otherwise

 @example
 ```ts
 stripRustExtension({ name: 'alpha.rs' }); // 'alpha'
 ```
 */
function stripRustExtension({ name, }: {
  readonly name: string;
},): string {
  return name.endsWith('.rs',) ? name.slice(0, -'.rs'.length) : name;
}

/**
 One index standing at a target folder with the items a split carried into that folder after its own.

 The standing index keeps every line it holds, its top doc and its list included; the carried `mod` lines and `use` items
 follow its body, each group of lines apart from the next.

 @param options - the standing index's text and the lines the split carried

 @returns the merged index's whole text

 @example
 ```ts
 mergedIndex({ standing, carried: ['pub mod alpha;'] });
 ```
 */
function mergedIndex({ standing, carried, }: {
  readonly standing: string;
  readonly carried: readonly string[];
},): string {
  if (carried.length === 0) return standing;
  /**
   The standing index's text without the newlines it ends with, which the carried lines follow after one blank line.
   */
  const head: string = withoutTrailingNewlines({ text: standing, },);
  return `${head}\n\n${carried.join('\n',)}\n`;
}

/**
 The crate root's own text with a level this move creates declared, when the level is one the root declares.

 A move of some files leaves the folder they stood in standing, so the root keeps every declaration it holds. A target
 folder the tree did not hold is a level nothing declares yet, and the crate root is where a folder of the source root and
 a module file beside it are declared: the shelf's own index declares a folder under a shelf, which this never touches.

 @param options - the crate root's rewritten text, the placements and the group file

 @returns the text with each new level's declaration added, or the text it was given when nothing new lands there

 @example
 ```ts
 crateRootDeclaring({ text, placements, group });
 ```
 */
function crateRootDeclaring({ text, placements, group, }: {
  readonly text: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  const lines: readonly string[] = text.split('\n',);
  /**
   Each level this move declares, in the order the placements name them.
   */
  const declarations: string[] = [];
  const declared: Set<string> = new Set();
  for (const placement of placements) {
    /**
     The name the crate root declares for this placement: the shelf's own folder, the target folder, or the module file
     that lands beside the root itself.
     */
    const name: string = placement.shelf ?? (placement.targetFolder === '' ? placement.targetModule : placement.targetFolder);
    if (name === '' || declared.has(name,)) continue;
    declared.add(name,);
    if (lines.some(function already(line): boolean {
      return line.trim() === `pub mod ${name};`;
    },)) continue;
    const sentence: string | undefined = levelSentence({
      placement,
      name,
      group,
    },);
    if (sentence !== undefined) {
      for (const part of docLinesOf({ sentence, },)) declarations.push(`/// ${part}`,);
    }
    declarations.push(`pub mod ${name};`,);
  }
  if (declarations.length === 0) return text;
  return [...lines, ...declarations,].join('\n',);
}

/**
 The rewrites a line naming an item the old index re-exported needs, when the item's module leaves the folder.

 A file of the folder names an item the folder's index re-exports as `crate::<folder>::<item>`, and the item's own module
 carries the `pub use` item into its target folder: the name the folder re-exported now stands in that folder.

 @param options - the crate's root, the old folder's name, the files that leave and the placements of the folder

 @returns each old name with the path that now carries it

 @example
 ```ts
 await reexportsOfTheFilesLeaving({ crateRoot, oldFolder: 'lock', leaving, placements });
 ```
 */
async function reexportsOfTheFilesLeaving({ crateRoot, oldFolder, leaving, placements, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly leaving: TheFilesLeaving;
  readonly placements: readonly FilePlacement[];
},): Promise<readonly PathRewrite[]> {
  const text: string | null = await textOrNothing({ path: join(
    crateRoot,
    'src',
    leaving.folder,
    'mod.rs',
  ), },);
  if (text === null) return [];
  /**
   Each name the old index re-exports of a module that leaves, with the module that carries it.
   */
  const reexports: PathRewrite[] = [];
  for (const item of parseOldIndex({ text, },).items) {
    if (item.kind !== 'use') continue;
    const whole: string = item.lines.join('\n',);
    for (const module of leaving.modules) {
      if (!whole.includes(`${module}::`,)) continue;
      const placement: FilePlacement | undefined = placements.find(function isThis(one): boolean {
        return one.module === module && one.source !== one.target;
      },);
      if (placement === undefined) continue;
      for (const named of reexportedNamesOf({
        lines: item.lines,
        module: item.module,
      },)) {
        reexports.push({
          from: `${oldFolder}::${named}`,
          to: `${modulePathOf({ placement, },)}::${named}`,
        },);
      }
    }
  }
  return reexports.toSorted(function longestFirst(left, right): number {
    return right.from.length - left.from.length;
  },);
}

/**
 The crate root's own text, with the moved folder's declaration given to the shelf it stands under.

 A folder that leaves the crate root for a shelf stops being a folder the root declares: the shelf is declared there
 instead, with its own sentence, and the folder's line moves into the shelf's own index. A folder that lands directly in
 the source root keeps its own declaration, under the name its target folder has.

 @param options - the crate root's rewritten text, the old folder's name, the placements and the group file

 @returns the text with the declaration replaced, or the text it was given when it declares no such folder

 @example
 ```ts
 crateRootText({ text, oldFolder: 'policy', placements, group });
 ```
 */
function crateRootText({ text, oldFolder, placements, group, }: {
  readonly text: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  const lines: readonly string[] = text.split('\n',);
  /**
   The line that declares the moved folder, whatever visibility it takes: the root declares most of its folders `pub`,
   and one folder of its own commands `pub(crate)`, whose declaration a search for `pub mod` alone never finds.
   */
  const declaration: RegExp = new RegExp(
    `^(?:pub(?:\\([^)]*\\))?\\s+)?mod ${escapeForRegExp({ text: oldFolder, },)};$`,
    'u',
  );
  const at: number = lines.findIndex(function isDeclaration(line): boolean {
    return declaration.test(line.trim(),);
  },);
  if (at < 0) return text;
  /**
   The first line of the doc comment, and of the attributes, that stand above the declaration and go with it: an
   attribute left above another item gates that item instead.
   */
  let start: number = at;
  while (start > 0) {
    const above: string = (lines[start - 1] ?? '').trimStart();
    if (!above.startsWith('///',) && !above.startsWith('#[',)) break;
    start -= 1;
  }
  /**
   The attributes the old declaration carried, which the new one carries too: a folder the root gates with `#[cfg(test)]`
   is test-only code wherever its files land, and a declaration left ungated compiles its test-only modules into the
   release build, where the items they hold stand nowhere.
   */
  const carried: readonly string[] = lines.slice(
    start,
    at,
  ).filter(function isAnAttribute(line): boolean {
    return line.trimStart().startsWith('#[',);
  },);
  /**
   Each level the root declares in the folder's place: a shelf, or the folder itself when it lands in the source root.
   */
  const declarations: string[] = [];
  const declared: Set<string> = new Set();
  for (const placement of placements) {
    const name: string = placement.shelf ?? placement.targetFolder;
    if (declared.has(name,)) continue;
    declared.add(name,);
    if (lines.some(function already(line): boolean {
      return line.trim() === `pub mod ${name};`;
    },)) continue;
    const sentence: string | undefined = levelSentence({
      placement,
      name,
      group,
    },);
    if (sentence !== undefined) {
      for (const part of docLinesOf({ sentence, },)) declarations.push(`/// ${part}`,);
    }
    declarations.push(...carried, `pub mod ${name};`,);
  }
  return [...lines.slice(
    0,
    start,
  ), ...declarations, ...lines.slice(at + 1,),].join('\n',);
}

/**
 The characters one `///` line may carry between its marker and its end, so the whole line stays under 120.

 The marker is `/// `, three slashes and the space the doc form needs, so the text a line carries is 116 characters.
 */
const DOC_LINE_TEXT_LIMIT = 116;

/**
 One long sentence as the `///` lines the crate root writes it on, each break at a comma or a colon.

 The repository's markdown rule wants a long doc line broken at a prose break, and a shelf's purpose is one sentence of
 125 to 335 characters from the group file: written as one `///` line it is a line the rule reports, and written as
 several lines it is the shape every other doc line of the crate has.

 @param options - the sentence, and the characters a line may carry between its marker and its end

 @returns the sentence's parts, each short enough for one `///` line

 @example
 ```ts
 docLinesOf({ sentence: 'The folders of the commit, which read what a commit holds, and which write it.' });
 ```
 */
function docLinesOf({ sentence, limit = DOC_LINE_TEXT_LIMIT, }: {
  readonly sentence: string;
  readonly limit?: number | undefined;
},): readonly string[] {
  /**
   The sentence's clauses, each ending at the comma or the colon that closed it.
   */
  const parts: readonly string[] = sentence.split(/(?<=[,:])\s+/u,).filter(function isPart(part): boolean {
    return part !== '';
  },);
  /**
   The lines written so far, and the line being filled.
   */
  const lines: string[] = [];
  let line = '';
  for (const part of parts) {
    /**
     The line with this clause added, which stays one line while it fits.
     */
    const joined: string = line === '' ? part : `${line} ${part}`;
    if (joined.length <= limit) {
      line = joined;
      continue;
    }
    if (line !== '') lines.push(line,);
    /**
     The clause as it still has to be written, which a clause longer than one line is broken at its spaces.
     */
    let rest: string = part;
    while (rest.length > limit) {
      /**
       The position of the last space that still leaves a line short enough, and -1 when the clause holds none.
       */
      const at: number = rest.lastIndexOf(' ', limit,);
      if (at <= 0) break;
      lines.push(rest.slice(
        0,
        at,
      ),);
      rest = rest.slice(at + 1,);
    }
    line = rest;
  }
  if (line !== '') lines.push(line,);
  return lines;
}

/**
 The one sentence the crate root gives a level it declares.

 @param options - a placement, the level's name and the group file

 @returns the level's own sentence, or nothing when no file gives it one

 @example
 ```ts
 levelSentence({ placement, name: 'a_group', group });
 ```
 */
function levelSentence({ placement, name, group, }: {
  readonly placement: FilePlacement;
  readonly name: string;
  readonly group: TheGroupOfEachTargetFolder;
},): string | undefined {
  const shelf: string | undefined = group.shelves.get(name,)?.purpose;
  if (shelf !== undefined) return shelf;
  const library = group.libraries.get(placement.crate,);
  if (library !== undefined && library.spelled_as === name) {
    return `The folders of the library '${name}', which the split lifts later.`;
  }
  return undefined;
}

/**
 The index file of each shelf this move creates or adds a child to, with its child lines in the group file's order.

 A group's `mod.rs` holds only its top doc, comments and `mod x;` lines, so the move writes the child lines and leaves
 every other line of an existing file as it stands. The top doc of a file the move creates is the shelf's own one-sentence
 purpose.

 @param options - the crate's root, the placements, the group file and the texts the move already rewrote

 @returns each shelf index's path under the crate's root, with its new text, where the text changes

 @example
 ```ts
 await shelfTexts({ crateRoot, placements, group, texts });
 ```
 */
async function shelfTexts({ crateRoot, placements, group, texts, }: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly texts: ReadonlyMap<string, string>;
},): Promise<ReadonlyMap<string, string>> {
  /**
   The child folders each shelf gains, by the shelf's name.
   */
  const children: Map<string, Set<string>> = new Map();
  for (const placement of placements) {
    const shelf: string | undefined = placement.shelf;
    if (shelf === undefined) continue;
    const known: Set<string> = children.get(shelf,) ?? new Set();
    known.add(placement.targetFolder,);
    children.set(shelf, known,);
  }
  /**
   Each shelf index's path and its new text.
   */
  const written: Map<string, string> = new Map();
  for (const [shelf, folders] of children) {
    /**
     The first placement of the shelf, whose target path gives the shelf's own folder.
     */
    const placement: FilePlacement | undefined = placements.find(function thatShelf(entry): boolean {
      return entry.shelf === shelf;
    },);
    if (placement === undefined) continue;
    /**
     The shelf's own folder, which is the module path of the folder under it with that folder's segment taken away.
     */
    const segments: readonly string[] = placement.modulePath.split('::',);
    const path: string = `src/${segments.slice(0, -1,).join('/',)}/mod.rs`;
    /**
     The file as the move already rewrote it, or as it stands, or nothing when the shelf has no file yet.
     */
    const before: string | undefined = texts.get(path,)
      ?? await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },) ?? undefined;
    const next: string = shelfIndexText({
      before,
      shelf,
      folders,
      group,
    },);
    if (next !== before) written.set(path, next,);
  }
  return written;
}

/**
 One shelf index's text, with its child lines in the order the group file's `children` gives.

 @param options - the text the file holds or nothing, the shelf's name, the child folders it gains and the group file

 @returns the file's text

 @example
 ```ts
 shelfIndexText({ before: undefined, shelf: 'a_group', folders: new Set(['a_folder']), group });
 ```
 */
function shelfIndexText({ before, shelf, folders, group, }: {
  readonly before: string | undefined;
  readonly shelf: string;
  readonly folders: ReadonlySet<string>;
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The order the shelf's own row gives its children.
   */
  const order: readonly string[] = group.shelves.get(shelf,)?.children ?? [];
  /**
   The child folders the index already declares, read from its own `pub mod` lines.

   A second move into one shelf must keep the children an earlier move wrote: the shelf's index is the one place the
   crate's module tree learns that a child folder is a module, so an index rewritten with only this move's children
   leaves every earlier child declared by no `mod` line and outside the module tree.
   */
  const standing: readonly string[] = before === undefined
    ? []
    : before.split('\n',).flatMap(function declared(line): readonly string[] {
      const name: string | undefined = /^\s*pub mod ([a-z0-9_]+);$/u.exec(line,)?.[1];
      return name === undefined ? [] : [name,];
    },);
  /**
   The child lines, in the group file's order, and in code unit order after it for a child the file does not name.
   */
  const sorted: readonly string[] = [...new Set([...standing, ...folders,],),].toSorted(function inTheFilesOrder(left, right): number {
    const leftAt: number = order.indexOf(left,);
    const rightAt: number = order.indexOf(right,);
    if (leftAt === -1 && rightAt === -1) return left < right ? -1 : 1;
    if (leftAt === -1) return 1;
    if (rightAt === -1) return -1;
    return leftAt - rightAt;
  },);
  const declarations: readonly string[] = sorted.map(function one(folder): string {
    return `pub mod ${folder};`;
  },);
  if (before === undefined) {
    /**
     The one-sentence doc a file the move creates opens with: the shelf's purpose, or a library folder's own sentence.
     */
    const purpose: string | undefined = group.shelves.get(shelf,)?.purpose
      ?? `The folders of the library '${shelf}', which the split lifts later.`;
    return [`//! ${purpose}`, '', ...declarations, '',].join('\n',);
  }
  /**
   The file as it stands, with the declarations placed where its first one stood and everything else kept.
   */
  const lines: string[] = [];
  let placed = false;
  for (const line of before.split('\n',)) {
    if (/^\s*pub mod [a-z0-9_]+;$/u.test(line,)) {
      if (!placed) {
        lines.push(...declarations,);
        placed = true;
      }
      continue;
    }
    lines.push(line,);
  }
  if (!placed) lines.push(...declarations,);
  return lines.join('\n',);
}

/**
 The file names one index's top doc lists, in the order it lists them.

 @param text - the index's text

 @returns each listed file name, in the doc's order

 @example
 ```ts
 indexListOf({ text }); // ['underlay_entry_read.rs', 'underlay_entry_verdict.rs']
 ```
 */
function indexListOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names, each read from a `//! - \`name\`` line of the top doc, which is the run of `//!` lines the file opens
   with. Every other line of the file ends the doc, and no line of a doc but a list entry names a file in backticks
   after a dash.
   */
  const names: string[] = [];
  for (const line of text.split('\n',)) {
    if (!line.startsWith('//!',)) break;
    const name: string | undefined = /^\/\/! - `([^`]+)`/u.exec(line.trim(),)?.[1];
    if (name !== undefined) names.push(name,);
  }
  return names;
}

/**
 The files of one folder in the order the top-doc rule reads: each file after the files it uses.

 @param files - each file's name, module and rewritten text

 @returns the names, ordered so a file comes after every file of the folder it uses

 @example
 ```ts
 dependencyOrder({ files }); // ['underlay_entry_read.rs', 'underlay_entry_verdict.rs']
 ```
 */
export function dependencyOrder({ files, }: {
  readonly files: readonly { readonly name: string; readonly module: string; readonly text: string; }[];
},): readonly string[] {
  /**
   The modules each file uses of the folder.
   */
  const uses: ReadonlyMap<string, ReadonlySet<string>> = new Map(files.map(function usedModules(file): [string, ReadonlySet<string>] {
    /**
     The modules a module of this folder names in its text, through `crate::<folder>::` or `super::`.
     */
    const named: Set<string> = new Set();
    for (const found of file.text.matchAll(/(?<![A-Za-z0-9_])(?:super::([a-z_][a-z0-9_]*)|crate((?:::[a-z0-9_]+)+))/gu,)) {
      /**
       The sibling a `super::` path names, which is always a module of the file's own folder.
       */
      const sibling: string | undefined = found[1];
      if (sibling !== undefined) named.add(sibling,);
      /**
       Every segment of a `crate::` path: the folder's own module is the segment that names a file of the folder, and a
       path under a shelf spells it `crate::<shelf>::<folder>::<sibling>::<item>`, so the name of the sibling is not the
       path's last segment. A segment that names no module of the folder decides nothing.
       */
      for (const segment of (found[2] ?? '').split('::',)) if (segment !== '') named.add(segment,);
    }
    named.delete(file.module,);
    return [file.module, named,];
  },),);
  /**
   The files whose uses are already listed, which are written first.
   */
  const written: string[] = [];
  /**
   The modules still to write, in code unit order so two runs write one order.
   */
  const left: readonly string[] = files.map(function moduleOf(file): string {
    return file.module;
  },).toSorted();
  while (left.some(function remains(module): boolean {
    return !written.includes(module,);
  },)) {
    const ready: string | undefined = left.find(function usesOnlyWritten(module): boolean {
      if (written.includes(module,)) return false;
      const used: ReadonlySet<string> = uses.get(module,) ?? new Set();
      return [...used,].every(function already(usedModule): boolean {
        return written.includes(usedModule,)
          || !uses.has(usedModule,);
      },);
    },);
    if (ready === undefined) {
      written.push(...left.filter(function remains(module): boolean {
        return !written.includes(module,);
      },),);
      break;
    }
    written.push(ready,);
  }
  return written.map(function nameOf(module): string {
    return files.find(function isModule(file): boolean {
      return file.module === module;
    },)?.name ?? '';
  },).filter(function named(name): boolean {
    return name !== '';
  },);
}

/**
 One sentence the block cut short, made a sentence of: its trailing cut and its punctuation replaced by one period.

 @param text - the sentence as the target tree's block carries it, which stops at about a hundred characters

 @returns the sentence with one period at its end, or nothing when the block carried none

 @example
 ```ts
 sentenceOf({ text: 'The first module of the fixture.' }); // 'The first module of the fixture.'
 ```
 */
function sentenceOf({ text, }: {
  readonly text: string;
},): string {
  const trimmed: string = text.trim().replace(/[.\s,;:]+$/u, '',);
  return trimmed === '' ? '' : `${trimmed}.`;
}

/**
 One index's text with its file list replaced by the order the move wrote.

 @param options - the index's text, the order it wrote and the block that carries each file's sentence

 @returns the text with the list rewritten

 @example
 ```ts
 const text = indexWithList({ text, order, block });
 ```
 */
function indexWithList({ text, order, block, }: {
  readonly text: string;
  readonly order: readonly string[];
  readonly block: TargetBlock | undefined;
},): string {
  return indexWithEntries({
    text,
    entries: order.map(function entry(name): readonly string[] {
      return [entryLine({
        name,
        sentence: block?.files.find(function named(row): boolean {
          return row.name === name;
        },)?.sentence ?? '',
      },),];
    },),
  },);
}

/**
 One list entry's line, with the sentence the target tree's block gives its file and none where the block gives none.

 @param options - the file's name and the block's sentence

 @returns the entry's line

 @example
 ```ts
 entryLine({ name: 'alpha.rs', sentence: 'The alpha module.' }); // '//! - `alpha.rs`: The alpha module.'
 ```
 */
function entryLine({ name, sentence, }: {
  readonly name: string;
  readonly sentence: string;
},): string {
  return `//! - \`${name}\`${sentence === '' ? '' : `: ${sentenceOf({ text: sentence, },)}`}`;
}

/**
 One index's doc list, with each entry's own lines kept and its name beside them.

 An entry is one `//! - \`name\`` line and every indented `//!` line under it, which is what a standing index's own list
 holds and what a split's new index carries.

 @param options - the index's whole text

 @returns each entry's lines, keyed by the file name between its backticks

 @example
 ```ts
 docEntriesOf({ text }); // Map { 'alpha.rs' => ['//! - `alpha.rs`: the alpha module.'] }
 ```
 */
function docEntriesOf({ text, }: {
  readonly text: string;
},): ReadonlyMap<string, readonly string[]> {
  /**
   Each entry's own lines, keyed by the file it names.
   */
  const entries: Map<string, readonly string[]> = new Map();
  /**
   The lines of the entry being read, and the name it gives.
   */
  let current: string[] = [];
  /**
   The name the entry being read gives, and the empty text while no entry stands open.
   */
  let name = '';
  for (const line of text.split('\n',)) {
    /**
     The file name this line gives as a list entry, and empty when the line is no entry.
     */
    const head: string = entryNameIn({ line, },);
    if (head !== '') {
      if (name !== '') entries.set(name, current,);
      current = [line,];
      name = head;
      continue;
    }
    if (!line.startsWith('//!',)) break;
    if (name === '') continue;
    if (isAnIndentedDocLine({ line, },)) current.push(line,);
  }
  if (name !== '') entries.set(name, current,);
  return entries;
}

/**
 The file name one line gives as a list entry of an index's top doc, and empty when the line is no entry.

 A list entry is `//! - \`<name>\``, which is what the top-doc rule reads.

 @param line - one line of an index

 @returns the name between the line's backticks, and empty when the line is no entry

 @example
 ```ts
 entryNameIn({ line: '//! - `alpha.rs`: the alpha module.' }); // 'alpha.rs'
 ```
 */
function entryNameIn({ line, }: {
  readonly line: string;
},): string {
  /**
   The line's own text, without the spaces around it.
   */
  const trimmed: string = line.trim();
  /**
   The words a list entry opens with.
   */
  const opening = '//! - `';
  if (!trimmed.startsWith(opening,)) return '';
  /**
   The position the entry's name starts at.
   */
  const start: number = opening.length;
  /**
   The position of the backtick that closes the name, and -1 when the line holds none.
   */
  const close: number = trimmed.indexOf('`', start,);
  if (close < 0) return '';
  return trimmed.slice(
    start,
    close,
  );
}

/**
 Whether one line of a top doc belongs to the entry above it, which is a `//!` line indented under it.

 @param line - one line of an index

 @returns whether the line is indented under the entry above it

 @example
 ```ts
 isAnIndentedDocLine({ line: '//!   the alpha module.' }); // true
 ```
 */
function isAnIndentedDocLine({ line, }: {
  readonly line: string;
},): boolean {
  /**
   The position of the first character that is neither a space nor the doc's `//!`.
   */
  let at: number = 4;
  while (at < line.length && line[at] === ' ') at += 1;
  return at < line.length && at >= 6;
}

/**
 One index's text with its file list replaced by the entries the move wrote.

 @param options - the index's text and each entry's own lines, in the order the list is read

 @returns the text with the list rewritten

 @example
 ```ts
 const text = indexWithEntries({ text, entries: [['//! - `alpha.rs`: the alpha module.']] });
 ```
 */
function indexWithEntries({ text, entries, }: {
  readonly text: string;
  readonly entries: readonly (readonly string[])[];
},): string {
  const lines: readonly string[] = text.split('\n',);
  const marker: number = lines.findIndex(function isMarker(line): boolean {
    return line.includes('Files in this folder,',);
  },);
  if (marker < 0) {
    return [
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      ...entries.flatMap(function linesOfEntry(entry): readonly string[] {
        return entry;
      },),
      '',
      ...lines,
    ].join('\n',);
  }
  /**
   The marker's own last line, which the list follows.
   */
  let end: number = marker;
  while (end + 1 < lines.length
    && !lineOf({ lines, position: end, },).includes('each using only files listed before it:',)
    && lineOf({ lines, position: end + 1, },).trim().startsWith('//!',)) end += 1;
  /**
   The first list entry after the marker, and the first line after the list.
   */
  let after: number = end + 1;
  while (after < lines.length && (lineOf({ lines, position: after, },).trim() === '//!' || lineOf({ lines, position: after, },).trim() === '//')) after += 1;
  while (after < lines.length && /^\/\/! - `/u.test(lineOf({ lines, position: after, },).trim(),)) {
    after += 1;
    while (after < lines.length && /^\/\/! {3,}\S/u.test(lineOf({ lines, position: after, },),)) after += 1;
  }
  return [
    ...lines.slice(
      0,
      end + 1,
    ),
    '//!',
    ...entries.flatMap(function linesOfEntry(entry): readonly string[] {
      return entry;
    },),
    ...lines.slice(after,),
  ].join('\n',);
}

/**
 One step of a move that a stop must undo, recorded as the step is made.
 */
type UndoStep =
  | {
    /** A file the move renamed, which a stop renames back. */
    readonly kind: 'rename';
    /** The path the file stood at. */
    readonly from: string;
    /** The path the file stands at now. */
    readonly to: string;
  }
  | {
    /** A file's text the move wrote, which a stop writes back. */
    readonly kind: 'write';
    /** The path the move wrote. */
    readonly path: string;
    /** The text the path held before the write, or nothing when the move created it. */
    readonly before: string | null;
  }
  | {
    /** A `uses/` link the move made under a new name, which a stop recreates under the old one. */
    readonly kind: 'link';
    /** The path the link stood at. */
    readonly from: string;
    /** The path the link stands at now. */
    readonly to: string;
    /** The folder the link pointed at before the move. */
    readonly target: string;
  }
  | {
    /** A folder the move made, which a stop removes when it holds nothing. */
    readonly kind: 'folder-made';
    /** The folder's path under the crate's root. */
    readonly path: string;
  }
  | {
    /** A folder the move emptied and removed, which a stop makes again. */
    readonly kind: 'folder-removed';
    /** The folder's path under the crate's root. */
    readonly path: string;
  }
  | {
    /** A `uses/` link the move wrote where no link stood, which a stop removes. */
    readonly kind: 'link-made';
    /** The link's path under the crate's root. */
    readonly path: string;
  }
  | {
    /** A `uses/` link the move removed, which a stop writes again with the target it held. */
    readonly kind: 'link-removed';
    /** The link's path under the crate's root. */
    readonly path: string;
    /** The target the link held, as the link itself spells it. */
    readonly target: string;
  };

/**
 What a stop put back.
 */
export interface UndoAnswer {
  /** Every path the stop put back, in the order it put them back. */
  readonly paths: readonly string[];
  /** What Git answered for the index, or nothing when nothing was staged. */
  readonly index: string | undefined;
}

/**
 Every write one move makes, recorded in the order it makes them, so a stop puts back exactly those paths.

 The record is the move's own, never Git's: a path the move wrote is put back to the bytes it read before the write, and
 every path the move writes was proved to hold no uncommitted change before the first write, so those bytes are the
 starting commit's. Git is asked only for the index, which a refused stage can leave holding paths.
 */
class UndoLog {
  /**
   The steps the move made, in the order it made them.
   */
  readonly #steps: UndoStep[] = [];

  /**
   Records a rename the move made.

   @param step - the file's old path and its new one
   */
  public rename({ from, to, }: { readonly from: string; readonly to: string; },): void {
    this.#steps.push({
      kind: 'rename',
      from,
      to,
    },);
  }

  /**
   Records a text the move wrote, with what the path held before.

   @param step - the path and the text it held, or nothing when the move created it
   */
  public write({ path, before, }: { readonly path: string; readonly before: string | null; },): void {
    this.#steps.push({
      kind: 'write',
      path,
      before,
    },);
  }

  /**
   Records a link the move made under a new name.

   @param step - the link's old path, its new one and the folder it pointed at
   */
  public link({ from, to, target, }: { readonly from: string; readonly to: string; readonly target: string; },): void {
    this.#steps.push({
      kind: 'link',
      from,
      to,
      target,
    },);
  }

  /**
   Records a folder the move made.

   @param path - the folder's path under the crate's root
   */
  public folderMade({ path, }: { readonly path: string; },): void {
    this.#steps.push({
      kind: 'folder-made',
      path,
    },);
  }

  /**
   Records a folder the move emptied and removed.

   @param path - the folder's path under the crate's root
   */
  public folderRemoved({ path, }: { readonly path: string; },): void {
    this.#steps.push({
      kind: 'folder-removed',
      path,
    },);
  }

  /**
   Records a `uses/` link the move wrote where no link stood.

   @param path - the link's path under the crate's root
   */
  public linkMade({ path, }: { readonly path: string; },): void {
    this.#steps.push({
      kind: 'link-made',
      path,
    },);
  }

  /**
   Records a `uses/` link the move removed, with the target it held.

   @param step - the link's path under the crate's root and the target the link spelled
   */
  public linkRemoved({ path, target, }: { readonly path: string; readonly target: string; },): void {
    this.#steps.push({
      kind: 'link-removed',
      path,
      target,
    },);
  }

  /**
   Puts back every path the move wrote, in the reverse of the order it wrote them, and unstages what Git holds.

   @param options - the crate's root, the move's options, the commit the move started from and every path it wrote

   @returns every path the stop put back, and what Git answered for the index

   @example
 ```ts
 const putBack = await undo.undoAll({ crateRoot, options, startCommit, written });
 ```
   */
  public async undoAll({ crateRoot, options, startCommit, written, }: {
    readonly crateRoot: string;
    readonly options: MoveOptions;
    readonly startCommit: string;
    readonly written: readonly string[];
  },): Promise<UndoAnswer> {
    /**
     The paths the stop put back, in the order it put them back.
     */
    const paths: string[] = [];
    for (const step of [...this.#steps,].reverse()) {
      if (step.kind === 'write') {
        if (step.before === null) await unlink(join(
          crateRoot,
          step.path,
        ),).catch(function gone(): void {
          return undefined;
        },);
        else await writeFile(
          join(
            crateRoot,
            step.path,
          ),
          step.before,
        );
        paths.push(step.path,);
        continue;
      }
      if (step.kind === 'rename') {
        await rename(
          join(
            crateRoot,
            step.to,
          ),
          join(
            crateRoot,
            step.from,
          ),
        );
        paths.push(step.from,);
        continue;
      }
      if (step.kind === 'link') {
        await unlink(join(
          crateRoot,
          step.to,
        ),).catch(function gone(): void {
          return undefined;
        },);
        /**
         The old path, which a link that became two links has already put back once.
         */
        await unlink(join(
          crateRoot,
          step.from,
        ),).catch(function gone(): void {
          return undefined;
        },);
        await mkdir(
          dirname(join(
            crateRoot,
            step.from,
          ),),
          { recursive: true, },
        );
        await symlink(
          step.target,
          join(
            crateRoot,
            step.from,
          ),
          'dir',
        );
        paths.push(step.from,);
        continue;
      }
      if (step.kind === 'folder-made') {
        await rmdir(join(
          crateRoot,
          step.path,
        ),).catch(function stillHolds(): void {
          return undefined;
        },);
        continue;
      }
      if (step.kind === 'link-made') {
        await unlink(join(
          crateRoot,
          step.path,
        ),).catch(function gone(): void {
          return undefined;
        },);
        paths.push(step.path,);
        continue;
      }
      if (step.kind === 'link-removed') {
        await mkdir(
          dirname(join(
            crateRoot,
            step.path,
          ),),
          { recursive: true, },
        );
        await symlink(
          step.target,
          join(
            crateRoot,
            step.path,
          ),
          'dir',
        );
        paths.push(step.path,);
        continue;
      }
      await mkdir(
        join(
          crateRoot,
          step.path,
        ),
        { recursive: true, },
      );
    }
    return {
      paths,
      index: await unstagePaths({
        options,
        startCommit,
        written,
      },),
    };
  }
}

/**
 Every path one plan writes, under the crate's root, in the order the move touches them.

 @param options - the plan

 @returns both ends of each rename, each rewritten text, and the two lists

 @example
 ```ts
 everyWrittenPath({ plan });
 ```
 */
function everyWrittenPath({ plan, }: {
  readonly plan: WritePlan;
},): readonly string[] {
  return [
    ...plan.moved.map(function newEnd(moved): string {
      return moved.to;
    },),
    ...plan.moved.map(function oldEnd(moved): string {
      return moved.from;
    },),
    ...plan.texts.keys(),
    ...plan.removed,
    ...plan.linksMade.map(function pathOf(made): string {
      return made.path;
    },),
    ...plan.removedLinks,
    ...plan.allowList === undefined ? [] : [plan.allowList.path,],
    ...plan.itemList === undefined ? [] : [plan.itemList.path,],
  ];
}

/**
 Refuses a move whose paths hold an uncommitted change, naming every path Git reports, before the first write.

 @param options - the move's options, every path the move writes and the commit it starts from

 @throws SourceFolderMoveRefusal when Git reports a change in one of those paths, or when Git cannot report

 @example
 ```ts
 await refuseUncommittedPaths({ options, paths, startCommit });
 ```
 */
async function refuseUncommittedPaths({ options, paths, startCommit, }: {
  readonly options: MoveOptions;
  readonly paths: readonly string[];
  readonly startCommit: string;
}): Promise<void> {
  /**
   The repository's own path for each path the move writes.
   */
  const named: readonly string[] = paths.map(function asRepositoryPath(path): string {
    return repositoryPath({
      crateRoot: options.crateRoot,
      repositoryRoot: options.repositoryRoot,
      path,
    },);
  },);
  const status: string = await git({
    options,
    args: ['status', '--porcelain', '--untracked-files=all', '--', ...named,],
  },);
  if (status === '') return;
  throw new SourceFolderMoveRefusal(
    `the move writes ${String(named.length,)} paths, and ${String(status.split('\n',).length,)} of them hold an uncommitted change against ${startCommit}, so the move is refused before its first write:\n${status}`,
  );
}

/**
 Writes every text the plan holds, renames every path it moved, and records what a stop must put back.

 @param options - the move's options, the plan and the record of what to undo

 @example
 ```ts
 await applyPlan({ options, plan, undo });
 ```
 */
async function applyPlan({ options, plan, undo, }: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
  readonly undo: UndoLog;
},): Promise<void> {
  const { crateRoot, } = options;
  /**
   The target of each link the move carries, read before any link moves, because one folder's link is renamed once and
   then created again for each target the folder's files use.
   */
  const linkTargets: Map<string, string> = new Map();
  for (const moved of plan.moved) {
    if (linkTargets.has(moved.from,)) continue;
    try {
      linkTargets.set(
        moved.from,
        await readlink(join(
          crateRoot,
          moved.from,
        ),),
      );
    }
    catch (error) {
      if ((error as { readonly code?: unknown; }).code !== 'EINVAL'
        && (error as { readonly code?: unknown; }).code !== 'ENOENT') throw error;
    }
  }
  /**
   The paths the move renamed once, which later links to the same old path are created beside.
   */
  const renamed: Set<string> = new Set();
  for (const moved of plan.moved) {
    const from: string = join(
      crateRoot,
      moved.from,
    );
    const to: string = join(
      crateRoot,
      moved.to,
    );
    for (const folder of await foldersToMake({
      crateRoot,
      path: moved.to,
    },)) undo.folderMade({ path: folder, },);
    await mkdir(
      dirname(to,),
      { recursive: true, },
    );
    const target: string | undefined = linkTargets.get(moved.from,);
    /**
     The link's new target, resolved from the path the link pointed at and written again from the place the link now
     stands: a link whose target is the folder this move splits takes the folder its own new name spells, and every other
     target keeps its folder with the source root's level taken off it.
     */
    const newTarget: string | undefined = target === undefined
      ? undefined
      : linkTargetAfterTheMove({
        oldTarget: resolve(
          dirname(from,),
          target,
        ),
        newLink: to,
        crateRoot,
        sourceFolder: options.sourceFolder,
        sourceRoot: plan.sourceRoot,
        levelTake: plan.levelTake,
        folderPaths: plan.folderPaths,
      },);
    if (newTarget !== undefined && renamed.has(moved.from,)) {
      undo.link({
        from: moved.from,
        to: moved.to,
        target: target ?? '',
      },);
      await symlink(
        newTarget,
        to,
        'dir',
      );
      continue;
    }
    if (newTarget !== undefined) {
      undo.link({
        from: moved.from,
        to: moved.to,
        target: target ?? '',
      },);
      /**
       Whether the link is re-aimed at the name it already holds, which a target folder named as the source folder is: a
       link cannot be written over itself, so the standing one goes first and a stop puts it back through the undo record.
       */
      const inPlace: boolean = from === to;
      if (inPlace) await unlink(from,);
      await symlink(
        newTarget,
        to,
        'dir',
      );
      if (!inPlace) await unlink(from,);
      renamed.add(moved.from,);
      continue;
    }
    undo.rename({
      from: moved.from,
      to: moved.to,
    },);
    await rename(
      from,
      to,
    );
    renamed.add(moved.from,);
  }
  for (const [path, text] of plan.texts) {
    /**
     The file's own text as it stands now, read again: the plan was worked out over the whole tree, and a file that
     changed under it is not the file the rewrite was proved against.
     */
    const before: string | null = await textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
    if (before !== null) {
      /**
       The folder spellings this file writes two ways on disk, which no half rewrite may be written over.
       */
      const disagreements: readonly string[] = spellingsThatDisagree({
        path,
        before,
        after: text,
        carried: plan.carried,
        rewrites: plan.rewrites,
        sourceRoot: plan.sourceRoot,
        childFolders: plan.childFolders,
      },);
      if (disagreements.length > 0) throw new SourceFolderMoveRefusal(disagreements.join(' ',),);
    }
    undo.write({
      path,
      before,
    },);
    await writeFile(
      join(
        crateRoot,
        path,
      ),
      text,
    );
  }
  for (const list of [plan.allowList, plan.itemList,]) {
    if (list === undefined) continue;
    undo.write({
      path: list.path,
      before: await textOrNothing({ path: join(
        crateRoot,
        list.path,
      ), },),
    },);
    await writeFile(
      join(
        crateRoot,
        list.path,
      ),
      list.text,
    );
  }
  /**
   The files the move removes, which is the old index each split replaced: a stop writes each one back.
   */
  for (const path of plan.removed) {
    undo.write({
      path,
      before: await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },),
    },);
    try {
      await unlink(join(
        crateRoot,
        path,
      ),);
    }
    catch (error) {
      if ((error as { readonly code?: unknown; }).code !== 'ENOENT') throw error;
    }
  }
  /**
   The folders the move emptied, which are removed when they hold nothing.
   */
  for (const folder of emptiedFolders({
    sourceFolder: options.sourceFolder,
    moved: plan.moved,
  },)) {
    if (!existsSync(join(
      crateRoot,
      folder,
    ),)) continue;
    undo.folderRemoved({ path: folder, },);
    await rmdir(join(
      crateRoot,
      folder,
    ),).catch(function stillHolds(): void {
      return undefined;
    },);
  }
  /**
   The links the move writes where no link stood, each pointing at the folder it names from the place it stands.
   */
  for (const made of plan.linksMade) {
    for (const folder of await foldersToMake({
      crateRoot,
      path: made.path,
    },)) undo.folderMade({ path: folder, },);
    const at: string = join(
      crateRoot,
      made.path,
    );
    await mkdir(
      dirname(at,),
      { recursive: true, },
    );
    undo.linkMade({ path: made.path, },);
    await symlink(
      relative(
        dirname(at,),
        join(
          crateRoot,
          'src',
          made.to,
        ),
      ),
      at,
      'dir',
    );
  }
  /**
   The links the move removes, because no file of the folder that keeps standing uses the folder any more.
   */
  for (const path of plan.removedLinks) {
    const at: string = join(
      crateRoot,
      path,
    );
    undo.linkRemoved({
      path,
      target: await readlink(at,),
    },);
    await unlink(at,);
  }
}

/**
 A file's text, or nothing when the file does not stand there.

 @param options - the file's absolute path

 @returns the file's text, or nothing when it does not exist

 @example
 ```ts
 await textOrNothing({ path: '/repo/package/git-policy/cli/src/lib.rs' });
 ```
 */
async function textOrNothing({ path, }: {
  readonly path: string;
},): Promise<string | null> {
  if (!existsSync(path,)) return null;
  return readFile(
    path,
    'utf8',
  );
}

/**
 The folders one written path needs, from the shallowest that does not exist down to its own folder, each under the
 crate's root.

 @param options - the crate's root and the path the move writes under it

 @returns each folder the write creates, shallowest first

 @example
 ```ts
 await foldersToMake({ crateRoot, path: 'src/native/the_lock/uses/testing' });
 ```
 */
async function foldersToMake({ crateRoot, path }: {
  readonly crateRoot: string;
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The folders the write creates, shallowest first.
   */
  const made: string[] = [];
  /**
   The path's own folder, and each folder above it down to the crate's root.
   */
  const above: string[] = [];
  for (let folder = dirname(path,); folder !== '.' && folder !== '/'; folder = dirname(folder,)) above.push(folder,);
  for (const folder of above.reverse())
    if (!existsSync(join(
      crateRoot,
      folder,
    ),)) made.push(folder,);
  return made;
}

/**
 Runs the crate's formatter over every Rust file the move rewrote or renamed, so no move leaves an import out of order.

 The formatter is `rustfmt`, the program the package's own `format:rust` task runs, given the crate's edition and only
 the files this move wrote: a whole-crate format would rewrite files the move did not touch, and a stop would then have
 to put back paths the move never planned. `skip_children` keeps it on those files alone, because the tree a move stands
 in the middle of is no module tree: a target folder's index is written by the round that splits a folder's re-exports,
 and a formatter that walked into a rewritten crate root would refuse the parent module it cannot yet resolve.

 @param options - the move's options, the crate's edition, the plan and the record of what to undo

 @returns every Rust file the formatter was given, in code unit order

 @throws SourceFolderMoveRefusal when the formatter exits nonzero, naming it and the last lines it wrote

 @example
 ```ts
 const formatted = await formatRewrittenRust({ options, edition: '2024', plan, undo });
 ```
 */
async function formatRewrittenRust({ options, edition, plan, undo, }: {
  readonly options: MoveOptions;
  readonly edition: string;
  readonly plan: WritePlan;
  readonly undo: UndoLog;
},): Promise<readonly string[]> {
  /**
   Every Rust file the move wrote: each renamed Rust file, each rewritten one, and each index a split wrote.

   A path the same move removes is no file the formatter is handed: the index a split replaces is unlinked, and the
   formatter would refuse the whole move over a path that no longer stands.
   */
  const files: readonly string[] = [...new Set([
    ...plan.moved.map(function renamed(moved): string {
      return moved.to;
    },),
    ...plan.rewritten.map(function rewritten(file): string {
      return file.path;
    },),
    ...plan.texts.keys(),
  ],),].filter(function isRust(path): boolean {
    return path.endsWith('.rs',);
  },).filter(function stillStands(path): boolean {
    return !plan.removed.includes(path,);
  },).toSorted();
  if (files.length === 0) return files;
  for (const path of files) {
    undo.write({
      path,
      before: await textOrNothing({ path: join(
        options.crateRoot,
        path,
      ), },),
    },);
  }
  const command: string = `rustfmt --edition ${edition} --config skip_children=true ${files.join(' ',)}`;
  await new Promise<void>(function started(resolve, reject): void {
    execFile(
      'rustfmt',
      ['--edition', edition, '--config', 'skip_children=true', ...files.map(function absolute(path): string {
        return join(
          options.crateRoot,
          path,
        );
      },),],
      {
        cwd: options.crateRoot,
        maxBuffer: 64 * 1024 * 1024,
      },
      function answered(error, stdout, stderr): void {
        if (error === null) {
          resolve();
          return;
        }
        const tail: string = `${stdout}\n${stderr}`.split('\n',).slice(-20,).join('\n',);
        reject(new SourceFolderMoveRefusal(
          `the formatter '${command}' exited ${String(typeof (error as { readonly code?: unknown; }).code === 'number' ? (error as { readonly code: number; }).code : 1,)} after the move wrote its files and before the check command:\n${tail}`,
        ),);
      },
    );
  },);
  return files;
}

/**
 Asks Git to unstage the paths a refused stage left in the index, naming what Git answered.

 Only the paths the starting commit holds are named: a target folder's new file is not in the index, and a `reset` of a
 path neither the index nor the commit knows is an error rather than a no-op.

 @param options - the move's options, the commit the move started from and every path it wrote

 @returns what Git answered, or nothing when Git answered nothing or the paths were not held

 @example
 ```ts
 await unstagePaths({ options, startCommit, written });
 ```
 */
async function unstagePaths({ options, startCommit, written, }: {
  readonly options: MoveOptions;
  readonly startCommit: string;
  readonly written: readonly string[];
},): Promise<string | undefined> {
  if (written.length === 0) return undefined;
  /**
   The repository's own path for each path the move wrote.
   */
  const named: readonly string[] = written.map(function asRepositoryPath(path): string {
    return repositoryPath({
      crateRoot: options.crateRoot,
      repositoryRoot: options.repositoryRoot,
      path,
    },);
  },);
  try {
    const held: string = await git({
      options,
      args: ['ls-tree', '--name-only', '-r', startCommit, '--', ...named,],
    },);
    const paths: readonly string[] = held.split('\n',).filter(function isPath(path): boolean {
      return path !== '';
    },);
    if (paths.length === 0) return undefined;
    await git({
      options,
      args: ['reset', '--quiet', startCommit, '--', ...paths,],
    },);
    return undefined;
  }
  catch (error) {
    return (error as Error).message;
  }
}

/**
 The folders a move empties, deepest first, each named by its path under the crate's root.

 @param options - the source folder and the paths the move renamed

 @returns each emptied folder's path under the crate's root

 @example
 ```ts
 emptiedFolders({ sourceFolder: 'lock', moved });
 ```
 */
function emptiedFolders({ sourceFolder, moved, }: {
  readonly sourceFolder: string;
  readonly moved: readonly MovedPath[];
},): readonly string[] {
  /**
   Every folder a moved path left, which the move removes when it holds nothing.
   */
  const folders: Set<string> = new Set();
  for (const path of moved) folders.add(dirname(path.from,),);
  folders.add(`src/${sourceFolder}`,);
  folders.add(`src/${sourceFolder}/uses`,);
  return [...folders,].toSorted(function deepestFirst(left, right): number {
    return right.split('/',).length - left.split('/',).length;
  },);
}

/**
 Stages every path the plan wrote, both ends of each rename, with Git's own `add` on named pathspecs.

 The paths are named one by one and never with `--all`: this repository's wrapper refuses a bulk-staging pattern
 because it sweeps up paths the caller did not intend to stage, and a `git add` of a path Git no longer holds records
 its removal.

 @param options - the move's options and the plan

 @example
 ```ts
 await stageEveryPath({ options, plan });
 ```
 */
async function stageEveryPath({ options, plan, }: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
},): Promise<void> {
  /**
   Every path the move touched, both ends of each rename.
   */
  const paths: readonly string[] = [
    ...plan.moved.map(function newEnd(moved): string {
      return moved.to;
    },),
    ...plan.moved.map(function oldEnd(moved): string {
      return moved.from;
    },),
    ...plan.texts.keys(),
    ...plan.removed,
    ...plan.linksMade.map(function pathOf(made): string {
      return made.path;
    },),
    ...plan.removedLinks,
    ...plan.allowList === undefined ? [] : [plan.allowList.path,],
    ...plan.itemList === undefined ? [] : [plan.itemList.path,],
  ].filter(function first(path, position, all): boolean {
    return all.indexOf(path,) === position;
  },).map(function asRepositoryPath(path): string {
    return repositoryPath({
      crateRoot: options.crateRoot,
      repositoryRoot: options.repositoryRoot,
      path,
    },);
  },);
  await git({
    options,
    args: ['add', '--', ...paths,],
  },);
}

/**
 One path under the crate's root as the repository's own path.

 @param options - the crate's root, the repository's root and the path

 @returns the path as `git` names it from the repository's root

 @example
 ```ts
 repositoryPath({ crateRoot: '/repo/package/git-policy/cli', repositoryRoot: '/repo', path: 'src/native/mod.rs' });
 ```
 */
function repositoryPath({ crateRoot, repositoryRoot, path, }: {
  readonly crateRoot: string;
  readonly repositoryRoot: string;
  readonly path: string;
},): string {
  return relative(
    repositoryRoot,
    join(
      crateRoot,
      path,
    ),
  );
}

/**
 Runs one `git` command in the repository, with the environment the move was given.

 @param options - the move's options and the command's words

 @returns what the command wrote to its standard output, trimmed

 @throws Error when `git` exits nonzero, with what it wrote to its error stream

 @example
 ```ts
 await git({ options, args: ['rev-parse', 'HEAD'] });
 ```
 */
async function git({ options, args, }: {
  readonly options: MoveOptions;
  readonly args: readonly string[];
},): Promise<string> {
  return new Promise(function waited(resolve, reject): void {
    execFile(
      'git',
      [...args,],
      {
        cwd: options.repositoryRoot,
        env: options.gitEnvironment,
        maxBuffer: 64 * 1024 * 1024,
      },
      function answered(error, stdout, stderr): void {
        if (error !== null) {
          reject(new Error(`git ${args.join(' ',)} exited ${String((error as { readonly code?: unknown; }).code,)}: ${stderr}`,),);
          return;
        }
        resolve(stdout.trim(),);
      },
    );
  },);
}

/**
 Runs the check command the move was given, from the crate's root, and stops the move when it fails.

 @param options - the crate's root and the command's words

 @returns the command and its exit status

 @throws SourceFolderMoveRefusal when the command exits nonzero, naming it and the last lines it wrote

 @example
 ```ts
 await runCheck({ crateRoot: '/repo/package/git-policy/cli', command: 'cargo check' });
 ```
 */
async function runCheck({ crateRoot, command, }: {
  readonly crateRoot: string;
  readonly command: string;
},): Promise<{ readonly command: string; readonly exitCode: number; }> {
  return new Promise(function waited(resolve, reject): void {
    execFile(
      '/bin/sh',
      ['-c', command,],
      {
        cwd: crateRoot,
        maxBuffer: 64 * 1024 * 1024,
      },
      function answered(error, stdout, stderr): void {
        const exitCode: number = error === null ? 0 : typeof (error as { readonly code?: unknown; }).code === 'number'
          ? (error as { readonly code: number; }).code
          : 1;
        if (exitCode !== 0) {
          const tail: string = `${stdout}\n${stderr}`.split('\n',).slice(-20,).join('\n',);
          reject(new SourceFolderMoveRefusal(
            `the check command '${command}' exited ${String(exitCode,)} before the commit:\n${tail}`,
          ),);
          return;
        }
        resolve({
          command,
          exitCode,
        },);
      },
    );
  },);
}

/**
 Makes the move's one commit, with its message and every path the move wrote as its pathspecs.

 @param options - the move's options and the paths the commit names

 @returns the hash the wrapper's own `rev-parse HEAD` answered

 @throws Error when the commit exits nonzero

 @example
 ```ts
 const hash = await commitMove({ options, paths });
 ```
 */
async function commitMove({ options, paths, }: {
  readonly options: MoveOptions;
  readonly paths: readonly string[];
},): Promise<string> {
  await git({
    options,
    args: ['commit', '--message', options.message ?? '', '--', ...paths,],
  },);
  return git({
    options,
    args: ['rev-parse', 'HEAD',],
  },);
}
