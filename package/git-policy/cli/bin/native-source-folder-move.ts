/**
 Move one source folder of this crate into the target folders the placement data names, and bring every path with it.

 Round 7 of the crate split moves every source file of `src/native` into a target folder, and the project decided on
 2026-12-07T19:51:43-05:00 that a tool makes each move rather than a person
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement table and one mover").
 This module is that tool's writing half: `bin/native-source-folder-placement.ts` decides where each file goes, and this
 one moves the files, rewrites every path that names the folder, writes the target folders' indexes, rewrites the two
 lists the layout rules and the published surface read, and makes the folder's one commit.

 The ten kinds of change a move makes are the ten the hand move of `src/native/zfs_compatibility_gate/` into
 `src/native/the_zfs_kernel_gate/` measured (`1a3fe5a33e` against `0ee04cbb5a`): the moved files and their sidecars, the
 folder's index, `src/native/lib.rs`, every `crate::<folder>::<module>` path in `use` trees and bodies, the `super::`
 paths between files that end in different folders, the `uses/` links, the two lists under `layout-allow-list/`, the
 published-name list, the planted-control tables and the paths in `mise.toml` and `e2e/`, and the two release documents.

 What the tool refuses, and the sentence it refuses with: a file no row and no rule places, a target path that already
 holds a file, two source files that would end at one target name, a source folder whose files go to several target
 folders while it holds an index, and an allow-list line the move would add without the file pair that proves the use
 stood before.

 The tool writes an index's file list only where the moved list names a file the folder no longer holds, leaves a file
 out, or lists a file before a file it uses. The order it writes is then the dependency order the top-doc rule reads,
 and the block's own order is reported beside it. The block's folder job sentence is reported too; the index keeps the
 hand-written top doc that says the same job at greater length.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  existsSync,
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
} from 'node:path';

import {
  type FilePlacement,
  type PlacementAnswer,
  type RefusedFile,
  type SourceFile,
  placeSourceFiles,
  readDecidedRows,
  readPlacementData,
  readSourceFiles,
} from './native-source-folder-placement.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The two ends of one moved path, each relative to the crate's root.
 */
export interface MovedPath {
  /** The path the file stood at, as in `src/native/lock/mod.rs`. */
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
  /** Each line the move added, each with the proof that the use stood before. */
  readonly added: readonly AddedAllowLine[];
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
  /** The source folder's path under `src/`, as in `native/lock`. */
  readonly sourceFolder: string;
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
  /** Folders beside the crate whose TypeScript and `mise.toml` name source paths, each read for rewrites. */
  readonly besideTheCrate?: readonly string[] | undefined;
  /** The environment each `git` command of the move runs with, which a fixture names and a real move leaves alone. */
  readonly gitEnvironment?: NodeJS.ProcessEnv | undefined;
}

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
}

/**
 Every text the move writes, worked out before anything on disk changes.
 */
