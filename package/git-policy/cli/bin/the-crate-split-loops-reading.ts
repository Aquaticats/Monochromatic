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
  fewestFilesToMove,
  graphOf,
  loopMemberOf,
  loopsOf,
  mutualPairsOf,
} from './the-crate-split-loops-graphs.ts';
import {
  crateRootsOf,
  libraryNameOf,
  moduleTreeOf,
  underSource,
} from './the-crate-split-loops-module-tree.ts';
import { scanOf, } from './the-crate-split-loops-written-in-one-file.ts';
import {
  type Unfollowed,
  type Use,
  type UsesReading,
  usesOf,
} from './the-crate-split-loops-uses.ts';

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
 One loop between files, with every use of it.
 */
export type FileLoop = {
  readonly size: number;
  readonly files: readonly string[];
  readonly usesInside: number;
};

/**
 One loop between target folders.
 */
export type FolderLoop = {
  readonly size: number;
  readonly folders: readonly string[];
  readonly crates: readonly string[];
};

/**
 One loop between groups of target folders.
 */
export type GroupLoop = {
  readonly size: number;
  readonly groups: readonly string[];
};

/**
 One pair of target folders that use each other, with the uses of each direction and what ends the pair.
 */
export type FolderPair = {
  /**
   The first folder of the pair, in code unit order.
   */
  readonly first: string;
  /**
   The second folder of the pair, in code unit order.
   */
  readonly second: string;
  /**
   What ends the pair: moving files, or a change of code.
   */
  readonly ends: 'ROW' | 'CODE';
  /**
   The files whose move to the other folder of the pair ends it, when a row ends it.
   */
  readonly moved: readonly string[];
  /**
   The loop between files that holds two of the pair's files, when a change of code ends it.
   */
  readonly fileLoop: readonly string[];
  /**
   The uses running from the first folder into the second.
   */
  readonly firstToSecond: readonly Use[];
  /**
   The uses running from the second folder into the first.
   */
  readonly secondToFirst: readonly Use[];
};

/**
 What one reading of the tree read and found.
 */
export type LoopsReading = {
  /**
   What the reading counted.
   */
  readonly read: {
    /**
     Every `.rs` file under the crate's source folder.
     */
    readonly sourceFiles: number;
    /**
     The files the release build compiles.
     */
    readonly releaseFiles: number;
    /**
     The files only a test-gated declaration reaches.
     */
    readonly testOnlyFiles: number;
    /**
     The `.rs` files no `mod` declaration reaches.
     */
    readonly unreachedFiles: readonly string[];
    /**
     How many paths the release files wrote.
     */
    readonly pathsWritten: number;
    /**
     How many of those paths named only names of the file that writes them.
     */
    readonly usesInsideOneFile: number;
    /**
     Every target folder the placement data gives the release files.
     */
    readonly targetFolders: number;
    /**
     How many pairs of target folders use each other.
     */
    readonly mutualPairs: number;
    /**
     How many uses were followed to the file that defines the item.
     */
    readonly usesFollowed: number;
    /**
     How many of those named a file no placement covers, which no folder of the move holds.
     */
    readonly usesNamingAnUnplacedFile: number;
    /**
     How many named a file outside the release build.
     */
    readonly usesNamingATestOnlyFile: number;
  };
  /**
   Every use the reading could not follow, in source order.
   */
  readonly unfollowed: readonly Unfollowed[];
  /**
   The loops between files, the largest first.
   */
  readonly fileLoops: readonly FileLoop[];
  /**
   The loops between target folders, the largest first.
   */
  readonly folderLoops: readonly FolderLoop[];
  /**
   The group data, whether it stood, and the folders no group of it names.
   */
  readonly groups: {
    readonly stands: boolean;
    readonly file: string;
    readonly ungroupedFolders: readonly string[];
  };
  /**
   The loops between groups, when the group data stood.
   */
  readonly groupLoops: readonly GroupLoop[];
  /**
   Every pair of target folders that use each other, the pairs a change of code ends first.
   */
  readonly pairs: readonly FolderPair[];
  /**
   The release files no placement row covers.
   */
  readonly unplaced: readonly string[];
  /**
   The release files no loop of any kind stands over, which is what the command's exit status reads.
   */
  readonly anyLoop: boolean;
};

