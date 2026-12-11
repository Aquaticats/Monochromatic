#!/usr/bin/env node
/**
 Move every source folder the placement data places, one folder at a time, in the order the plan gives.

 The order is the plan's own (`doc/planning/cli-git-source-layout-target-tree.md`, section "Move order", step 7: "one
 commit per source folder of the rescan's list, bottom first"). A folder's `uses/` links name the folders its code uses
 (`AGENTS.md`, rule `LYD`), so a folder comes after every folder it uses and before the folders that use it: the bottom
 of the tree moves first. A folder that stands under a group folder comes before that group, because the group's move
 rewrites the paths its children stand under. The tree holds one loop of folders, and no order can satisfy a loop: a
 folder already on the walk's own stack is left where the walk found it, and the run prints the order it took.

 The `mise` task that starts it is `native:move:every-source-folder` in `package/git-policy/cli/mise.toml`, and the
 task for one folder is `native:move:source-folder`.

 One folder's move is whole or undone (`bin/native-source-folder-move.ts`): it refuses before its first write when a path
 it will write holds an uncommitted change, it puts every path it wrote back to the commit it started from when it stops,
 and it makes the folder's one commit. So this command ends at the first refusal or failed check, having moved and
 committed nothing after it, and leaves every folder it had finished committed and every folder it had not started
 untouched.

 Before its first folder, and before each folder, it reads the tree through `refuseDirtyTree`, which refuses a source root
 or allow list that holds a path differing from `HEAD` or standing untracked and prints the commands that put the tree
 back: a kill between a move's renames and its commit leaves a folder a later run would read as finished.

 A folder the data's placement table does not name and no row under `layout-placement/decided/` places a file of, and the
 order therefore never visits, is printed as `UNNAMED <path>`, and the run ends with a status that is not 0 while one
 stands, so no sweep can end "nothing left" with folders it never looked at.

 The words are `--dry-run`, `--check-command <words>`, the five paths a fixture names (`--crate-root`,
 `--repository-root`, `--data`, `--decided`, `--target-tree-files`, and `--lifts`), `--beside-the-crate <path>` for a
 folder beside the crate whose TypeScript and `mise.toml` name source paths, and `--message-prefix <text>` for the words
 each folder's commit message begins with.

 Unapproved and non-final: the owner declares completion.
 */
import {
  readdir,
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
  type PlacementAnswer,
  type PlacementRow,
  PlacementDataError,
  readEveryDecidedRow,
  readPlacementData,
  targetFolderPath,
} from './native-source-folder-placement.ts';
import {
  type MoveOptions,
  type MoveReport,
  SourceFolderMoveRefusal,
  type SourceLayout,
  moveSourceFolder,
  readLayout,
  readPlacement,
  refuseDirtyTree,
} from './native-source-folder-move.ts';
import { existsSync, } from 'node:fs';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import { underSourceRoot, } from './source-root-paths.ts';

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

 The reading stands inside `main` and not at this module's top, because a reading of another module imports this file for
 the functions it exports: a command that parsed the importer's own words would read the arguments of a unit test's runner
 as its own.
 */
function optionsOf(): { readonly values: TheWordsThisCommandReads; } {
  /**
   Every word this command reads, each with the type `parseArgs` gives it.
   */
  const parsed = parseArgs({
    options: {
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
      'message-prefix': {
        type: 'string',
        default: 'refactor',
      },
    },
    allowPositionals: false,
  },);
  /**
   The words a run is given, each one either read or absent: a word no run writes stays out of the answer, so no field
   carries a type that says both.
   */
  return {
    values: {
      'crate-root': parsed.values['crate-root'],
      'repository-root': parsed.values['repository-root'],
      data: parsed.values
        .data,
      decided: parsed.values
        .decided,
      'target-tree-files': parsed.values['target-tree-files'],
      'beside-the-crate': parsed.values['beside-the-crate'],
      'dry-run': parsed.values['dry-run'],
      'message-prefix': parsed.values['message-prefix'],
      ...(parsed.values
        .lifts
        === undefined ? {} : { lifts: parsed.values
          .lifts, }),
      ...(parsed.values
        .group
        === undefined ? {} : { group: parsed.values
          .group, }),
      ...(parsed.values['check-command'] === undefined
        ? {}
        : { 'check-command': parsed.values['check-command'], }),
    },
  };
}

/**
 The words one run of this command reads.
 */