interface WritePlan {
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
 const answer = await readPlacement({ crateRoot: '/repo/package/git-policy/cli', sourceFolder: 'native/lock', dataPath, decidedPath });
 ```
 */
export async function readPlacement({ crateRoot, sourceFolder, dataPath, decidedPath, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly dataPath: string;
  readonly decidedPath: string;
},): Promise<PlacementAnswer> {
  const data = await readPlacementData({ path: dataPath, },);
  const decided = await readDecidedRows({
    path: decidedPath,
    folder: sourceFolder,
  },);
  const read: { readonly files: readonly SourceFile[]; readonly declarations: ReadonlyMap<string, string>; } = await readSourceFiles({
    crateRoot,
    folder: sourceFolder,
  },);
  const answer: PlacementAnswer = placeSourceFiles({
    data,
    decided,
    folder: sourceFolder,
    files: read.files,
    declarations: read.declarations,
  },);
  refuseCollisions({
    crateRoot,
    answer,
  },);
  return answer;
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
    if (sources.length > 1) {
      throw new SourceFolderMoveRefusal(
        `'${sources.join('\' and \'',)}' would both end at '${target}': the data places two source files at one target name`,
      );
    }
  }
  for (const placement of answer.placements) {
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
  const answer: PlacementAnswer = await readPlacement(options,);
  const blocks: ReadonlyMap<string, TargetBlock> = await readTargetBlocks({
    path: options.targetTreeFilesPath,
  },);
  if (dryRun) {
    return {
      dryRun,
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
  if (answer.targetFolders.length > 1 && answer.placements.some(function isIndexFile(placement): boolean {
    return placement.source.endsWith('/mod.rs',);
  },)) {
    throw new SourceFolderMoveRefusal(
      `'${sourceFolder}' holds an index and goes to ${answer.targetFolders.length} target folders (${answer.targetFolders.join(', ')}): its \`pub use\` lines and its file list have to be split by a round that reads the re-exports, and this tool writes one index per move`,
    );
  }
  if (options.message === undefined || options.message.trim() === '') {
    throw new SourceFolderMoveRefusal('A real move owes the commit message the folder\'s commit is made with, and none was given',);
  }
  const plan: WritePlan = await planMove({
    options,
    answer,
    blocks,
  },);
  /**
   Every path the move writes, under the crate's root, in the order the mover touches them.
   */
  const written: readonly string[] = [
    ...plan.moved.map(function newEnd(moved): string {
      return moved.to;
    },),
    ...plan.moved.map(function oldEnd(moved): string {
      return moved.from;
    },),
    ...plan.rewritten.map(function pathOf(file): string {
      return file.path;
    },),
    ...plan.allowList === undefined ? [] : [plan.allowList.path,],
    ...plan.itemList === undefined ? [] : [plan.itemList.path,],
  ].filter(function first(path, position, all): boolean {
    return all.indexOf(path,) === position;
  },);
  await applyPlan({
    options,
    plan,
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
    dryRun,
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
    check,
    commit: {
      message: options.message,
      paths,
      hash,
    },
  };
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

 @returns each folder's block, keyed by the folder's name under `src/native`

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
 blockOf({ rows: ['    mod.rs  (index: ...)', '    a.rs  <- src/native/x/a.rs'] });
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
async function planMove({ options, answer, blocks, }: {
  readonly options: MoveOptions;
  readonly answer: PlacementAnswer;
  readonly blocks: ReadonlyMap<string, TargetBlock>;
},): Promise<WritePlan> {
  const { crateRoot, sourceFolder, } = options;
  /**
   The old folder's name, which is the last segment of its path under `src/`.
   */
  const oldFolder: string = lastSegment({ path: sourceFolder, },);
  /**
   The path rewrites a line naming a moved file or the moved folder needs, longest old path first.
   */
  const paths: readonly PathRewrite[] = rewritePaths({
    answer,
    oldFolder,
  },);
  /**
   Every moved file's old path, with the new one.
   */
  const moved: readonly MovedPath[] = answer.placements.map(function movedPath(placement): MovedPath {
    return {
      from: `src/${placement.source}`,
      to: `src/${placement.target}`,
    };
  },);
  /**
   The old path of each moved file, so its rewritten text is written at its new path.
   */
  const newPathOf: ReadonlyMap<string, string> = new Map(moved.map(function byOldPath(path): [string, string] {
    return [path.from, path.to,];
  },),);
  /**
   The crate's sources and ledgers, its two release documents, and the TypeScript, `mise.toml` and `e2e/` paths beside
   them that name sources.
   */
  const read: readonly string[] = await filesToRewrite({
    options,
  },);
  /**
   The new text of every file, keyed by the path under the crate's root after the move.
   */
  const texts: Map<string, string> = new Map();
  /**
   Every file outside the moved folder whose text changed, with the lines that changed.
   */
  const rewritten: RewrittenFile[] = [];
  /**
   The old and new text of every source file, keyed by the path under the crate's root before the move.
   */
  const oldSourceText: Map<string, string> = new Map();
  const newSourceText: Map<string, string> = new Map();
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
    if (!text.includes(oldFolder,)) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, text,);
      continue;
    }
    const next: string = rewriteText({
      text,
      folder: oldFolder,
      placements: answer.placements,
      paths,
      superRewrites: superRewritesOf({
        source: pathUnderCrate,
        answer,
      },),
      bareFolder: !path.endsWith('.ts',),
    },);
    if (next === text) {
      if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, text,);
      continue;
    }
    const writtenAt: string = newPathOf.get(pathUnderCrate,) ?? pathUnderCrate;
    texts.set(writtenAt, next,);
    if (pathUnderCrate.startsWith('src/',)) newSourceText.set(pathUnderCrate, next,);
    if (!moved.some(function isMoved(path): boolean {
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
   The `uses/` links the move renames, both ends.
   */
  const links: readonly MovedPath[] = await linkMoves({
    crateRoot,
    sourceFolder,
    oldFolder,
    answer,
    newSourceText,
  },);
  /**
   The allow list's new text, worked out from the lines the move renames, deletes and adds.
   */
  const allowList: WritePlan['allowList'] = await planAllowList({
    crateRoot,
    oldFolder,
    answer,
    links,
    oldSourceText,
    newSourceText,
  },);
  if (allowList.report.added.some(function unproven(line): boolean {
    return line.usedBy.length === 0 || line.stoodBefore.length === 0;
  },)) {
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
    answer,
  },);
  /**
   Each target folder's index, with the list the move wrote and the text it wrote there.
   */
  const indexes: { readonly reports: readonly IndexReport[]; readonly texts: ReadonlyMap<string, string>; } = await planIndexes({
    crateRoot,
    answer,
    blocks,
    newSourceText,
    moved,
  },);
  for (const [path, text] of indexes.texts) texts.set(path, text,);
  return {
    moved: [...moved, ...links,],
    rewritten,
    texts,
    allowList,
    itemList,
    index: indexes.reports,
  };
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
      if (path.endsWith('.ts',) || path.endsWith('.toml',)) harness.push(path,);
  }
  /**
   The same for every folder beside the crate that names this crate's sources, such as the fuzz drivers.
   */
  for (const beside of options.besideTheCrate ?? []) {
    if (!existsSync(beside,)) continue;
    for (const path of await sourceTreeFiles({ root: beside, },))
      if (path.endsWith('.ts',) || path.endsWith('.toml',)) harness.push(path,);
  }
  return [
    ...own,
    ...harness,
    join(
      crateRoot,
      'README.md',
    ),
    join(
      crateRoot,
      'SPEC.md',
    ),
  ].filter(function first(path, position, all): boolean {
    return all.indexOf(path,) === position;
  },);
}

/**
 The last segment of a path.

 @param path - a path with at least one segment

 @returns everything after the last slash

 @example
 ```ts
 lastSegment({ path: 'native/lock' }); // 'lock'
 ```
 */
function lastSegment({ path, }: {
  readonly path: string;
},): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}

/**
 The rewritten text of one file, with every module path and source path the moved folder's names stand for.

 @param options - the file's text, the old folder's name, the placements, the path rewrites and whether the bare name
 is rewritten

 @returns the text with every path rewritten

 @example
 ```ts
 const next = rewriteText({ text, folder: 'lock', placements, paths, bareFolder: true });
 ```
 */
export function rewriteText({ text, folder, placements, paths, superRewrites = [], bareFolder, }: {
  readonly text: string;
  readonly folder: string;
  readonly placements: readonly FilePlacement[];
  readonly paths: readonly PathRewrite[];
  readonly superRewrites?: readonly PathRewrite[] | undefined;
  readonly bareFolder: boolean;
},): string {
  /**
   The text as each `super::` path and each source path rewrites it, longest old path first.
   */
  let next: string = text;
  for (const path of [...superRewrites, ...paths,]) next = next.split(path.from,).join(path.to,);
  for (const placement of placements) {
    next = next.replaceAll(
      new RegExp(
        `(?<![A-Za-z0-9_])${escapeForRegExp({ text: folder, },)}::${escapeForRegExp({ text: placement.module, },)}(?![A-Za-z0-9_])`,
        'gu',
      ),
      `${placement.targetFolder}::${placement.targetModule}`,
    );
  }
  const first: FilePlacement | undefined = placements[0];
  if (first !== undefined && placements.every(function oneFolder(placement): boolean {
    return placement.targetFolder === first.targetFolder;
  },)) {
    next = next.split(`pub mod ${folder};`,).join(`pub mod ${first.targetFolder};`,);
    if (bareFolder) next = next.replaceAll(
      `\`${folder}\``,
      `\`${first.targetFolder}\``,
    );
  }
  return next;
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

 A line may name a file with the package's `src/` in front of it, with the crate's `native/` in front of it, or with
 neither, as a ledger under `source_guard/` writes it.

 @param options - the placement the data gave and the old folder's name

 @returns each old path with the new one, longest path first

 @example
 ```ts
 const paths = rewritePaths({ answer, oldFolder: 'lock' });
 ```
 */
function rewritePaths({ answer, oldFolder, }: {
  readonly answer: PlacementAnswer;
  readonly oldFolder: string;
},): readonly PathRewrite[] {
  /**
   Each moved file's old path as a line writes it, with the three prefixes the crate and its ledgers use.
   */
  const paths: PathRewrite[] = [];
  for (const placement of answer.placements) {
    const oldFile: string = lastSegment({ path: placement.source, },);
    const newFile: string = lastSegment({ path: placement.target, },);
    for (const prefix of ['src/native/', 'native/', '',]) {
      paths.push({
        from: `${prefix}${oldFolder}/${oldFile}`,
        to: `${prefix}${placement.targetFolder}/${newFile}`,
      },);
    }
    if (oldFile !== newFile) {
      paths.push({
        from: `#[path = "${oldFile}"]`,
        to: `#[path = "${newFile}"]`,
      },);
    }
  }
  const only: string | undefined = answer.targetFolders[0];
  if (answer.targetFolders.length === 1 && only !== undefined) {
    const target: string = only;
    paths.push(
      {
        from: `src/native/${oldFolder}/`,
        to: `src/native/${target}/`,
      },
      {
        from: `${oldFolder}/`,
        to: `${target}/`,
      },
    );
  }
  return paths.toSorted(function longestFirst(left, right): number {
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
function superRewritesOf({ source, answer, }: {
  readonly source: string;
  readonly answer: PlacementAnswer;
},): readonly PathRewrite[] {
  /**
   The file's own placement, which only a moved file has.
   */
  const own: FilePlacement | undefined = answer.placements.find(function isThis(placement): boolean {
    return `src/${placement.source}` === source;
  },);
  if (own === undefined || own.source.endsWith('/mod.rs',)) return [];
  return answer.placements
    .filter(function anotherFolder(sibling): boolean {
      return sibling.module !== own.module
        && !sibling.source.endsWith('/mod.rs',)
        && sibling.targetFolder !== own.targetFolder;
    },)
    .map(function rewrite(sibling): PathRewrite {
      return {
        from: `super::${sibling.module}`,
        to: `crate::${sibling.targetFolder}::${sibling.targetModule}`,
      };
    },)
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
 Every folder under `src/native` that holds source files, including a group folder's own children.

 @param crateRoot - the crate's root

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 const folders = await foldersUnderNative({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function foldersUnderNative({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<readonly string[]> {
  const root: string = join(
    crateRoot,
    'src',
    'native',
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
    },)) folders.push(`native/${entry.name}`,);
    for (const child of children) {
      if (child.isDirectory()) folders.push(`native/${entry.name}/${child.name}`,);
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
 const names = await entryNamesOf({ folder: '/repo/package/git-policy/cli/src/native/lock/uses' });
 ```
 */
async function entryNamesOf({ folder, }: {
  readonly folder: string;
},): Promise<readonly string[]> {
  return (await readdir(folder,)).toSorted();
}

/**
 The folders each target folder's moved files use, read from the rewritten text of the crate's sources.

 @param options - the answer, the rewritten sources and the old folder's name

 @returns the folders each target folder uses, keyed by the target folder's name

 @example
 ```ts
 const used = foldersUsed({ answer, newSourceText, oldFolder: 'lock' });
 ```
 */
function foldersUsed({ answer, newSourceText, oldFolder, }: {
  readonly answer: PlacementAnswer;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly oldFolder: string;
},): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   The folders each target folder uses.
   */
  const used: Map<string, Set<string>> = new Map();
  for (const target of answer.targetFolders) used.set(target, new Set(),);
  for (const placement of answer.placements) {
    const text: string = newSourceText.get(`src/${placement.source}`,) ?? '';
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::([a-z_][a-z0-9_]*)(?:::|;)/gu,)) {
      if (found[1] === oldFolder) continue;
      const name: string | undefined = found[1];
      if (name !== undefined) used.get(placement.targetFolder,)?.add(name,);
    }
  }
  return used;
}

/**
 Whether a folder's own files use one target folder, read from the rewritten text.

 @param options - the rewritten sources, the folder's path under `src/` and the target folder's name

 @returns whether a file of that folder names the target folder after `crate::`

 @example
 ```ts
 usesFolder({ newSourceText, folder: 'native/health', target: 'the_lock' });
 ```
 */
function usesFolder({ newSourceText, folder, target, }: {
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
},): boolean {
  for (const [path, text] of newSourceText) {
    if (!path.startsWith(`src/${folder}/`,)) continue;
    if (new RegExp(
      `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: target, },)}(?:::|;)`,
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
async function linkMoves({ crateRoot, sourceFolder, oldFolder, answer, newSourceText, }: {
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly oldFolder: string;
  readonly answer: PlacementAnswer;
  readonly newSourceText: ReadonlyMap<string, string>;
},): Promise<readonly MovedPath[]> {
  /**
   The folders each target folder's moved files use.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    answer,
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
      for (const target of answer.targetFolders) {
        if (usedByTarget.get(target,)?.has(entry,) !== true) continue;
        links.push({
          from: `src/${sourceFolder}/uses/${entry}`,
          to: `src/native/${target}/uses/${entry}`,
        },);
      }
    }
  }
  /**
   Every other folder's link to the moved folder, renamed to each target that folder's files use.
   */
  for (const folder of await foldersUnderNative({ crateRoot, },)) {
    if (folder === sourceFolder) continue;
    const oldLink: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
      oldFolder,
    );
    if (!existsSync(oldLink,)) continue;
    const used: readonly string[] = answer.targetFolders.filter(function usedHere(target): boolean {
      return usesFolder({
        newSourceText,
        folder,
        target,
      },);
    },);
    const targets: readonly string[] = used.length > 0 ? used : answer.targetFolders.slice(0, 1,);
    for (const target of targets) {
      links.push({
        from: `src/${folder}/uses/${oldFolder}`,
        to: `src/${folder}/uses/${target}`,
      },);
    }
  }
  return links;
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
async function planAllowList({ crateRoot, oldFolder, answer, links, oldSourceText, newSourceText, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly answer: PlacementAnswer;
  readonly links: readonly MovedPath[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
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
  const deleted: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const line of data) {
    const next: { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } | undefined = allowLine({
      line,
      oldFolder,
      answer,
      links,
      oldSourceText,
      newSourceText,
    },);
    if (next === undefined) {
      kept.push(line,);
      continue;
    }
    if (next.lines.length === 0) {
      deleted.push(line,);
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
  const sorted: readonly string[] = kept.toSorted();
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
      renamed,
      deleted,
      added,
    },
  };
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
 The lines one allow-list line becomes, or nothing when the line does not name the moved folder.

 @param options - the line, the old folder's name, the placement, the links and both readings of the sources

 @returns the lines it becomes, with the added ones and their proofs, or nothing when it names neither the folder nor a
 file of it

 @throws SourceFolderMoveRefusal when the line names the folder in a shape the tool does not rewrite

 @example
 ```ts
 const next = allowLine({ line, oldFolder, answer, links, oldSourceText, newSourceText });
 ```
 */
function allowLine({ line, oldFolder, answer, links, oldSourceText, newSourceText, }: {
  readonly line: string;
  readonly oldFolder: string;
  readonly answer: PlacementAnswer;
  readonly links: readonly MovedPath[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } | undefined {
  /**
   The old folder's path as the allow list spells it, which is relative to the package.
   */
  const oldPath: string = `src/native/${oldFolder}`;
  if (!line.includes(oldPath,)) return undefined;
  const words: readonly string[] = line.split(' ',);
  if (words[0] === 'missing-link' && words[2] === oldPath) {
    const folder: string = wordOf({ words, position: 1, },).replace(/^src\//u, '',);
    const targets: readonly string[] = answer.targetFolders.filter(function usedHere(target): boolean {
      return usesFolder({
        newSourceText,
        folder,
        target,
      },);
    },);
    const open: readonly string[] = targets.filter(function notLinked(target): boolean {
      return !links.some(function linkHere(link): boolean {
        return link.to === `${words[1]}/uses/${target}`;
      },);
    },);
    if (open.length === 0) return { lines: [], added: [], };
    return {
      lines: open.map(function one(target): string {
        return `missing-link ${words[1]} -> src/native/${target}`;
      },),
      added: [],
    };
  }
  const second: string = words.length > 1 ? wordOf({ words, position: 1, },) : '';
  if (words[0] === 'link' && second.startsWith(`${oldPath}/uses/`,)) {
    const entry: string = second.slice(`${oldPath}/uses/`.length,);
    const targets: readonly string[] = answer.targetFolders.filter(function usedHere(target): boolean {
      return foldersUsed({
        answer,
        newSourceText,
        oldFolder,
      },).get(target,)?.has(entry,) === true;
    },);
    return {
      lines: targets.map(function one(target): string {
        return [`link`, `src/native/${target}/uses/${entry}`, ...words.slice(2,),].join(' ',);
      },),
      added: [],
    };
  }
  if (words[0] === 'link' && second.endsWith(`/uses/${oldFolder}`,)) {
    return {
      lines: links.filter(function fromThatFolder(link): boolean {
        return link.from === second;
      },).map(function one(link): string {
        return [`link`, link.to, ...words.slice(2,),].join(' ',);
      },),
      added: [],
    };
  }
  if (words[0] === 'uses' && words.length === 4
    && wordOf({ words, position: 2, },) === '->' && wordOf({ words, position: 3, },) === oldPath) {
    return splitUseLine({
      line,
      other: second,
      answer,
      oldSourceText,
      movedEnd: 'right',
    },);
  }
  if (words[0] === 'uses' && words.length === 4
    && wordOf({ words, position: 2, },) === '->' && second === oldPath) {
    return splitUseLine({
      line,
      other: wordOf({ words, position: 3, },),
      answer,
      oldSourceText,
      movedEnd: 'left',
    },);
  }
  if (words[0] === 'glob' && second.startsWith(`${oldPath}/`,)) {
    const file: string = second.slice(`${oldPath}/`.length,);
    const placement: FilePlacement | undefined = answer.placements.find(function isFile(entry): boolean {
      return lastSegment({ path: entry.source, },) === file;
    },);
    if (placement === undefined) return undefined;
    return {
      lines: [[`glob`, `src/native/${placement.targetFolder}/${lastSegment({ path: placement.target, },)}`, ...words.slice(2,),].join(' ',),],
      added: [],
    };
  }
  throw new SourceFolderMoveRefusal(
    `'layout-allow-list/folder-rule.txt' holds the line '${line}', which names '${oldPath}' in a shape this tool does not rewrite`,
  );
}

/**
 One `uses` line whose endpoint named the moved folder, split into one line per target folder the use reaches.

 @param options - the line, the folder at its other end, the placement, both readings and which end moved

 @returns the lines the use becomes, with each added line's proof

 @example
 ```ts
 const next = splitUseLine({ line, other, answer, oldSourceText, movedEnd: 'right' });
 ```
 */
function splitUseLine({ line, other, answer, oldSourceText, movedEnd, }: {
  readonly line: string;
  readonly other: string;
  readonly answer: PlacementAnswer;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedEnd: 'left' | 'right';
},): { readonly lines: readonly string[]; readonly added: readonly AddedAllowLine[]; } {
  /**
   The folder at the line's other end, as this crate's sources are keyed.
   */
  const folder: string = other.replace(/^src\//u, '',);
  /**
   Each target folder the use reaches, with the proof for the line it needs.
   */
  const written: string[] = [];
  const added: AddedAllowLine[] = [];
  for (const target of answer.targetFolders) {
    const proof: { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } = useProof({
      answer,
      oldSourceText,
      folder,
      target,
      movedEnd,
    },);
    if (proof.usedBy.length === 0) continue;
    const named: string = `src/native/${target}`;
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
  if (written.length === 0) return { lines: [line,], added: [], };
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
function useProof({ answer, oldSourceText, folder, target, movedEnd, }: {
  readonly answer: PlacementAnswer;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
  readonly movedEnd: 'left' | 'right';
},): { readonly usedBy: readonly string[]; readonly stoodBefore: readonly string[]; } {
  /**
   The files that made the use, and the moved files each named.
   */
  const usedBy: string[] = [];
  const stoodBefore: string[] = [];
  /**
   The moved files of this target folder, which are the ones either end of the use can name.
   */
  const movedModules: readonly FilePlacement[] = answer.placements.filter(function landsHere(placement): boolean {
    return placement.targetFolder === target;
  },);
  if (movedEnd === 'right') {
    for (const [path, text] of oldSourceText) {
      if (!path.startsWith(`src/${folder}/`,)) continue;
      for (const placement of movedModules) {
        if (!new RegExp(
          `(?<![A-Za-z0-9_])crate::[a-z0-9_]+::${escapeForRegExp({ text: placement.module, },)}(?![A-Za-z0-9_])`,
          'u',
        ).test(text,)) continue;
        usedBy.push(path,);
        stoodBefore.push(`src/${placement.source}`,);
      }
    }
    return {
      usedBy,
      stoodBefore,
    };
  }
  /**
   The name the moved files give the folder at the use's other end.
   */
  const usedName: string = lastSegment({ path: folder, },);
  for (const placement of movedModules) {
    const text: string = oldSourceText.get(`src/${placement.source}`,) ?? '';
    if (!new RegExp(
      `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: usedName, },)}(?:::|;)`,
      'u',
    ).test(text,)) continue;
    usedBy.push(`src/${placement.source}`,);
    stoodBefore.push(`src/${placement.source}`,);
  }
  return {
    usedBy,
    stoodBefore,
  };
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
async function planItemList({ crateRoot, oldFolder, answer, }: {
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly answer: PlacementAnswer;
},): Promise<{ readonly path: string; readonly text: string; readonly lines: number; readonly renamed: number; }> {
  const path: string = join(
    crateRoot,
    'src',
    'native',
    'source_guard',
    'items_nameable_from_outside_release.txt',
  );
  const text: string = await readFile(
    path,
    'utf8',
  );
  /**
   The lines, each rewritten where its key names a moved module.
   */
  const lines: readonly string[] = text.split('\n',);
  let renamed = 0;
  const next: readonly string[] = lines.map(function rewritten(line): string {
    const key: RegExpExecArray | null = new RegExp(
      `^${escapeForRegExp({ text: oldFolder, },)}::([a-z0-9_]+) `,
      'u',
    ).exec(line,);
    if (key === null) return line;
    const placement: FilePlacement | undefined = answer.placements.find(function isModule(entry): boolean {
      return entry.module === key[1];
    },);
    if (placement === undefined) return line;
    renamed += 1;
    return `${placement.targetFolder}::${placement.targetModule}${line.slice(key[0].length - 1,)}`;
  },);
  return {
    path: relative(
      crateRoot,
      path,
    ),
    text: next.join('\n',),
    lines: next.length - 1,
    renamed,
  };
}

/**
 Each target folder's index, with the file list the move writes there and the order both readings give.

 The moved index keeps its hand-written top doc. Its list is written only where it names a file the target folder does not
 hold, leaves one out, or lists a file before a file it uses; the order written is then the dependency order the top-doc
 rule reads, and the block's own order is reported beside it.

 @param options - the crate's root, the placement, the blocks and the rewritten sources

 @returns each folder's report, and the index text to write where the list was wrong

 @example
 ```ts
 const indexes = await planIndexes({ crateRoot, answer, blocks, newSourceText, moved });
 ```
 */
async function planIndexes({ crateRoot, answer, blocks, newSourceText, moved, }: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly moved: readonly MovedPath[];
},): Promise<{ readonly reports: readonly IndexReport[]; readonly texts: ReadonlyMap<string, string>; }> {
  /**
   Each target folder's report, and the text the move writes for its index.
   */
  const reports: IndexReport[] = [];
  const texts: Map<string, string> = new Map();
  for (const target of answer.targetFolders) {
    const indexMoved: MovedPath | undefined = moved.find(function isIndex(path): boolean {
      return path.to === `src/native/${target}/mod.rs`;
    },);
    if (indexMoved === undefined) continue;
    /**
     The files of the target folder, each with the module it declares after the move.
     */
    const files: readonly { readonly name: string; readonly module: string; readonly text: string; }[] = answer.placements
      .filter(function landsHere(placement): boolean {
        return placement.targetFolder === target
          && !placement.target.endsWith('/mod.rs',)
          && !placement.targetModule.endsWith('_tests',);
      },)
      .map(function one(placement): { name: string; module: string; text: string; } {
        return {
          name: lastSegment({ path: placement.target, },),
          module: placement.targetModule,
          text: newSourceText.get(`src/${placement.source}`,) ?? '',
        };
      },);
    const writtenOrder: readonly string[] = dependencyOrder({ files, },);
    const block: TargetBlock | undefined = blocks.get(target,);
    const blockOrder: readonly string[] = block === undefined ? [] : block.files.map(function nameOf(row): string {
      return row.name;
    },);
    const text: string = await readFile(
      join(
        crateRoot,
        indexMoved.from,
      ),
      'utf8',
    );
    const listed: readonly string[] = indexListOf({ text, },);
    const wrong: boolean = listed.length !== writtenOrder.length
      || writtenOrder.some(function outOfOrder(name, position): boolean {
        return listed[position] !== name;
      },);
    const report: IndexReport = {
      path: indexMoved.to,
      blockOrder,
      writtenOrder,
      wroteList: wrong,
      jobSentence: block?.jobSentence,
      usesRow: block?.usesRow,
    };
    reports.push(report,);
    if (!wrong) continue;
    texts.set(
      indexMoved.to,
      indexWithList({
        text,
        order: writtenOrder,
        block,
      },),
    );
  }
  return {
    reports,
    texts,
  };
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
    for (const found of file.text.matchAll(/(?<![A-Za-z0-9_])(?:super|crate::[a-z0-9_]+)::([a-z_][a-z0-9_]*)/gu,)) {
      const module: string | undefined = found[1];
      if (module !== undefined) named.add(module,);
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
  const lines: readonly string[] = text.split('\n',);
  const marker: number = lines.findIndex(function isMarker(line): boolean {
    return line.includes('Files in this folder,',);
  },);
  const entries: readonly string[] = order.map(function entry(name): string {
    const sentence: string = block?.files.find(function named(row): boolean {
      return row.name === name;
    },)?.sentence ?? '';
    return `//! - \`${name}\`${sentence === '' ? '' : `: ${sentenceOf({ text: sentence, },)}`}`;
  },);
  if (marker < 0) {
    return [
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      ...entries,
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
    ...entries,
    ...lines.slice(after,),
  ].join('\n',);
}

/**
 Writes every text the plan holds, renames every path it moved, and stages both ends with Git.

 @param options - the move's options and the plan

 @example
 ```ts
 await applyPlan({ options, plan });
 ```
 */
async function applyPlan({ options, plan, }: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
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
    await mkdir(
      dirname(to,),
      { recursive: true, },
    );
    const target: string | undefined = linkTargets.get(moved.from,);
    /**
     The target a link renamed after the folder it points at takes: the same relative walk, ending at the folder the
     link's own new name gives. A link whose name stayed points at the folder it always did.
     */
    const newTarget: string | undefined = target === undefined
      ? undefined
      : basename(moved.from,) === basename(moved.to,)
        ? target
        : relative(
          dirname(to,),
          join(
            crateRoot,
            'src',
            'native',
            basename(moved.to,),
          ),
        );
    if (newTarget !== undefined && renamed.has(moved.from,)) {
      await symlink(
        newTarget,
        to,
        'dir',
      );
      continue;
    }
    if (newTarget !== undefined) {
      await symlink(
        newTarget,
        to,
        'dir',
      );
      await unlink(from,);
      renamed.add(moved.from,);
      continue;
    }
    await rename(
      from,
      to,
    );
    renamed.add(moved.from,);
  }
  for (const [path, text] of plan.texts) await writeFile(
    join(
      crateRoot,
      path,
    ),
    text,
  );
  if (plan.allowList !== undefined) {
    await writeFile(
      join(
        crateRoot,
        plan.allowList.path,
      ),
      plan.allowList.text,
    );
  }
  if (plan.itemList !== undefined) {
    await writeFile(
      join(
        crateRoot,
        plan.itemList.path,
      ),
      plan.itemList.text,
    );
  }
  /**
   The folders the move emptied, which are removed when they hold nothing.
   */
  for (const folder of emptiedFolders({
    sourceFolder: options.sourceFolder,
    moved: plan.moved,
  },)) {
    await rmdir(join(
      crateRoot,
      folder,
    ),).catch(function stillHolds(): void {
      return undefined;
    },);
  }
}

/**
 The folders a move empties, deepest first, each named by its path under the crate's root.

 @param options - the source folder and the paths the move renamed

 @returns each emptied folder's path under the crate's root

 @example
 ```ts
 emptiedFolders({ sourceFolder: 'native/lock', moved });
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
