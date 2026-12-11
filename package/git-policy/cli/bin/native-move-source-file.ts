#!/usr/bin/env node
/**
 Move the files one folder leaves into the folders their rows name now, and print every step.

 A folder's move (`bin/native-move-source-folder.ts`) is keyed by the source folder a file stood in, so it cannot carry a
 row of the placement data that changed after that folder was moved: the folder is gone, and a string naming it answers
 that it "is not in this crate". This command is keyed by the file instead. It reads the file's row where the file stands
 and takes the row's target folder from the data, never from a word typed here, so a move can disagree with no row. A
 target folder no move has made yet is made as a folder's first move makes it: its index, its `uses/` links and its
 shelf's own declaration.

 The two forms are `--file <path under src/>` for the files a person names, every file of them standing in one folder, and
 `--every-file` for every file that does not stand in the folder its row names. `--every-file` is what a person runs after
 placement rows merge into a tree whose folders have been moved; on a tree no move has touched, the folder command's own
 sweep is the tool, because a folder's move writes a folder once where this writes one file at a time.

 Each run makes one commit per folder it moves, and a move is whole or undone as a folder's move is: it refuses before its
 first write when a path it will write holds an uncommitted change, it puts every path it wrote back to the commit it
 started from when it stops, formats every Rust file it rewrote, and names the commit it made. A second run over the same
 rows moves nothing and says so.

 The commit message is `--message <text>` or `--message-file <path>`, and a good one is
 `refactor(cli): the files of the source folder '<path under src/>' that its rows send elsewhere move`. The other words
 are `--dry-run`, `--check-command <words>` for the check that must pass before the commit, and the paths a fixture
 names: `--crate-root`, `--repository-root`, `--data`, `--decided`, `--target-tree-files`, `--lifts`, `--group` and
 `--beside-the-crate <path>`.

 Unapproved and non-final: the owner declares completion.
 */
import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import {
  parseArgs,
} from 'node:util';

import {
  type MoveOptions,
  type MoveReport,
  SourceFolderMoveRefusal,
  moveSourceFiles,
  readLayout,
  refuseDirtyTree,
} from './native-source-folder-move.ts';
import {
  PlacementDataError,
} from './native-source-folder-placement.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The crate's root, which is the folder this command's `bin/` sits in.

 `package/git-policy/cli`.
 */
const crateRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 The repository's root, which is three folders above the crate's own.
 */
const repositoryRoot = resolve(
  crateRoot,
  '..',
  '..',
  '..',
);

/**
 The words this command reads, each with its own type.
 */
const options = parseArgs({
  options: {
    'file': {
      type: 'string',
      multiple: true,
      default: [],
    },
    'every-file': {
      type: 'boolean',
      default: false,
    },
    'crate-root': {
      type: 'string',
      default: crateRoot,
    },
    'repository-root': {
      type: 'string',
      default: repositoryRoot,
    },
    'data': {
      type: 'string',
      default: join(
        repositoryRoot,
        'doc',
        'planning',
        'cli-git-source-layout-groups.json',
      ),
    },
    'decided': {
      type: 'string',
      default: join(
        crateRoot,
        'layout-placement',
        'decided',
      ),
    },
    'target-tree-files': {
      type: 'string',
      default: join(
        repositoryRoot,
        'doc',
        'planning',
        'cli-git-source-layout-target-tree-files.md',
      ),
    },
    'lifts': { type: 'string', },
    'group': { type: 'string', },
    'beside-the-crate': {
      type: 'string',
      multiple: true,
      default: [],
    },
    'dry-run': {
      type: 'boolean',
      default: false,
    },
    'check-command': { type: 'string', },
    'message': { type: 'string', },
    'message-file': { type: 'string', },
  },
  allowPositionals: false,
},);

/**
 The files a run names, or none when it names every file whose row sends it elsewhere.
 */
const named: readonly string[] = options.values
  .file;

if ((named.length === 0) && (!options.values['every-file'])) {
  console.error('native-move-source-file: --file <path under src/> or --every-file is owed',);
  process.exit(1,);
}
if ((named.length > 0) && options.values['every-file']) {
  console.error('native-move-source-file: --file and --every-file name two different moves, so a run gives one of them',);
  process.exit(1,);
}
/**
 The folder every file a run names stands in, which one run moves and one commit is made for.
 */