type TheWordsThisCommandReads = {
  /**
   The crate's root, which this command's `bin/` sits in.
   */
  readonly 'crate-root': string;
  /**
   The repository's root, three folders above the crate's own.
   */
  readonly 'repository-root': string;
  /**
   The planning data's file.
   */
  readonly 'data': string;
  /**
   The folder the rows under `layout-placement/decided/` stand in.
   */
  readonly 'decided': string;
  /**
   The page the plan's target tree is read from.
   */
  readonly 'target-tree-files': string;
  /**
   The list of libraries the split lifts, when a run names one.
   */
  readonly 'lifts'?: string;
  /**
   The group file, when a run names one.
   */
  readonly 'group'?: string;
  /**
   The folders beside the crate whose TypeScript and `mise.toml` name source paths.
   */
  readonly 'beside-the-crate': readonly string[];
  /**
   Whether the run writes nothing.
   */
  readonly 'dry-run': boolean;
  /**
   The check each folder's move runs, when a run names one.
   */
  readonly 'check-command'?: string;
  /**
   The words each folder's commit message begins with.
   */
  readonly 'message-prefix': string;
};

/**
 One folder this run attempts, with where its files go.
 */
type AttemptedFolder = {
  /**
   The folder's path under `src/`, as in `lock`.
   */
  readonly folder: string;
  /**
   What the move answered.
   */
  readonly report: MoveReport;
};

/**
 Moves every folder, in the order the plan gives, and prints what it did.
 */
