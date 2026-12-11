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
  resolve,
} from 'node:path';
import {
  parseArgs,
} from 'node:util';

import {
  type MoveOptions,
  type MoveReport,
  SourceFolderMoveRefusalError,
  moveSourceFiles,
  readLayout,
  refuseDirtyTree,
} from './native-source-folder-move.ts';
import {
  PlacementDataError,
} from './native-source-folder-placement.ts';
import { foldersThatHoldRust, } from './native-move-source-file-the-folders-a-sweep-reads.ts';
import { printReport, } from './native-move-source-file-printing-a-runs-report.ts';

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
const namedFolder = named.length === 0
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
  const message = options.values['message-file'] === undefined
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
    ...(options.values['check-command'] === undefined
      ? {}
      : { checkCommand: options.values['check-command'], }),
    ...(message === undefined ? {} : { message, }),
    ...(options.values
      .lifts
      === undefined ? {} : { liftsPath: options.values
        .lifts, }),
    ...(options.values
      .group
      === undefined ? {} : { groupPath: options.values
        .group, }),
    besideTheCrate: options.values['beside-the-crate'],
  };
  /**
   The source root's path under `src/`, which every path a run names stands under.
   */
  const layout = await readLayout({
    crateRoot: options.values['crate-root'],
    dataPath: options.values
      .data,
    ...(options.values
      .lifts
      === undefined ? {} : { liftsPath: options.values
        .lifts, }),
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
    /**
     What this folder's move answered.
     */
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
  if ((error instanceof SourceFolderMoveRefusalError) || (error instanceof PlacementDataError)) {
    console.error(`native-move-source-file: ${error.message}`,);
    process.exitCode = 1;
  }
  else throw error;
}
