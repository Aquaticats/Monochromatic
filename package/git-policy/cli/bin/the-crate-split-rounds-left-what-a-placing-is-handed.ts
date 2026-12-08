/**
 The facts a reading of one file's placement needs beside the plan's data: the tree's own modules and the lines that
 declare each file, the mover's own reading of the data, and the walk the crate's sources are.

 The plan's data says where a file goes and nothing about the tree: a sidecar's subject is a `#[path]` line or a `mod` line
 of the tree, a folder's old index file goes where the data's folder table sends the folder it stands in, and the row a
 decided file already stands at is a fact of the tree as well. So a placing is handed two things: the data, and the tree
 the mover reads the same data against.

 Two callers hand the tree. A caller that walks the crate itself builds it with `placementTreeOf`, and a caller that has
 only the repository's root reads it with the data (`placementDataOf`), which holds the same facts and is what the reading
 that is handed no tree of its own uses. Both go through `placementRowOfOneFile`, so the two readings cannot answer a file
 differently by carrying two rules.

 Unapproved and non-final: the owner declares completion.
 */
import {
  type PlacementData as TheMoversData,
  readEveryDecidedRow,
  readPlacementData,
} from './native-source-folder-placement.ts';
import { readLayout, } from './native-source-folder-move.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';
import type { PlacementData, } from './the-crate-split-rounds-left-data-shapes.ts';
import { readGroupRecord, } from './the-group-of-each-target-folder.ts';
import type { ModulesStandingInFolders, } from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';
import {
  PROGRAM_CRATE,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import type { PlacementRow, } from './the-crate-split-rounds-left-data-shapes.ts';
import type { Declaration, } from './the-crate-split-rounds-left-source-paths.ts';

/**
 The mover's own reading of the plan's data, which the one rule a file's placement comes from is asked with.

 The five names are what `placementRowOfOneFile` is handed, and every one of them is read from the data files and the
 crate's sources and from nothing else.
 */
export type TheMoversReading = {
  /**
   The mover's own reading of the plan's data: the row of each module, each source folder's targets and each decided row.
   */
  readonly data: TheMoversData;
  /**
   Every row under `layout-placement/decided/`, keyed by the path its round wrote.
   */
  readonly decided: ReadonlyMap<string, PlacementRow>;
  /**
   The group file, which names the shelf of each target folder and each lifted library's spelled folder, and nothing when
   the tree holds no such file: a row of such a tree is read without the whole path it stands at.
   */
  readonly group?: TheGroupOfEachTargetFolder | undefined;
  /**
   The program crate's name, which the placement data spells `cli`.
   */
  readonly programCrate: string;
  /**
   The source root's path under the crate's `src` folder, which is the empty text when the sources stand at `src/` itself.
   */
  readonly sourceFolder: string;
};

/**
 The facts of the tree a placement is read against.

 The same five facts are read two ways: from a walk the caller has already made (`placementTreeOf`), and from the
 repository's root by the data's own reader. A reading that is handed a tree uses it, and a reading that is handed none
 uses the one the data holds.
 */
export type PlacementTree = {
  /**
   The modules standing in each source folder, keyed by the folder's path under the crate's `src` folder.
   */
  readonly standing: ModulesStandingInFolders;
  /**
   The file that declares each module of the crate, keyed by the declared file's path under the crate's `src` folder.
   */
  readonly subjects: ReadonlyMap<string, Declaration>;
  /**
   Every source's path under the crate's `src` folder, which tells whether the same file stands under the data's level as
   well as one level up.
   */
  readonly paths: ReadonlySet<string>;
  /**
   The walk of the crate's sources, whose texts the one rule reads: a `#[path]` line, and the `mod` lines of a folder's
   index file, are text.
   */
  readonly sources: CrateSources;
  /**
   The folder the sources stand in.
   */
  readonly sourceRoot: string;
  /**
   The files whose `#[path]` lines give each name, by that name, in the walk's order: the mover names a sidecar's subject
   by this map, and it refuses two files of one name rather than picking between them.
   */
  readonly declarers: ReadonlyMap<string, readonly string[]>;
};

/**
 The plan's data as a reading of a placement holds it: the data's own maps, and the facts a placing is handed.
 */
export type PlacementDataWithTheFacts = PlacementData & {
  /**
   The tree's facts, read by the data's own reader from the repository's root.
   */
  readonly tree?: PlacementTree | undefined;
  /**
   The mover's own reading of the data, which the one rule of a file's placement is asked with.
   */
  readonly mover?: TheMoversReading | undefined;
};

/**
 The mover's own reading of the plan's data, read from the four files it is written in.

 The three files are the planning data, the rows under `layout-placement/decided/` and the group file, and the two names
 are the program crate's and the source root's. A fixture tree of a reading's own holds the data and no manifest of the
 program, and such a tree has no group file either: the reading goes on with the program's own name and a source root at
 `src/` rather than refusing the whole tree, which is where this crate's sources stand today.

 @param options - the crate's root, the planning data's file and the folder the decided rows stand in

 @returns the mover's own reading of the data, the decided rows and the group file when the tree holds one

 @example
 ```ts
 const mover = await theMoversReadingOf({ crateRoot: '/repo/package/git-policy/cli', dataPath: '/repo/doc/planning/cli-git-source-layout-groups.json', decidedPath: '/repo/package/git-policy/cli/layout-placement/decided', groupPath: '/repo/package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
export async function theMoversReadingOf({ crateRoot, dataPath, decidedPath, groupPath, }: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly groupPath: string;
}): Promise<TheMoversReading> {
  /**
   The two names a move must not type, read from the manifest and the lifts file, and the program's own name and a
   source root at `src/` when the tree holds no manifest.
   */
  let names: { readonly programCrate: string; readonly sourceFolder: string; } = {
    programCrate: PROGRAM_CRATE,
    sourceFolder: '',
  };
  try {
    const layout = await readLayout({ crateRoot, dataPath, },);
    names = {
      programCrate: layout.programCrate,
      sourceFolder: layout.sourceFolder,
    };
  }
  catch {
    // A fixture tree of a reading's own holds the placement data and no manifest of the program, so it names no source
    // root; the crate's own sources stand at `src/` and its rows name `cli`, which is the answer a tree with neither
    // would give.
  }
  /**
   The group file, which a tree the move has not begun may hold no row for.
   */
  let group: TheGroupOfEachTargetFolder | undefined;
  try {
    group = await readGroupRecord({ path: groupPath, },);
  }
  catch {
    group = undefined;
  }
  return {
    data: await readPlacementData({ path: dataPath, },),
    decided: await readEveryDecidedRow({ path: decidedPath, },),
    ...(group === undefined ? {} : { group, }),
    ...names,
  };
}