async function main(): Promise<void> {
  /**
   The words this command reads.
   */
  const options = optionsOf();
  /**
   The folders the data names that this crate does not hold, which no move can act on.
   */
  const missing: string[] = [];
  /**
   The folders a dry run read and refused, with the sentence each refusal gave.
   */
  const refusedFolders: {
    readonly folder: string;
    readonly message: string
  }[] = [];
  /**
   The folder that ended the run, if one did: the first whose placement or move refused, or whose check failed.
   */
  const stops: {
    readonly folder: string;
    readonly message: string;
  }[] = [];
  try {
    const layout: SourceLayout = await readLayout({
      crateRoot: options.values['crate-root'],
      dataPath: options.values
        .data,
      liftsPath: options.values
        .lifts,
    },);
    const data = await readPlacementData({ path: options.values
      .data, },);
    /**
     The group file, which names the shelf each target folder stands under.
     */
    const group: TheGroupOfEachTargetFolder | undefined = await groupRecordOrNothing({
      path: options.values
        .group
        ?? join(
          options.values['crate-root'],
          'layout-placement',
          'the-group-of-each-target-folder.json',
        ),
    },);
    /**
     The rows under `layout-placement/decided/`, which place a file the data's rows and rules leave unplaced, and whose
     target folders stand after the move like any other.
     */
    const decided: ReadonlyMap<string, PlacementRow> = await readEveryDecidedRow({ path: options.values
      .decided, },);
    /**
     Every folder a move may put a file in: each target the data names, each shelf, each library's own folder, and each
     target a decided row names.
     */
    const named: readonly string[] = namedFolders({
      data,
      group,
      sourceRoot: layout.sourceFolder,
      decided,
    },);
    if (group === undefined) {
      console.error(`native-move-every-source-folder: no group file stands at '${options.values
        .group
        ?? join(
        options.values['crate-root'],
        'layout-placement',
        'the-group-of-each-target-folder.json',
      )}', so this walk names each target as a folder of the source root and no shelf`,);
    }
    /**
     The folders the data places, in the order the plan's "Move order" gives: every folder of the source root that holds
     Rust files, and every folder the data's folder table names.
     */
    /**
     The folders standing under the source root, which a data key is resolved against.
     */
    const standing: readonly string[] = await foldersStanding({
      crateRoot: options.values['crate-root'],
      sourceRoot: layout.sourceFolder,
    },);
    /**
     The data's own folder keys, each as the folder it names stands in this tree: a key is a path under `src/` of the
     tree the data was written for, and a move that took the source root's own level left the folder one level up.
     */
    const resolved: {
      readonly folders: readonly string[];
      readonly missing: readonly string[]
    } = resolvedSourceFolders({
      keys: [...data.folderPlacement
        .keys(),],
      standing,
    },);
    /**
     The folders those rows place a file of, each as the folder it names stands in this tree: a folder whose files only a
     decided row places is placed as surely as one the data's own table names, so the order visits it too. A folder that
     is itself a target folder is no source folder, and `foldersPlaced` leaves it out.
     */
    const decidedFolders: readonly string[] = resolvedSourceFolders({
      keys: [...new Set([...decided.keys(),].map(function folderOf(key): string {
        return dirname(key,);
      },),),],
      standing,
    },)
      .folders;
    const queued: readonly string[] = foldersPlaced({
      folders: resolved.folders,
      sourceFolders: [
        ...await foldersHoldingPlacedRust({
          crateRoot: options.values['crate-root'],
          sourceRoot: layout.sourceFolder,
          placements: data.placements,
        },),
        ...decidedFolders,
      ],
      targetFolders: named,
    },);
    const ordered: readonly string[] = foldersBottomFirst({
      folders: queued,
      uses: await folderUses({
        crateRoot: options.values['crate-root'],
        sourceRoot: layout.sourceFolder,
        folders: queued,
      },),
    },);
    /**
     Every folder standing under the source root that the order does not name: a move visits none of them, and a sweep
     that said "nothing left" while one stood would hide folders nothing placed.
     */
    const unnamed: readonly string[] = unnamedFolders({
      standing,
      named: foldersNamed({
        queued,
        targets: named,
        rows: [],
      },),
    },);
    const attempted: AttemptedFolder[] = [];
    /**
     The folders a second sweep meets already at their targets, which it does not move again.
     */
    const already: {
      readonly folder: string;
      readonly files: number
    }[] = [];
    const left: string[] = [...ordered,];
    /**
     The move each folder of this run is given, which is the one folder command's own.
     */
    const moveOptions: Omit<MoveOptions, 'sourceFolder'> = {
      crateRoot: options.values['crate-root'],
      repositoryRoot: options.values['repository-root'],
      dataPath: options.values
        .data,
      decidedPath: options.values
        .decided,
      targetTreeFilesPath: options.values['target-tree-files'],
      liftsPath: options.values
        .lifts,
      groupPath: options.values
        .group,
      besideTheCrate: options.values['beside-the-crate'],
      dryRun: options.values['dry-run'],
      checkCommand: options.values['check-command'],
    };
    for (const folder of ordered) {
      if (!existsSync(join(
        options.values['crate-root'],
        'src',
        folder,
      ),)) {
        missing.push(folder,);
        left.splice(
          left.indexOf(folder,),
          1,
        );
        continue;
      }
      try {
        /**
         The tree, which no move reads while a path of it differs from HEAD or stands untracked: a kill between a move's
         renames and its commit leaves a folder that reads as moved, and no move may pass over one.
         */
        // oxlint-disable-next-line no-await-in-loop -- a folder's move reads the tree the folder before it committed
        await refuseDirtyTree({
          options: {
            ...moveOptions,
            sourceFolder: folder,
          },
          sourceRoot: layout.sourceFolder,
        },);
        /**
         What the data places for this folder, which says whether a second sweep meets a move it already made.
         */
        const answer: PlacementAnswer = await readPlacement({
          crateRoot: options.values['crate-root'],
          sourceFolder: folder,
          dataPath: options.values
            .data,
          decidedPath: options.values
            .decided,
          liftsPath: options.values
            .lifts,
          groupPath: options.values
            .group,
        },);
        if (alreadyAtItsTarget({
          crateRoot: options.values['crate-root'],
          answer,
        },)) {
          already.push({
            folder,
            files: answer.placements
              .length,
          },);
          left.splice(
            left.indexOf(folder,),
            1,
          );
          continue;
        }
        const report: MoveReport = await moveSourceFolder({
          ...moveOptions,
          sourceFolder: folder,
          message: `${options.values['message-prefix']}(${layout.programCrate}): the source folder '${folder}' moves into the folders the placement data names`,
        },);
        attempted.push({
          folder,
          report,
        },);
        left.splice(
          left.indexOf(folder,),
          1,
        );
      }
      catch (error) {
        /**
         A refusal of the data or of the move is what this walk records or stops at; anything else is no refusal.
         */
        if ((error instanceof SourceFolderMoveRefusal) || (error instanceof PlacementDataError)) {
          /**
           The message the refusal gave, which the stop and the summary print.
           */
          const message: string = error.message;
          /**
           A dry run lists every folder and its refusals, so it goes on; a real move ends here, and nothing after this
           folder is moved or committed.
           */
          if (!options.values['dry-run']) {
            stops.push({
              folder,
              message,
            },);
            break;
          }
          refusedFolders.push({
            folder,
            message,
          },);
          left.splice(
            left.indexOf(folder,),
            1,
          );
        }
        else throw error;
      }
    }
    missing.push(...resolved.missing,);
    printSweep({
      attempted,
      missing,
      unnamed,
      left,
      stops,
      refusedFolders,
      already,
      dryRun: options.values['dry-run'],
    },);
    for (const stop of stops) {
      console.error(
        `native-move-every-source-folder: stopped at '${stop.folder}': ${stop.message}`,
      );
    }
    /**
     The counts whose being above zero makes the run fail: stops, refusals and folders the order never visits.
     */
    const counts: readonly number[] = [
      stops.length,
      refusedFolders.length,
      unnamed.length,
    ];
    /**
     Whether the run failed, which is whether any of those counts stands above zero.
     */
    const failed: boolean = counts.some(function some(count): boolean {
      return count > 0;
    },);
    process.exitCode = failed ? 1 : 0;
  }
  catch (error) {
    if ((error instanceof SourceFolderMoveRefusal) || (error instanceof PlacementDataError)) {
      console.error(`native-move-every-source-folder: ${error.message}`,);
      process.exitCode = 1;
      return;
    }
    throw error;
  }
}

