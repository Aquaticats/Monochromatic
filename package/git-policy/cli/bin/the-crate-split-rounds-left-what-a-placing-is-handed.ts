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
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import type { ModulesStandingInFolders, } from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';
import {
  PROGRAM_CRATE,
  type CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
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
  readonly group?: TheGroupOfEachTargetFolder;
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
  readonly tree?: PlacementTree;
  /**
   The mover's own reading of the data, which the one rule of a file's placement is asked with.
   */
  readonly mover?: TheMoversReading;
  /**
   Why the mover's own reading of the data is absent, absent when it stands: a tree the move refuses is one a reading
   names a placement for by its own order, and never one it refuses whole.
   */
  readonly moverProblem?: string;
};

/**
 The mover's own reading of the plan's data, read from the four files it is written in.

 The three files are the planning data, the rows under `layout-placement/decided/` and the group file, and the two names
 are the program crate's and the source root's.

 @param crateRoot - the crate's root, which the manifest and the lifts file are read from

 @param dataPath - the planning data's file

 @param decidedPath - the folder the rows under `layout-placement/decided/` stand in

 @param groupPath - the group file's path, which names each target folder's shelf and each lifted library's spelled
 folder

 @returns the mover's own reading of the data, the decided rows and the group file when the tree holds one

 @example
 ```ts
 const mover = await theMoversReadingOf({ crateRoot: '/repo/package/git-policy/cli', dataPath: '/repo/doc/planning/cli-git-source-layout-groups.json', decidedPath: '/repo/package/git-policy/cli/layout-placement/decided', groupPath: '/repo/package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
export async function theMoversReadingOf({
  crateRoot,
  dataPath,
  decidedPath,
  groupPath,
}: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly groupPath: string;
}): Promise<TheMoversReading> {
  /**
   The group file, and nothing when the tree holds no such file: a fixture of a reading's own holds the data and no group
   record, and its rows are then read without the whole path they stand at.
   */
  const group: { readonly record?: TheGroupOfEachTargetFolder; } = await theGroupOrNothing({ groupPath, },);
  return {
    data: await readPlacementData({ path: dataPath, },),
    decided: await readEveryDecidedRow({ path: decidedPath, },),
    ...(group.record === undefined ? {} : { group: group.record, }),
    ...await theNamesOfTheMove({
      crateRoot,
      dataPath,
    },),
  };
}

/**
 The group file's record, and nothing when the tree holds none.

 @param groupPath - the group file's path

 @returns the record, and nothing when no file stands there

 @throws TheGroupOfEachTargetFolderError when a file stands there and this reading cannot read it

 @example
 ```ts
 const group = await theGroupOrNothing({ groupPath: 'layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
async function theGroupOrNothing({ groupPath, }: {
  readonly groupPath: string;
}): Promise<{ readonly record?: TheGroupOfEachTargetFolder; }> {
  try {
    return { record: await readGroupRecord({ path: groupPath, },), };
  }
  catch (error) {
    /**
     Whether no file stands at the path, which is the one answer this reading goes on without.
     */
    const missing: boolean = (Error.isError(error,))
      && (error.message
        .includes('ENOENT',));
    if (missing) return {};
    throw error;
  }
}

/**
 The two names a move must not type: the program crate's own and the path its sources start at.

 A fixture tree of a reading's own holds the placement data and no manifest of the program, so it names no source root;
 the crate's own sources stand at `src/` and its rows name `cli`, which is the answer a tree with neither would give.

 @param crateRoot - the crate's root, which the manifest is read from

 @param dataPath - the planning data's file, which names the libraries the split lifts

 @returns the program crate's name and the source root's path under `src/`

 @throws SourceLayoutError when the manifest, the data or the lifts file stands and this reading cannot read it

 @example
 ```ts
 const names = await theNamesOfTheMove({ crateRoot: '/repo/package/git-policy/cli', dataPath: '/repo/doc/planning/cli-git-source-layout-groups.json' });
 ```
 */
async function theNamesOfTheMove({
  crateRoot,
  dataPath,
}: {
  readonly crateRoot: string;
  readonly dataPath: string;
}): Promise<{
  readonly programCrate: string;
  readonly sourceFolder: string
}> {
  try {
    /**
     The two names the manifest, the data and the lifts file give.
     */
    const layout = await readLayout({
      crateRoot,
      dataPath,
    },);
    return {
      programCrate: layout.programCrate,
      sourceFolder: layout.sourceFolder,
    };
  }
  catch (error) {
    /**
     Whether no manifest stands in the tree at all, which is what a fixture of a reading's own holds.
     */
    const noManifest: boolean = (Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT');
    if (noManifest) {
      return {
        programCrate: PROGRAM_CRATE,
        sourceFolder: '',
      };
    }
    throw error;
  }
}