const namedFolder: string | undefined = named.length === 0
  ? undefined
  : dirname(named[0] ?? '',);
for (const path of named) {
  if (dirname(path,) === namedFolder) continue;
  console.error(
    `native-move-source-file: --file names files of two folders ('${namedFolder ?? ''}' and '${dirname(path,)}'), and a run moves one folder's files in one commit`,
  );
  process.exit(1,);
}

try {
  /**
   The commit message, from its own word or from a file whose text holds backticks without a shell reading them.
   */
  const message: string | undefined = options.values['message-file'] === undefined
    ? options.values
      .message
    : (await readFile(
      options.values['message-file'],
      'utf8',
    )).trim();
  /**
   What a move of this run is told to do, which its tree guard and the move itself both read.
   */
  const moveOptions: Omit<MoveOptions, 'sourceFolder' | 'files'> = {
    crateRoot: options.values['crate-root'],
    repositoryRoot: options.values['repository-root'],
    dataPath: options.values
      .data,
    decidedPath: options.values
      .decided,
    targetTreeFilesPath: options.values['target-tree-files'],
    dryRun: options.values['dry-run'],
    checkCommand: options.values['check-command'],
    message,
    liftsPath: options.values
      .lifts,
    groupPath: options.values
      .group,
    besideTheCrate: options.values['beside-the-crate'],
  };
  /**
   The source root's path under `src/`, which every path a run names stands under.
   */
  const layout = await readLayout({
    crateRoot: options.values['crate-root'],
    dataPath: options.values
      .data,
    liftsPath: options.values
      .lifts,
  },);
  /**
   The folders this run moves: the one folder its files stand in, and every folder under the source root whose files a
   sweep reads.
   */
  const folders: readonly string[] = namedFolder === undefined
    ? await foldersThatHoldRust({
      root: options.values['crate-root'],
      sourceRoot: layout.sourceFolder,
    },)
    : [namedFolder,];
  /**
   Every folder this run moved something out of, in the order it moved them.
   */
  const moved: {
    readonly folder: string;
    readonly report: MoveReport
  }[] = [];
  /**
   Every folder a sweep read and moved nothing out of, which is a folder whose files all stand where their rows send them.
   */
  const nothingToMove: string[] = [];
  for (const folder of folders) {
    // oxlint-disable-next-line no-await-in-loop -- one folder's move reads the tree the folder before it committed
    await refuseDirtyTree({
      options: {
        ...moveOptions,
        sourceFolder: folder,
      },
      sourceRoot: layout.sourceFolder,
    },);
    // oxlint-disable-next-line no-await-in-loop -- one folder's move reads the tree the folder before it committed
    const report: MoveReport = await moveSourceFiles({
      ...moveOptions,
      sourceFolder: folder,
      ...(named.length === 0 ? {} : { files: named, }),
      message: message ?? `refactor(${layout.programCrate}): the files of the source folder '${folder}' that its rows send elsewhere move`,
    },);
    if (report.nothingToMove) {
      nothingToMove.push(folder,);
      continue;
    }
    moved.push({
      folder,
      report,
    },);
  }
  printReport({
    moved,
    nothingToMove,
    dryRun: options.values['dry-run'],
  },);
  if (moved.some(function refused(report): boolean {
    return report.report
      .refused
      .length
      > 0;
  },)) process.exitCode = 1;
}
catch (error) {
  if ((error instanceof SourceFolderMoveRefusal) || (error instanceof PlacementDataError)) {
    console.error(`native-move-source-file: ${error.message}`,);
    process.exitCode = 1;
  }
  else throw error;
}