if (import.meta.main) await main();

/**
 Whether every file the data places for one folder already stands at its target, which is what a second sweep of a folder
 an earlier sweep moved meets, and what a nested folder met after the move of the folder above it took its files away.

 A folder is at its target when each placement's own target path is its source path, or when the source path is gone and
 the target path holds a file: the first is the data placing a folder at the name it already has, the second a move that
 renamed its files. A folder whose sources are all gone is at its target too, and the sweep says so instead of moving it or
 refusing it: a walk of the folder above it reads every file under it, so the nested folder's own entry finds nothing left
 to place, and its targets stand where the folder above moved them.

 @param options - the crate's root and what the data placed for the folder

 @returns whether the folder has nothing left to move

 @example
 ```ts
 alreadyAtItsTarget({ crateRoot, answer });
 ```
 */
export function alreadyAtItsTarget({
  crateRoot,
  answer,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
},): boolean {
  // A folder whose sources are all gone: nothing of it is placed, nothing of it is refused, and its own index was neither
  // split nor removed, because no file of it stands to place.
  if (answer.placements
    .length
    === 0) {
    return (answer.refused
      .length
      === 0)
      && (answer.splitIndexes
        .length
        === 0)
      && (answer.removedIndexes
        .length
        === 0);
  }
  if (answer.refused
    .length
    > 0) return false;
  return answer.placements
    .every(function atTarget(placement): boolean {
      if (placement.source === placement.target) return true;
      return (!existsSync(join(
        crateRoot,
        'src',
        placement.source,
      ),)) && existsSync(join(
        crateRoot,
        'src',
        placement.target,
      ),);
    },);
}

/**
 Prints what the sweep attempted, what it stopped at and what is left.

 @param options - the folders attempted, the data's folders this crate does not hold, the folders not attempted, the
 folder that stopped the run, the folders it refused and the ones already at their targets, and whether the run wrote
 anything

 @example
 ```ts
 printSweep({ attempted, missing, left, stops: [], dryRun: true });
 ```
 */
function printSweep({
  attempted,
  missing,
  left,
  stops,
  refusedFolders = [],
  already = [],
  unnamed = [],
  dryRun,
}: {
  readonly attempted: readonly AttemptedFolder[];
  readonly missing: readonly string[];
  readonly left: readonly string[];
  readonly stops: readonly {
    readonly folder: string;
    readonly message: string;
  }[];
  readonly refusedFolders?: readonly {
    readonly folder: string;
    readonly message: string
  }[];
  readonly already?: readonly {
    readonly folder: string;
    readonly files: number
  }[];
  readonly unnamed?: readonly string[];
  readonly dryRun: boolean;
},): void {
  console.log(`native-move-every-source-folder: ${dryRun ? 'dry run of' : 'moved'} every folder the data places, in the order the plan's "Move order" gives`,);
  for (const attempt of attempted) {
    const report: MoveReport = attempt.report;
    console.log(`${dryRun ? 'would move' : 'moved'} ${attempt.folder}: ${String(report.placements
      .length,)} placed, ${String(report.refused
        .length,)} refused`);
    for (const placement of report.placements) console.log(`  ${placement.target} <- ${placement.source} (${placement.rule})`,);
    for (const refused of report.refused) console.log(`  REFUSED ${refused.message}`,);
    for (const wide of report.widened) console.log(`  widened ${wide.file}:${String(wide.line,)} ${wide.item} to pub(crate): used by ${wide.usedBy} in ${wide.folder}`,);
    console.log(`  widened ${String(report.widening
      .lines,)} lines, ${String(report.widening
        .outsideTests,)} of them outside tests`,);
    console.log(`  widened fields: ${String(report.widening
      .fields,)} (an upper bound: a field's users are reached through the value of its type, not by a path)`,);
    if (report.levelTake !== undefined) console.log(`  level take: the source root's own level goes, and ${String(report.levelTake
      .entries,)} entries move up with it`,);
    if (report.commit !== undefined) console.log(`  committed ${report.commit
      .hash}: ${String(report.commit
        .paths
        .length,)} paths`,);
  }
  for (const atTarget of already) console.log(`already at its target: ${atTarget.folder} (${String(atTarget.files,)} files)`,);
  for (const folder of unnamed) console.log(`UNNAMED ${folder}: the order does not name this folder, and no move visits it`,);
  for (const refused of refusedFolders) console.log(`REFUSED ${refused.folder}: ${refused.message}`,);
  for (const folder of missing) console.log(`not in this crate: '${folder}'`,);
  for (const stop of stops) console.log(`stopped at '${stop.folder}': ${stop.message}`,);
  /**
   The summary's own clauses, each on its own line.
   */
  const clauses: readonly string[] = [
    `folders: ${String(attempted.length,)} ${dryRun ? 'read' : 'moved'},`,
    `${String(refusedFolders.length,)} refused,`,
    `${String(already.length,)} already at their target,`,
    `${String(missing.length,)} not in this crate,`,
    `${String(left.length,)} left${left.length === 0 ? '' : ` (${left.join(', ')})`},`,
    `${String(unnamed.length,)} unnamed`,
  ];
  console.log(clauses.join(' ',),);
  console.log(`placements: ${String(attempted.reduce(
    function placed(
      sum,
      attempt
    ): number {
    return sum
      + attempt.report
        .placements
        .length;
  },
    0,
  ),)} placed, ${String(attempted.reduce(
    function refused(
      sum,
      attempt
    ): number {
    return sum
      + attempt.report
        .refused
        .length;
  },
    0,
  ),)} refused`);
}

