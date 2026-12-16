#!/usr/bin/env node
/**
 Move one source folder of the Git wrapper into the target folders the placement data names, and print every step.

 A dry run prints what a real move would do and changes nothing: each file with the rule that placed it, the target it
 would take, and every file nothing places. A real move is whole or undone: it refuses before its first write when a path
 it will write holds an uncommitted change, it writes the files, the rewritten paths, the target folders' indexes and the
 two lists, formats every Rust file it wrote, runs the check command it was given, and makes the folder's one commit; a
 stop after its first write puts every path it wrote back to the commit it started from and says which paths those were.

 The commit message is `--message <text>` or `--message-file <path>`, and a good one is
 `refactor(cli): the source folder '<path under src/>' moves into the folders the placement data names`.
 The other words are `--source-folder <path under src/>`, `--dry-run`, `--check-command <words>` for the check that must
 pass before it, and the paths a fixture names: `--crate-root`, `--repository-root`, `--data`, `--decided`,
 `--target-tree-files`, `--lifts` and `--group`. `--beside-the-crate <path>` names a folder beside the crate whose TypeScript and
 `mise.toml` name source paths, and may be given more than once.

 A folder whose files go to several target folders keeps no index of its own: the splitting module reads it once and
 answers one index for each of them, the move writes each one where its folder holds none, merges the carried lines into an
 index that already stands, and removes the old `mod.rs` in the same commit. A dry run prints each target folder and the
 lines that folder's new index carries.

 Every refusal is printed with the file or the line it names, and the command exits 1: a file no row and no rule places,
 a target path that already holds a file, two source files that would end at one target name, a line of an index the
 splitting module cannot split, a target folder no record gives a sentence for, an allow-list line the move would add
 without a proof, an allow-list line that names a folder the move carries away in a shape the tool does not rewrite, and a
 check command that failed, which stops the move before the commit.

 The two `mise` tasks that start it are `native:move:source-folder` for one folder and
 `native:move:every-source-folder` for every folder the data places, in the plan's "Move order"
 (`bin/native-move-every-source-folder.ts`). A move is whole or undone: it refuses before its first write when a path it
 will write holds an uncommitted change, it puts every path it wrote back to the commit it started from when it stops,
 and it formats every Rust file it rewrote with `rustfmt` before the check command runs. The program crate's name and
 the crate's source root are read from the data and from `Cargo.toml` (`bin/native-source-layout.ts`), never typed.

 Unapproved and non-final: the owner declares completion.
 */
import {
  readFile,
} from 'node:fs/promises';
import {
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
  moveSourceFolder,
  readLayout,
  refuseDirtyTree,
} from './native-source-folder-move.ts';
import { PlacementDataError, } from './native-source-folder-placement.ts';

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

 `package/git-policy/cli` to the checkout.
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
    'source-folder': { type: 'string', },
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
 The source folder the command moves, which every run owes.
 */