/**
 The folder of one file after the move, written `crate/folder`, and just the crate's name for its root folder.

 @param crate - the crate the placement row names

 @param folder - the target folder the placement row names

 @returns the folder the file stands in after the move

 @example
 ```ts
 const folder = folderIdOf({ crate: 'cli', folder: 'reading_a_command' });
 ```
 */
function folderIdOf({
  crate,
  folder,
}: {
  readonly crate: string;
  readonly folder: string;
},): string {
  return folder === '' ? crate : `${crate}/${folder}`;
}

/**
 The crate a folder id names, which is its first segment.

 @param folder - the folder id the reading built

 @returns the crate's name

 @example
 ```ts
 const crate = crateOfFolder({ folder: 'cli/reading_a_command' });
 ```
 */
function crateOfFolder({ folder, }: {
  readonly folder: string;
},): string {
  /**
   Where the crate's name ends.
   */
  const cut = folder.indexOf('/',);
  return cut === (-1) ? folder : folder.slice(
    0,
    cut,
  );
}

/**
 Read the group of each target folder from the data the other round writes.

 The shape is read tolerantly, because the file did not stand when this reading was written: a member naming a folder
 takes a group as its text, or as the text of its own `group` member, and a member that holds only such members is read
 one level deeper.

 @param written - what the file parsed to

 @returns each folder's group, keyed by the folder id a member names

 @example
 ```ts
 const groupOfFolder = groupsIn({ written: JSON.parse('{"cli/a": "reading"}' )});
 ```
 */
export function groupsIn({ written, }: {
  readonly written: unknown;
},): ReadonlyMap<string, string> {
  /**
   The groups found so far.
   */
  const groups = new Map<string, string>();
  /**
   The members still to read, each with what it holds.
   */
  const pending: unknown[] = [written,];
  for (let at = 0; at < pending.length; at += 1) {
    /**
     The value being read.
     */
    const one = pending[at];
    if ((typeof one) !== 'object')
      continue;
    if (one === null)
      continue;
    for (const [name, value] of Object.entries(one,)) {
      if ((typeof value) === 'string') {
        groups.set(
          name,
          value,
        );
        continue;
      }
      if ((typeof value) !== 'object')
        continue;
      if (value === null)
        continue;
      /**
       The group this member names, when it names one.
       */
      const named = Object.entries(value,)
        .find(function isTheGroup(entry) {
          return (entry[0] === 'group') || (entry[0] === 'the group') || (entry[0] === 'in the group');
        },);
      if ((named !== undefined) && ((typeof named[1]) === 'string')) {
        groups.set(
          name,
          named[1],
        );
        continue;
      }
      pending.push(value,);
    }
  }
  return groups;
}

/**
 The group one folder id stands in, when the data names it under any of the spellings a writer may choose.

 @param groups - each folder's group, as the data writes it

 @param folder - the folder id the reading built

 @returns the folder's group, and nothing when the data names none for it

 @example
 ```ts
 const group = groupOf({ groups, folder: 'cli/reading_a_command' });
 ```
 */
function groupOf({
  groups,
  folder,
}: {
  readonly groups: ReadonlyMap<string, string>;
  readonly folder: string;
},): string | undefined {
  /**
   The folder's own name without its crate, which a writer may key the data by.
   */
  const bare = folder.slice(folder.indexOf('/',) + 1,);
  return groups.get(folder,)
    ?? groups.get(bare,)
    ?? groups.get(`cli/${bare}`,);
}

/**
 The uses between the files of one pair of folders, in each direction.

 @param uses - every use of the reading

 @param folderOfFile - the folder each file stands in

 @param pair - the pair of folders

 @returns the two directions' uses

 @example
 ```ts
 const both = usesBetween({ uses, folderOfFile, pair: ['cli/a', 'cli/b'] });
 ```
 */