/**
 The folders each source folder's `uses/` links name, as the graph the move order is read from.

 A link is a folder's own name, and the tree holds it under the source root: `src/<folder>/uses/<name>`. A name
 that matches no folder of the data is left out, and a name two folders share takes the one that stands at the source
 root. A folder under a group folder also names that group, because the group's own move rewrites the paths its children
 stand under.

 @param options - the crate's root, the source root's path under `src/` and the folders of the data

 @returns the folders each folder uses, keyed by the folder's path under `src/`

 @example
 ```ts
 const uses = await folderUses({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native', folders });
 ```
 */
export async function folderUses({
  crateRoot,
  sourceRoot,
  folders,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly folders: readonly string[];
},): Promise<ReadonlyMap<string, readonly string[]>> {
  /**
   The folder each link name stands for, which is the one folder of that name at the source root when two share it.
   */
  const byName = new Map<string, string>();
  for (const folder of folders) {
    const name: string = folder.slice(folder.lastIndexOf('/',) + 1,);
    const known: string | undefined = byName.get(name,);
    if ((known === undefined) || (folder.split('/',)
      .length
      < known.split('/',)
        .length)) byName.set(
          name,
          folder,
        );
  }
  /**
   The folders each folder uses.
   */
  const uses = new Map<string, readonly string[]>();
  for (const folder of folders) {
    /**
     The names this folder's `uses/` folder holds, and the group folder it stands under.
     */
    const names = new Set<string>();
    const links: string = join(
      crateRoot,
      'src',
      folder,
      'uses',
    );
    if (existsSync(links,)) {
      for (const name of await readdir(links,)) {
        const used: string | undefined = byName.get(name,);
        if (used !== undefined) names.add(used,);
      }
    }
    const folderPath: readonly string[] = folder.split('/',);
    if ((folderPath.length > 2) && (folderPath[0] === sourceRoot)) {
      const group: string = folderPath.slice(
        0,
        -1,
      )
        .join('/',);
      if (folders.includes(group,)) names.add(group,);
    }
    names.delete(folder,);
    uses.set(
      folder,
      [...names,].toSorted(),
    );
  }
  return uses;
}

/**
 The folders a data key names in this tree, and the keys this tree holds no folder for.

 A `folder_placement` key is a path under `src/` of the tree the data was written for. A move that takes the source root's
 own level lifts every folder one level, and a folder a later move regrouped stands under a shelf, so the key's path no
 longer names it: the folder of that name that stands under the source root is the one the key is about, and a name two
 folders share takes the one with the fewest segments.

 @param options - the data's keys and every folder standing under the source root

 @returns the folders found, and the keys no folder answers

 @example
 ```ts
 resolvedSourceFolders({ keys: ['lock'], standing: ['lock'] }); // { folders: ['lock'], missing: [] }
 ```
 */
export function resolvedSourceFolders({
  keys,
  standing,
}: {
  readonly keys: readonly string[];
  readonly standing: readonly string[];
},): {
  readonly folders: readonly string[];
  readonly missing: readonly string[]
} {
  /**
   The folder each name stands for, which is the one with the fewest segments when two share a name.
   */
  const byName = new Map<string, string>();
  for (const folder of standing) {
    const name: string = folder.slice(folder.lastIndexOf('/',) + 1,);
    const known: string | undefined = byName.get(name,);
    if ((known === undefined) || (folder.split('/',)
      .length
      < known.split('/',)
        .length)) byName.set(
          name,
          folder,
        );
  }
  /**
   The folders found, and the keys nothing answers.
   */
  const folders: string[] = [];
  const missing: string[] = [];
  for (const key of keys) {
    const name: string = key.slice(key.lastIndexOf('/',) + 1,);
    const found: string | undefined = standing.includes(key,) ? key : byName.get(name,);
    if (found === undefined) {
      missing.push(key,);
      continue;
    }
    if (!folders.includes(found,)) folders.push(found,);
  }
  return {
    folders: folders.toSorted(),
    missing,
  };
}