/**
 Every folder under the source root that holds a Rust file, each once, in code unit order.

 A sweep reads the folders that hold no file too, and a move of them finds nothing to move: the walk is the source tree's
 own, so no folder the data names and the tree does not hold is read as one.

 @param options - the crate's root and the source root's path under `src/`

 @returns each folder's path under `src/`

 @example
 ```ts
 await foldersThatHoldRust({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
async function foldersThatHoldRust({
  root,
  sourceRoot,
}: {
  readonly root: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  /**
   The folders of the source root that hold a Rust file, read from the tree a move left.
   */
  const folders = new Set<string>();
  for (const path of await sourceTreeFiles({ root: join(
    root,
    'src',
    sourceRoot,
  ), },)) {
    if (!path.endsWith('.rs',)) continue;
    const folder: string = relative(
      join(
        root,
        'src',
      ),
      dirname(path,),
    );
    if ((folder === sourceRoot) || (folder === '')) continue;
    folders.add(folder,);
  }
  return [...folders,].toSorted();
}

/**
 Prints every folder a run moved something out of, and every folder whose files already stood where their rows send them.

 @param options - the folders moved with their reports, the folders that moved nothing, and whether the run wrote anything

 @example
 ```ts
 printReport({ moved, nothingToMove, dryRun: true });
 ```
 */
function printReport({
  moved,
  nothingToMove,
  dryRun,
}: {
  readonly moved: readonly {
    readonly folder: string;
    readonly report: MoveReport
  }[];
  readonly nothingToMove: readonly string[];
  readonly dryRun: boolean;
},): void {
  if (moved.length === 0) {
    console.log(
      `native-move-source-file: nothing moved: ${nothingToMove.length === 0 ? 'the source root holds no folder of Rust files' : `every file of ${nothingToMove.length === 1 ? `the folder '${nothingToMove[0] ?? ''}'` : `${String(nothingToMove.length,)} folders`} stands in the folder its row names`}`,
    );
    return;
  }
  for (const attempt of moved) {
    const report: MoveReport = attempt.report;
    console.log(`${dryRun ? 'would move' : 'moved'} ${String(report.placements
      .length,)} files out of src/${attempt.folder}`,);
    for (const placement of report.placements) console.log(`  ${placement.target} <- ${placement.source} (${placement.rule})`,);
    for (const refused of report.refused) console.log(`  REFUSED ${refused.message}`,);
    if (dryRun) {
      for (const wide of report.widened) console.log(`  widened ${wide.file}:${String(wide.line,)} ${wide.item} to pub(crate): used by ${wide.usedBy} in ${wide.folder}`,);
      console.log(`  widened ${String(report.widening
        .lines,)} lines, ${String(report.widening
          .outsideTests,)} of them outside tests`,);
      console.log(`  widened fields: ${String(report.widening
        .fields,)} (an upper bound: a field's users are reached through the value of its type, not by a path)`,);
      console.log(`  target folders: ${report.targetFolders
        .join(', ')}`,);
      continue;
    }
    for (const path of report.moved) console.log(`renamed ${path.from} -> ${path.to}`,);
    for (const written of report.rewritten) console.log(`rewrote ${written.path}: line ${written.lines
      .join(', ',)}`,);
    if (report.formatted
      .length
      > 0) console.log(`formatted ${String(report.formatted
        .length,)} Rust files: ${report.formatted
          .join(', ')}`,);
    for (const index of report.index) console.log(`index ${index.path}: written order ${index.writtenOrder
      .join(', ')}; job sentence: ${index.jobSentence ?? 'none'}; uses row: ${index.usesRow
        ?.join(', ')
        ?? 'none'}`,);
    if (report.allowList !== undefined) console.log(`allow list ${report.allowList
      .path}: ${String(report.allowList
        .beforeLines,)} -> ${String(report.allowList
          .afterLines,)} lines`,);
    if (report.itemList !== undefined) console.log(`published-name list ${report.itemList
      .path}: ${String(report.itemList
        .lines,)} lines, ${String(report.itemList
          .renamed,)} keys renamed`,);
    if (report.check !== undefined) console.log(`check '${report.check
      .command}' exited ${String(report.check
        .exitCode,)}`,);
    if (report.commit !== undefined) console.log(`committed ${report.commit
      .hash} on top of ${report.startCommit ?? 'nothing'}: ${String(report.commit
        .paths
        .length,)} paths, message '${report.commit
          .message
          .split('\n',)[0]}'`,);
  }
  for (const folder of nothingToMove) console.log(`already at its target: src/${folder}`,);
}
