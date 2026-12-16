/**
 The loops between the files of the wrapper's crate, between the target folders the placement data gives those files and
 between the groups of those folders, each use followed to the file that defines the item it names.

 What the reading is for is the untangling of the one folder loop the move leaves
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "Round 9's real size:
 the folder loop,
 and the group level the move must create"): a pair of folders whose files share no loop between files is ended by moving
 the fewest files, and a pair whose files do share one is ended by a change of code. So the reading names, for every pair
 of target folders that use each other, the uses of each direction and which of the two ends it.

 A file's placement is read in the order `layout-placement/README.md` gives, through the same reading the crate split's
 rounds use, so the command and the move can never disagree about where a file goes.

 @module
 */
import { join, } from 'node:path';

import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import { placementsIn, } from './the-crate-split-rounds-left-placements.ts';
import {
  readCrateSources,
  readText,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import {
  groupOf,
  groupsIn,
} from './the-crate-split-loops-folders.ts';
import { loopMemberOf, } from './the-crate-split-loops-graphs.ts';
import {
  countUses,
  fileLoopsOf,
  folderGraphOf,
  folderLoopsOf,
  groupLoopsOf,
  readFolders,
} from './the-crate-split-loops-reading-steps.ts';
import { pairsOf, } from './the-crate-split-loops-folder-pairs.ts';
import {
  crateRootsOf,
  libraryNameOf,
} from './the-crate-split-loops-crate-manifest.ts';
import { underSource, } from './the-crate-split-loops-module-file-location.ts';
import { moduleTreeOf, } from './the-crate-split-loops-module-tree.ts';
import { scanOf, } from './the-crate-split-loops-written-in-one-file.ts';
import type { LoopsReading, } from './the-crate-split-loops-reading-shapes.ts';
import {
  type UsesReading,
  usesOf,
} from './the-crate-split-loops-uses.ts';

export type {
  FileLoop,
  FolderLoop,
  FolderPair,
  GroupLoop,
  LoopsReading,
} from './the-crate-split-loops-reading-shapes.ts';

/**
 The package folder whose sources are read.
 */
export const PACKAGE: string = 'package/git-policy/cli';

/**
 The crate's manifest, which names the files its targets start from and the name of its library.
 */
const MANIFEST = `${PACKAGE}/Cargo.toml`;

/**
 The data file the other round writes: the group of each target folder, which this reading takes when it stands.
 */
export const GROUPS_FILE: string = `${PACKAGE}/layout-placement/the-group-of-each-target-folder.json`;

/**
 Read one file's text, and answer nothing when the file does not stand.

 A file whose absence is the reading's own finding rather than a failure is read this way: the group data is written by a
 round that runs beside this one, so a tree without it is a tree whose group level does not stand yet.

 @param path - absolute path of the file

 @returns its text, and nothing when the kernel says no such file stands

 @example
 ```ts
 const groups = await readOrNothing({ path: join(root, GROUPS_FILE) });
 ```
 */
async function readOrNothing({ path, }: {
  readonly path: string;
},): Promise<{ readonly text?: string }> {
  try {
    return { text: await readText({ path, },), };
  }
  catch (error) {
    /**
     Whether the file is simply not there, which is the one answer this reading treats as absence.
     */
    const absent = (Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT');
    if (!absent)
      throw error;
    return {};
  }
}

/**
 Read the tree and say what loops it holds.

 @param root - repository root to read

 @returns the whole reading

 @throws Error when the sources, the manifest or the placement data cannot be read

 @example
 ```ts
 const reading = await readLoops({ root: '/repo' });
 ```
 */
export async function readLoops({ root, }: {
  readonly root: string;
},): Promise<LoopsReading> {
  /**
   The crate's sources, walked once.
   */
  const sources = await readCrateSources({ root, },);
  /**
   The absolute path of the crate's source folder.
   */
  const sourceFolder = sourceRootOf({ root, },);
  /**
   Every `.rs` file, by its path under the source folder.
   */
  const files = sources.sources
    .map(function under(file) {
      return underSource({
        sourceFolder,
        file,
      },);
    },)
    .toSorted();
  /**
   The crate's manifest, which names its roots and its library.
   */
  const manifestText = await readText({ path: join(
    root,
    MANIFEST,
  ), },);
  /**
   The module tree, which says which files the release build compiles.
   */
  const tree = moduleTreeOf({
    roots: crateRootsOf({ manifestText, },),
    files,
    textOf: function textOf(file) {
      return sources.texts
        .get(join(
          sourceFolder,
          file,
        ),)
        ?? '';
    },
  },);
  /**
   The name the crate's library target carries, which a use in the executable target reaches the library by.
   */
  const libraryName = libraryNameOf({ manifestText, },);
  /**
   The names the crate's own root is written with besides `crate`, `self` and `super`.
   */
  const crateNames: readonly string[] = libraryName.name === undefined ? [] : [libraryName.name,];
  /**
   The release files, which are the files a use is read from and the nodes of every graph.
   */
  const releaseFiles = files.filter(function released(file) {
    return tree.positionOfFile
      .get(file,)
      ?.testOnly
      !== true;
  },);
  /**
   What each file the module tree reaches declares and writes, read once.

   The test-only files are read too, because a release file's sanity helper or its re-export may name one, and a use that
   lands on a test-only file is a use the graph leaves out rather than a use the reading could not follow.
   */
  const scans = new Map(files
    .filter(function reached(file) {
      return tree.positionOfFile
        .has(file,);
    },)
    .map(function scanned(file) {
      return [
        file,
        scanOf({
          text: sources.texts
            .get(join(
              sourceFolder,
              file,
            ),)
            ?? '',
          crateNames,
        },),
      ] as const;
    },),);
  /**
   Every use of the release files, followed to the file that defines what it names.
   */
  const followed: UsesReading = usesOf({
    files: releaseFiles,
    scans,
    context: {
      tree,
      scans,
      crateNames,
    },
  },);
  /**
   The release files as a set, which tells a use of a test-only file apart.
   */
  const release = new Set(releaseFiles,);
  /**
   Where the plan puts each file, in the order the placement README gives.
   */
  const placements = placementsIn({ data: await placementDataOf({ root, },), },);
  /**
   The folder each release file stands in after the move, and the files no row places.
   */
  const folders = readFolders({
    releaseFiles,
    placements,
  },);
  /**
   The uses that count, and how many named a file no placement covers or a file only tests compile.
   */
  const counted = countUses({
    uses: followed.uses,
    release,
    folderOfFile: folders.folderOfFile,
  },);
  /**
   The loops between files, and the loop each member of one stands in.
   */
  const fileLoops = fileLoopsOf({ uses: counted.placedUses, },);
  /**
   The loop each file stands in, which tells a pair of folders a change of code ends.
   */
  const loopOfFile = loopMemberOf({ loops: fileLoops.map(function members(loop) {
    return loop.files;
  },), },);
  /**
   The folder graph: one node per folder a release file stands in, and one edge per use between two of them.
   */
  const folderGraph = folderGraphOf({
    uses: counted.placedUses,
    folderOfFile: folders.folderOfFile,
  },);
  /**
   The loops between target folders, each with the crates its folders belong to.
   */
  const folderLoops = folderLoopsOf({ graph: folderGraph, },);
  /**
   The group of each target folder, when the other round's data stands.
   */
  const groupsRead = await readOrNothing({ path: join(
    root,
    GROUPS_FILE,
  ), },);
  /**
   The group each folder stands in.
   */
  const groups = groupsRead.text === undefined ? new Map<string, string>() : groupsIn({ written: JSON.parse(groupsRead.text,) as unknown, },);
  /**
   The folders of the reading's own graph no group names.
   */
  const ungroupedFolders = folderGraph.nodes
    .filter(function ungrouped(folder) {
      return groupOf({
        groups,
        folder,
      },)
        .group
        === undefined;
    },);
  /**
   The loops between groups, which a tree without the group data holds none of.
   */
  const groupLoops = groupsRead.text === undefined ? [] : groupLoopsOf({
    uses: counted.placedUses,
    folderOfFile: folders.folderOfFile,
    groups,
  },);
  /**
   The pairs of folders that use each other, each with what ends it.
   */
  const pairs = pairsOf({
    graph: folderGraph,
    uses: counted.placedUses,
    releaseFiles,
    folderOfFile: folders.folderOfFile,
    loopOfFile,
  },);
  return {
    read: {
      sourceFiles: files.length,
      releaseFiles: releaseFiles.length,
      testOnlyFiles: files.filter(function testOnly(file) {
        return tree.positionOfFile
          .get(file,)
          ?.testOnly
          === true;
      },)
        .length,
      unreachedFiles: tree.unreached,
      pathsWritten: followed.pathsWritten,
      usesInsideOneFile: followed.usesInsideOneFile,
      pathsOfAnotherCrate: followed.pathsOfAnotherCrate,
      targetFolders: folderGraph.nodes
        .length,
      mutualPairs: pairs.length,
      usesFollowed: followed.uses
        .length,
      usesNamingAnUnplacedFile: counted.usesNamingAnUnplacedFile,
      usesNamingATestOnlyFile: counted.usesNamingATestOnlyFile,
    },
    uses: counted.placedUses,
    unfollowed: followed.unfollowed,
    fileLoops,
    folderLoops,
    groups: {
      stands: groupsRead.text !== undefined,
      file: GROUPS_FILE,
      ungroupedFolders,
    },
    groupLoops,
    pairs,
    unplaced: folders.unplaced,
    anyLoop: (fileLoops.length > 0) || (folderLoops.length > 0)
      || (groupLoops.length > 0)
      || pairs.some(function unended(pair) {
        return (pair.ends === 'ROW') && (pair.moved
          .length
          === 0);
      },),
  };
}