/**
 The group file's record, or nothing when the tree holds no such file.

 The walk over every folder works without it: a tree that has no group file names each target as a folder of the source
 root, and every other reading of the sweep is the same.

 @param options - the record's path

 @returns the record, or nothing when no file stands there

 @example
 ```ts
 await groupRecordOrNothing({ path: 'layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
async function groupRecordOrNothing({ path, }: {
  readonly path: string;
},): Promise<TheGroupOfEachTargetFolder | undefined> {
  try {
    return await readGroupRecord({ path, },);
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return undefined;
    if ((error as Error).message
      .includes('ENOENT',)) return undefined;
    throw error;
  }
}

/**
 Every folder a move may put a file in, as the whole path each stands at after the move.

 A target the data names stands under the shelf the group file gives it, a shelf is a folder of its own, and a lifted
 library's folders stand under the library's spelled folder. The rows a round decided name their target folders too, and a
 folder only one of them names stands after the move with no planning row to name it. All of them are named, so a sweep
 that finds one standing is not hiding a folder nothing visits.

 @param options - the data, the rows a round decided, the group file and the source root

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 namedFolders({ data, group, sourceRoot: 'native', decided });
 ```
 */
export function namedFolders({
  data,
  group,
  sourceRoot,
  decided,
}: {
  readonly data: {
    readonly placements: ReadonlyMap<string, {
      readonly crate: string;
      readonly folder: string
    }>;
    readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>
  };
  readonly group: TheGroupOfEachTargetFolder | undefined;
  readonly sourceRoot: string;
  readonly decided?: ReadonlyMap<string, {
    readonly crate: string;
    readonly folder: string
  }>;
},): readonly string[] {
  /**
   The record, or an empty one when the tree holds no group file: a walk with none names each target as a folder of the
   source root, which is the naming the rounds before the shelf level used.
   */
  const theGroup: TheGroupOfEachTargetFolder = group ?? {
    shelves: new Map(),
    libraries: new Map(),
    rows: new Map(),
  };
  /**
   Each `crate/folder` the data names, which the group file gives a path.
   */
  const targets = new Set<string>();
  for (const row of data.placements
    .values()) {
    if (row.folder !== '') targets.add(`${row.crate}/${row.folder}`,);
  }
  for (const list of data.folderPlacement
    .values())
    for (const target of list) targets.add(target.target,);
  for (const row of decided?.values() ?? []) {
    if (row.folder !== '') targets.add(`${row.crate}/${row.folder}`,);
  }
  /**
   The paths those targets stand at, plus each shelf's own folder and each lifted library's own folder.
   */
  const folders = new Set<string>();
  for (const key of targets) {
    const slash: number = key.indexOf('/',);
    if (slash <= 0) continue;
    const path: {
      readonly path: string;
      readonly missing: string | undefined
    } = targetFolderPath({
      group: theGroup,
      crate: key.slice(
        0,
        slash,
      ),
      folder: key.slice(slash + 1,),
      sourceFolder: sourceRoot,
    },);
    folders.add(path.missing === undefined
      ? path.path
      : underSourceRoot({
        sourceFolder: sourceRoot,
        path: key.slice(slash + 1,),
      },),);
  }
  for (const [name, shelf] of theGroup.shelves)
    if (shelf.kind === 'group') folders.add(underSourceRoot({
      sourceFolder: sourceRoot,
      path: name,
    },),);
  for (const library of theGroup.libraries
    .values())
    if (library.stands === 'lifted') folders.add(underSourceRoot({
      sourceFolder: sourceRoot,
      path: library.spelled_as,
    },),);
  return [...folders,].toSorted();
}

/**
 Every folder a move may put a file in: the ones the order visits, the data's target folders and its rows' folders.

 @param queued - the folders the order visits
 
 @param targets - the folders the data's own folder targets name
 
 @param rows - the folders the data's rows name

 @returns each named folder once, in code unit order

 @example
 ```ts
 foldersNamed({ queued: ['a'], targets: [], rows: [] }); // ['a']
 ```
 */