function usesBetween({
  uses,
  folderOfFile,
  pair,
}: {
  readonly uses: readonly Use[];
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly pair: readonly [string, string];
},): { readonly firstToSecond: readonly Use[]; readonly secondToFirst: readonly Use[] } {
  /**
   The uses of each direction.
   */
  const firstToSecond: Use[] = [];
  const secondToFirst: Use[] = [];
  for (const use of uses) {
    /**
     The folder each end of the use stands in.
     */
    const from = folderOfFile.get(use.from,);
    const to = folderOfFile.get(use.to,);
    if ((from === pair[0]) && (to === pair[1])) {
      firstToSecond.push(use,);
      continue;
    }
    if ((from === pair[1]) && (to === pair[0]))
      secondToFirst.push(use,);
  }
  return {
    firstToSecond,
    secondToFirst,
  };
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
      return sources.texts.get(join(
        sourceFolder,
        file,
      ),)
        ?? '';
    },
  },);
  /**
   The names the crate's own root is written with in an executable target.
   */
  const libraryName = libraryNameOf({ manifestText, },);
  /**
   Those names besides `crate`, `self` and `super`.
   */
  const crateNames: readonly string[] = libraryName === undefined ? [] : [libraryName,];
  /**
   The release files, which are the files a use is read from and the nodes of every graph.
   */
  const releaseFiles = files.filter(function released(file) {
    return tree.positionOfFile.get(file,)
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
      return tree.positionOfFile.has(file,);
    },)
    .map(function scanned(file) {
      return [
        file,
        scanOf({
          text: sources.texts.get(join(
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
  const placements = placementsIn(await placementDataOf({ root, },),);
  /**
   The folder each release file stands in after the move, and the files no row places.
   */
  const folderOfFile = new Map<string, string>();
  const unplaced: string[] = [];
  for (const file of releaseFiles) {
    /**
     Where the plan puts this file.
     */
    const { row, } = placements.rowOf(file,);
    if (row === undefined) {
      unplaced.push(file,);
      continue;
    }
    folderOfFile.set(
      file,
      folderIdOf({
        crate: row.crate,
        folder: row.folder,
      },),
    );
  }
  /**
   The uses that count: both ends in a folder the placement covers.
   */
  const placedUses: Use[] = [];
  /**
   How many uses named a file no placement covers, and how many named a test-only file.
   */
  let usesNamingAnUnplacedFile = 0;
  let usesNamingATestOnlyFile = 0;
  for (const use of followed.uses) {
    if (!release.has(use.to,)) {
      usesNamingATestOnlyFile += 1;
      continue;
    }
    if ((!folderOfFile.has(use.from,)) || (!folderOfFile.has(use.to,))) {
      usesNamingAnUnplacedFile += 1;
      continue;
    }
    placedUses.push(use,);
  }
  /**
   The loops between files, and the loop each member of one stands in.
   */
  const fileGraph = graphOf({ edges: placedUses.map(function edge(use) {
    return {
      from: use.from,
      to: use.to,
    };
  },), },);
  const fileLoops = loopsOf({ graph: fileGraph, },)
    .map(function counted(files) {
      return {
        size: files.length,
        files,
        usesInside: placedUses.filter(function inside(use) {
          return files.includes(use.from,)
            && files.includes(use.to,);
        },).length,
      };
    },);
  /**
   The loop each file stands in, which tells a pair of folders a change of code ends.
   */
  const loopOfFile = loopMemberOf({ loops: fileLoops.map(function members(loop) {
    return loop.files;
  },), },);
  /**
   The folder graph: one node per folder a release file stands in, and one edge per use between two of them.
   */
  const folderGraph = graphOf({ edges: placedUses
    .filter(function across(use) {
      return folderOfFile.get(use.from,) !== folderOfFile.get(use.to,);
    },)
    .map(function edge(use) {
      return {
        from: folderOfFile.get(use.from,)
          ?? '',
        to: folderOfFile.get(use.to,)
          ?? '',
      };
    },), },);
  const folderLoops = loopsOf({ graph: folderGraph, },)
    .map(function counted(folders) {
      return {
        size: folders.length,
        folders,
        crates: [...new Set(folders.map(function crateOf(folder) {
          return crateOfFolder({ folder, },);
        },)),].toSorted(),
      };
    },);
  /**
   The group of each target folder, when the other round's data stands.
   */
  const groupsText = await readText({ path: join(
    root,
    GROUPS_FILE,
  ), },)
    .catch(function absent() {
      return undefined;
    },);
  const groups = groupsText === undefined ? new Map<string, string>() : groupsIn({ written: JSON.parse(groupsText,) as unknown, },);
  /**
   The folders of the reading's own graph no group names.
   */
  const ungroupedFolders = folderGraph.nodes.filter(function ungrouped(folder) {
    return groupOf({
      groups,
      folder,
    },)
      === undefined;
  },);
  /**
   The group graph, which holds a group per folder the data names one for.
   */
  const groupGraph = graphOf({ edges: groupsText === undefined ? [] : placedUses
    .flatMap(function groupsOfUse(use) {
      /**
       The folder each end of the use stands in.
       */
      const from = folderOfFile.get(use.from,);
      const to = folderOfFile.get(use.to,);
      if ((from === undefined) || (to === undefined))
        return [];
      /**
       The group each end stands in.
       */
      const fromGroup = groupOf({
        groups,
        folder: from,
      },);
      const toGroup = groupOf({
        groups,
        folder: to,
      },);
      if ((fromGroup === undefined) || (toGroup === undefined) || (fromGroup === toGroup))
        return [];
      return [{
        from: fromGroup,
        to: toGroup,
      },];
    },), },);
  const groupLoops = groupsText === undefined
    ? []
    : loopsOf({ graph: groupGraph, },)
      .map(function counted(names) {
        return {
          size: names.length,
          groups: names,
        };
      },);
  /**
   The pairs of folders that use each other, each with what ends it.
   */
  const pairs = mutualPairsOf({ graph: folderGraph, },)
    .map(function ended(pair) {
      /**
       The uses of each direction.
       */
      const both = usesBetween({
        uses: placedUses,
        folderOfFile,
        pair,
      },);
      /**
       The files of the pair, each folder's own.
       */
      const first = releaseFiles.filter(function inFirst(file) {
        return folderOfFile.get(file,) === pair[0];
      },);
      const second = releaseFiles.filter(function inSecond(file) {
        return folderOfFile.get(file,) === pair[1];
      },);
      /**
       The loop between files that holds two of the pair's files, the largest such loop.
       */
      const holding = new Map<string, readonly string[]>();
      for (const file of [
        ...first,
        ...second,
      ]) {
        /**
         The loop this file stands in.
         */
        const loop = loopOfFile.get(file,);
        if (loop === undefined)
          continue;
        holding.set(
          loop.join('\u0000',),
          loop,
        );
      }
      /**
       The first loop two of the pair's files stand in, in the order the loops were found.
       */
      const shared = [...holding.values(),]
        .find(function twoOfThem(loop) {
          return [
            ...first,
            ...second,
          ].filter(function member(file) {
            return loop.includes(file,);
          },).length > 1;
        },);
      if (shared !== undefined) {
        return {
          first: pair[0],
          second: pair[1],
          ends: 'CODE' as const,
          moved: [],
          fileLoop: shared,
          ...both,
        };
      }
      /**
       The fewest files whose move ends the pair.
       */
      const cut = fewestFilesToMove({
        first,
        second,
        uses: [
          ...both.firstToSecond,
          ...both.secondToFirst,
        ],
      },);
      return {
        first: pair[0],
        second: pair[1],
        ends: 'ROW' as const,
        moved: 'moved' in cut ? cut.moved : [],
        fileLoop: [],
        ...both,
      };
    },)
    .toSorted(function codeFirst(one, other) {
      if (one.ends !== other.ends)
        return one.ends === 'CODE' ? -1 : 1;
      if (one.ends === 'ROW' && (one.moved.length !== other.moved.length))
        return one.moved.length - other.moved.length;
      if (one.ends === 'CODE' && (one.fileLoop.length !== other.fileLoop.length))
        return other.fileLoop.length - one.fileLoop.length;
      /**
       The two folders, which break a tie of two equal pairs.
       */
      const oneName = `${one.first}\u0000${one.second}`;
      return oneName.localeCompare(`${other.first}\u0000${other.second}`,);
    },);
  return {
    read: {
      sourceFiles: files.length,
      releaseFiles: releaseFiles.length,
      testOnlyFiles: files.filter(function testOnly(file) {
        return tree.positionOfFile.get(file,)
          ?.testOnly
          === true;
      },).length,
      unreachedFiles: tree.unreached,
      pathsWritten: followed.pathsWritten,
      usesInsideOneFile: followed.usesInsideOneFile,
      targetFolders: folderGraph.nodes.length,
      mutualPairs: pairs.length,
      usesFollowed: followed.uses.length,
      usesNamingAnUnplacedFile,
      usesNamingATestOnlyFile,
    },
    unfollowed: followed.unfollowed,
    fileLoops,
    folderLoops,
    groups: {
      stands: groupsText !== undefined,
      file: GROUPS_FILE,
      ungroupedFolders,
    },
    groupLoops,
    pairs,
    unplaced,
    anyLoop: (fileLoops.length > 0) || (folderLoops.length > 0) || (groupLoops.length > 0)
      || pairs.some(function unended(pair) {
        return (pair.ends === 'ROW') && (pair.moved.length === 0);
      },),
  };
}