const sourceFolder = options.values['source-folder'];
if (sourceFolder === undefined) {
  console.error('native-move-source-folder: --source-folder <path under src/> is owed',);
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
   What this move is told to do, which its tree guard and the move itself both read.
   */
  const moveOptions: MoveOptions = {
    crateRoot: options.values['crate-root'],
    repositoryRoot: options.values['repository-root'],
    sourceFolder,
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
   The tree this move reads, which holds nothing of its own: a move killed between its renames and its commit leaves a
   folder a later run would read as finished, so this command refuses before it reads one.
   */
  await refuseDirtyTree({
    options: moveOptions,
    sourceRoot: (await readLayout({
      crateRoot: options.values['crate-root'],
      dataPath: options.values
        .data,
      ...(options.values
        .lifts
        === undefined ? {} : { liftsPath: options.values
          .lifts, }),
    },)).sourceFolder,
  },);
  /**
   What this move answered.
   */
  const report: MoveReport = await moveSourceFolder(moveOptions,);
  printReport({ report, },);
  if (report.refused
    .length
    > 0) process.exitCode = 1;
}
catch (error) {
  if ((error instanceof SourceFolderMoveRefusalError) || (error instanceof PlacementDataError)) {
    console.error(`native-move-source-folder: ${error.message}`,);
    process.exitCode = 1;
  }
  else throw error;
}

/**
 Prints one line per placed file, the move's own steps, and the refusal when a file was placed nowhere.

 @param report - what the move answered

 @example
 ```ts
 printReport({ report });
 ```
 */
function printReport({ report, }: {
  readonly report: MoveReport;
},): void {
  if (report.nothingToMove) {
    console.log(`native-move-source-folder: nothing moved: every file of src/${report.sourceFolder} already stands at the whole path its row gives it`,);
    return;
  }
  console.log(`native-move-source-folder: ${report.dryRun ? 'dry run of' : 'moved'} src/${report.sourceFolder}`,);
  for (const placement of report.placements) console.log(
    `  ${placement.target} <- ${placement.source} (${placement.rule})`,
  );
  for (const refused of report.refused) console.log(`  REFUSED ${refused.message}`,);
  for (const reported of report.reportedTargetFolders) console.log(`  REPORTED ${reported}`,);
  for (const wide of report.widened) console.log(`widened ${wide.file}:${String(wide.line,)} ${wide.item} to pub(crate): used by ${wide.usedBy} in ${wide.folder}`,);
  console.log(`widened ${String(report.widening
    .lines,)} lines, ${String(report.widening
      .outsideTests,)} of them outside tests`,);
  console.log(`widened fields: ${String(report.widening
    .fields,)} (an upper bound: a field's users are reached through the value of its type, not by a path)`,);
  console.log(`placements: ${String(report.placements
    .length,)} placed, ${String(report.refused
      .length,)} refused`,);
  if (report.levelTake !== undefined) console.log(`level take: the source root's own level goes, and ${String(report.levelTake
    .entries,)} entries of src/${report.sourceFolder
      .split('/')[0]
      ?? ''} move up with it`,);
  if (report.dryRun) {
    for (const split of report.splitIndexes) {
      console.log(`  index ${split.target} <- ${split.source} (one index for the target folder ${split.targetFolder})`,);
      for (const line of split.carried) {
        if (line === '') continue;
        console.log(`    ${line}`,);
      }
      console.log(`    re-exports: ${split.reexportedNames
        .length
        === 0 ? 'none' : split.reexportedNames
          .join(', ')}`,);
    }
    for (const path of report.removed) console.log(`  removed ${path}`,);
    console.log(`target folders: ${report.targetFolders
      .join(', ')}`,);
    return;
  }
  for (const moved of report.moved) console.log(`renamed ${moved.from} -> ${moved.to}`,);
  for (const written of report.rewritten) console.log(`rewrote ${written.path}: line ${written.lines
    .join(', ',)}`,);
  if (report.formatted
    .length
    > 0) console.log(`formatted ${String(report.formatted
      .length,)} Rust files: ${report.formatted
        .join(', ')}`,);
  if (report.allowList !== undefined) {
    console.log(`allow list ${report.allowList
      .path}: ${String(report.allowList
        .beforeLines,)} -> ${String(report.allowList
          .afterLines,)} lines`,);
    for (const line of report.allowList
      .renamed) console.log(`  renamed ${line.from} -> ${line.to
        .join(' | ',)}`,);
    for (const line of report.allowList
      .deleted) console.log(`  deleted ${line}`,);
    for (const line of report.allowList
      .added) console.log(`  added ${line.line}: used by ${line.usedBy
        .join(', ')}, stood at ${line.stoodBefore
          .join(', ')}`,);
  }
  if (report.itemList !== undefined) console.log(`published-name list ${report.itemList
    .path}: ${String(report.itemList
      .lines,)} lines, ${String(report.itemList
        .renamed,)} keys renamed`,);
  for (const index of report.index) console.log(`index ${index.path}: block order ${index.blockOrder
    .join(', ')}; written order ${index.writtenOrder
      .join(', ')}; wrote the list: ${String(index.wroteList,)}; job sentence: ${index.jobSentence ?? 'none'}; uses row: ${index.usesRow
        ?.join(', ')
        ?? 'none'}`,);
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