export function foldersNamed({
  queued,
  targets,
  rows,
}: {
  readonly queued: readonly string[];
  readonly targets: readonly string[];
  readonly rows: readonly string[];
},): readonly string[] {
  return [...new Set([
    ...queued,
    ...targets,
    ...rows,
  ],),].toSorted();
}

/**
 Every folder standing under the source root that the order does not name.

 The order names the folders the placement data places. A folder that stands and is not named is a folder no move visits:
 the tests' own folders, a folder the rescan never listed, and a target folder another round has already made. A sweep
 that ended "nothing left" while one stood would hide them, so the run lists each and ends with a status that is not 0.

 @param options - every folder standing under the source root, and every folder the order names

 @returns the standing folders the order does not name, in code unit order

 @example
 ```ts
 unnamedFolders({ standing: ['a', 'b'], named: ['a'] }); // ['b']
 ```
 */
export function unnamedFolders({
  standing,
  named,
}: {
  readonly standing: readonly string[];
  readonly named: readonly string[];
},): readonly string[] {
  /**
   The folders the order names, which the walk visits.
   */
  const visited: ReadonlySet<string> = new Set(named,);
  return standing.filter(function notNamed(folder): boolean {
    return !visited.has(folder,);
  },)
    .toSorted();
}

/**
 Every folder standing under the crate's source root that holds Rust files: each folder of the root, and each folder of
 those folders.

 @param crateRoot - the crate's root
 
 @param sourceRoot - the source root's path under `src/`

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 await foldersStanding({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
export async function foldersStanding({
  crateRoot,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  /**
   The source root's own folder.
   */
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   The source root's folders, whose own folders are read beside them.
   */
  const entries = (await readdir(
    root,
    { withFileTypes: true, },
  )).filter(function isFolder(entry): boolean {
    return entry.isDirectory();
  },);
  const below: readonly (readonly string[])[] = await Promise.all(entries.map(async function read(entry): Promise<readonly string[]> {
    /**
     The folder's own entries.
     */
    const children = await readdir(
      join(
        root,
        entry.name,
      ),
      { withFileTypes: true, },
    );
    const deeper: readonly (readonly string[])[] = await Promise.all(children.filter(function isFolder(child): boolean {
      return child.isDirectory();
    },)
      .map(async function readDeeper(child): Promise<readonly string[]> {
      /**
       The folder's own folder's entries.
       */
        const inside = await readdir(
          join(
            root,
            entry.name,
            child.name,
          ),
          { withFileTypes: true, },
        );
        return holdsRust({ entries: inside, },) ? [underSourceRoot({
          sourceFolder: sourceRoot,
          path: `${entry.name}/${child.name}`,
        },),] : [];
      },),);
    return [
      ...holdsRust({ entries: children, },) ? [underSourceRoot({
        sourceFolder: sourceRoot,
        path: entry.name,
      },),] : [],
      ...deeper.flat(),
    ];
  },),);
  return below.flat()
    .toSorted();
}

/**
 Whether one folder's own entries hold a Rust file.

 @param entries - the folder's entries

 @returns whether the folder holds a Rust file of its own

 @example
 ```ts
 holdsRust({ entries: [] }); // false
 ```
 */
function holdsRust({ entries, }: {
  readonly entries: readonly {
    readonly name: string;
    readonly isFile: () => boolean
  }[];
},): boolean {
  return entries.some(function isRust(entry): boolean {
    return entry.isFile()
      && entry.name
        .endsWith('.rs',);
  },);
}

/**
 The folders of one sweep: every folder of the source root that holds Rust files, and every folder the data's own table
 names, each once, in code unit order.

 A folder the source root holds and the data's table does not is placed file by file by the data's rows, which is how the
 nested folders of `health/` and `invocation/` are placed. A folder the data names as a target is where a move puts files,
 so it is no source folder: a sweep that ran before would otherwise meet its own target folders and place each of their
 files at the name it already holds.

 @param options - the data's folder table, the source root's folders and the folders the data names as targets

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 foldersPlaced({ folders: ['a'], sourceFolders: ['a', 'testing'], targetFolders: ['a_target'] });
 ```
 */
export function foldersPlaced({
  folders,
  sourceFolders,
  targetFolders = [],
}: {
  readonly folders: readonly string[];
  readonly sourceFolders: readonly string[];
  readonly targetFolders?: readonly string[];
},): readonly string[] {
  /**
   The folders the data names as targets, which no sweep moves as a source folder unless the data's own table names the
   folder itself as a source, which is the one row that places a folder's files at the names they already hold.
   */
  const targets: ReadonlySet<string> = new Set(targetFolders,);
  const sources: ReadonlySet<string> = new Set(folders,);
  return [...new Set([
    ...folders,
    ...sourceFolders,
  ],),]
    .filter(function notOnlyATarget(folder): boolean {
      return sources.has(folder,) || (!targets.has(folder,));
    },)
    .toSorted();
}

/**
 The folders the data's own rows place files in, each as a path under `src/`.

 A folder a row names is where a move puts a file, so it is no source folder a sweep visits and no folder the sweep
 counts as unnamed.

 @param options - the data and the source root's path under `src/`

 @returns each row's folder as a path under `src/`, in code unit order

 @example
 ```ts
 rowFoldersOf({ data, sourceRoot: 'native' });
 ```
 */
export function rowFoldersOf({
  data,
  sourceRoot,
}: {
  readonly data: { readonly placements: ReadonlyMap<string, { readonly folder: string; }>; };
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   Each row's folder, as the crate's own path.
   */
  const folders = new Set<string>();
  for (const row of data.placements
    .values()) folders.add(`${sourceRoot}/${row.folder}`,);
  return [...folders,].toSorted();
}

/**
 The folders a move puts files in, as the data's own targets name them, each as a path under `src/`.

 @param options - the data and the source root's path under `src/`

 @returns each target folder's path under `src/`, in code unit order

 @example
 ```ts
 targetFoldersOf({ data, sourceRoot: 'native' });
 ```
 */
export function targetFoldersOf({
  data,
  sourceRoot,
}: {
  readonly data: { readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>; };
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   Each target folder, as the crate's own path.
   */
  const targets = new Set<string>();
  for (const list of data.folderPlacement
    .values())
    for (const target of list) {
      const slash: number = target.target
        .indexOf('/',);
      if (slash > 0) targets.add(`${sourceRoot}/${target.target
        .slice(slash + 1,)}`,);
    }
  return [...targets,].toSorted();
}

/**
 Every folder directly under the crate's source root that holds a Rust file the placement data has a row for.

 A folder that holds only an index and folders of its own is no source folder: the tree of another round already holds
 the target tree's group folders and its lifted crates' folders, and a sweep that read those as source folders would
 place their files at the names they already hold. A folder the data's own table names is queued whatever its files are,
 and this reading is what adds the folders the table does not know.

 @param options - the crate's root, the source root's path under `src/` and the data's placement rows

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 await foldersHoldingPlacedRust({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native', placements });
 ```
 */
export async function foldersHoldingPlacedRust({
  crateRoot,
  sourceRoot,
  placements,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly placements: ReadonlyMap<string, unknown>;
},): Promise<readonly string[]> {
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   The folders of the source root that hold a Rust file whose module the data places.
   */
  const folders: string[] = [];
  for (const entry of await readdir(
    root,
    { withFileTypes: true, },
  )) {
    if (!entry.isDirectory()) continue;
    const children = await readdir(
      join(
        root,
        entry.name,
      ),
      { withFileTypes: true, },
    );
    /**
     Whether a Rust file of this folder is a module the data places.
     */
    const placed: boolean = children.some(function isPlaced(child): boolean {
      return child.isFile()
        && child.name
          .endsWith('.rs',)
        && placements.has(child.name
          .slice(
          0,
          -'.rs'.length,
          ),);
    },);
    if (placed) folders.push(underSourceRoot({
      sourceFolder: sourceRoot,
      path: entry.name,
    },),);
  }
  return folders.toSorted();
}

/**
 The folders of one sweep in the order the plan gives: each folder after every folder it uses.

 A folder already on the walk's own stack is left where the walk found it, because the tree holds one loop of folders and
 no order satisfies a loop. Every other folder comes after the folders it uses, so the bottom of the tree moves first.

 @param options - the folders and the uses the graph gives

 @returns the folders, dependencies first, in code unit order where the graph allows

 @example
 ```ts
 foldersBottomFirst({ folders: ['a', 'b'], uses: new Map([['a', ['b']]]) });
 ```
 */
export function foldersBottomFirst({
  folders,
  uses,
}: {
  readonly folders: readonly string[];
  readonly uses: ReadonlyMap<string, readonly string[]>;
},): readonly string[] {
  /**
   The order the walk takes, dependencies first.
   */
  const order: string[] = [];
  /**
   The folders the walk has finished, and the ones it is inside now.
   */
  const done = new Set<string>();
  const inside = new Set<string>();
  /**
   Walks one folder's uses before the folder itself.

   @param folder - the folder to place
   */
  function visit(folder: string,): void {
    if (done.has(folder,) || inside.has(folder,)) return;
    inside.add(folder,);
    for (const used of uses.get(folder,) ?? []) visit(used,);
    inside.delete(folder,);
    done.add(folder,);
    order.push(folder,);
  }
  for (const folder of [...folders,].toSorted()) visit(folder,);
  return order;
}
