/**
 The steps one reading of the crate's loops takes: where each release file stands after the move, which uses count, the
 loops between files and between folders, the loops between groups, and the pairs of folders that use each other with the
 word that ends each.

 Each step is a function of its own so the reading that calls them reads as the sentence a reader needs, and so a control
 of the unit test can hold one step without the whole walk.

 @module
 */

import { fewestFilesToMove, } from './the-crate-split-loops-folders-cut.ts';
import {
  crateOfFolder,
  folderIdOf,
  groupOf,
  usesBetween,
} from './the-crate-split-loops-folders.ts';
import {
  type Graph,
  graphOf,
} from './the-crate-split-loops-graph-sets.ts';
import {
  loopsOf,
  mutualPairsOf,
} from './the-crate-split-loops-graphs.ts';
import type {
  FileLoop,
  FolderLoop,
  FolderPair,
  GroupLoop,
} from './the-crate-split-loops-reading-shapes.ts';
import type { Use, } from './the-crate-split-loops-uses.ts';

/**
 What one file's placement answers: the folder it stands in after the move, and whether a row places it at all.
 */
export type PlacementAsking = {
  readonly rowOf: (pathUnderSource: string,) => { readonly row?: {
    readonly crate: string;
    readonly folder: string
  } };
};

/**
 Where each release file stands after the move, and the release files no placement row covers.

 @param releaseFiles - the files the release build compiles

 @param placements - the placement reading, in the order the placement README gives

 @returns the folder of each placed file and the files no row places

 @example
 ```ts
 const folders = readFolders({ releaseFiles, placements });
 ```
 */
export function readFolders({
  releaseFiles,
  placements,
}: {
  readonly releaseFiles: readonly string[];
  readonly placements: PlacementAsking;
},): {
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly unplaced: readonly string[]
} {
  /* The IIFE keeps the two accumulators out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function placedFiles(): {
    readonly folderOfFile: ReadonlyMap<string, string>;
    readonly unplaced: readonly string[]
  } {
    /**
     The folder of each file a row places.
     */
    const folderOfFile = new Map<string, string>();
    /**
     The files no row places.
     */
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
    return {
      folderOfFile,
      unplaced,
    };
  })();
}

/**
 The uses that count, and how many named a file no placement covers or a file only tests compile.

 A use counts when both of its ends stand in a folder the placement covers, because a use that lands on a file the move
 does not place says nothing about the folders the move makes.

 @param uses - every use the reading followed

 @param release - the files the release build compiles

 @param folderOfFile - the folder each placed file stands in

 @returns the counting uses and the two counts a reader checks the reading by

 @example
 ```ts
 const counted = countUses({ uses, release, folderOfFile });
 ```
 */
export function countUses({
  uses,
  release,
  folderOfFile,
}: {
  readonly uses: readonly Use[];
  readonly release: ReadonlySet<string>;
  readonly folderOfFile: ReadonlyMap<string, string>;
},): {
  readonly placedUses: readonly Use[];
  readonly usesNamingAnUnplacedFile: number;
  readonly usesNamingATestOnlyFile: number
} {
  /* The IIFE keeps the three accumulators out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function countedUses(): {
    readonly placedUses: readonly Use[];
    readonly usesNamingAnUnplacedFile: number;
    readonly usesNamingATestOnlyFile: number
  } {
    /**
     The uses whose both ends stand in a folder the placement covers.
     */
    const placedUses: Use[] = [];
    /**
     The two counts of uses the graph leaves out.
     */
    const counted = {
      usesNamingAnUnplacedFile: 0,
      usesNamingATestOnlyFile: 0,
    };
    for (const use of uses) {
      if (!release.has(use.to,)) {
        counted.usesNamingATestOnlyFile += 1;
        continue;
      }
      if ((!folderOfFile.has(use.from,)) || (!folderOfFile.has(use.to,))) {
        counted.usesNamingAnUnplacedFile += 1;
        continue;
      }
      placedUses.push(use,);
    }
    return {
      placedUses,
      ...counted,
    };
  })();
}

/**
 The loops between files, each with how many of its own uses stand inside it.

 @param uses - the uses that count

 @returns the loops, the largest first

 @example
 ```ts
 const loops = fileLoopsOf({ uses: placedUses });
 ```
 */
export function fileLoopsOf({ uses, }: {
  readonly uses: readonly Use[];
},): readonly FileLoop[] {
  /**
   The file graph, one edge per use.
   */
  const graph = graphOf({ edges: uses.map(function edge(use) {
    return {
      from: use.from,
      to: use.to,
    };
  },), },);
  return loopsOf({ graph, },)
    .map(function counted(files) {
      return {
        size: files.length,
        files,
        usesInside: uses.filter(function inside(use) {
          return files.includes(use.from,)
            && files.includes(use.to,);
        },)
          .length,
      };
    },);
}

/**
 The folder graph of the move: one node per folder a release file stands in, and one edge per use between two of them.

 @param uses - the uses that count

 @param folderOfFile - the folder each placed file stands in

 @returns the nodes and their edges

 @example
 ```ts
 const graph = folderGraphOf({ uses: placedUses, folderOfFile });
 ```
 */
export function folderGraphOf({
  uses,
  folderOfFile,
}: {
  readonly uses: readonly Use[];
  readonly folderOfFile: ReadonlyMap<string, string>;
},): Graph {
  return graphOf({ edges: uses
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
}

/**
 The loops between target folders, each with the crates its folders belong to.

 @param graph - the folder graph

 @returns the loops, the largest first

 @example
 ```ts
 const loops = folderLoopsOf({ graph: folderGraph });
 ```
 */
export function folderLoopsOf({ graph }: {
  readonly graph: Graph;
},): readonly FolderLoop[] {
  return loopsOf({ graph, },)
    .map(function counted(folders) {
      return {
        size: folders.length,
        folders,
        crates: [...new Set(folders.map(function crateOf(folder) {
          return crateOfFolder({ folder, },);
        },)),].toSorted(),
      };
    },);
}

/**
 The loops between the groups of the target folders.

 @param uses - the uses that count

 @param folderOfFile - the folder each placed file stands in

 @param groups - the group each folder stands in

 @returns the loops between groups, the largest first

 @example
 ```ts
 const loops = groupLoopsOf({ uses: placedUses, folderOfFile, groups });
 ```
 */
export function groupLoopsOf({
  uses,
  folderOfFile,
  groups,
}: {
  readonly uses: readonly Use[];
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly groups: ReadonlyMap<string, string>;
},): readonly GroupLoop[] {
  /**
   The group graph, one edge per use that runs between two groups.
   */
  const graph = graphOf({ edges: uses
    .flatMap(function groupsOfUse(use) {
      /**
       The folder each end of the use stands in.
       */
      const from = folderOfFile.get(use.from,);
      /**
       The folder the use names.
       */
      const to = folderOfFile.get(use.to,);
      if ((from === undefined) || (to === undefined))
        return [];
      /**
       The group each end stands in.
       */
      const fromGroup = groupOf({
        groups,
        folder: from,
      },)
        .group;
      /**
       The group the folder the use names stands in.
       */
      const toGroup = groupOf({
        groups,
        folder: to,
      },)
        .group;
      if ((fromGroup === undefined) || (toGroup === undefined)
        || (fromGroup === toGroup))
        return [];
      return [{
        from: fromGroup,
        to: toGroup,
      },];
    },), },);
  return loopsOf({ graph, },)
    .map(function counted(names) {
      return {
        size: names.length,
        groups: names,
      };
    },);
}

/**
 The pairs of target folders that use each other, each with the uses of both directions and the word that ends it.

 A pair whose files share a loop between files reads `CODE`, because no move of a file of that loop ends it; every other
 pair reads `ROW`, with the fewest files whose move to the other folder leaves no use running both ways.

 @param graph - the folder graph

 @param uses - the uses that count

 @param releaseFiles - the files the release build compiles

 @param folderOfFile - the folder each placed file stands in

 @param loopOfFile - the loop between files each file stands in

 @returns the pairs, the ones a change of code ends first

 @example
 ```ts
 const pairs = pairsOf({ graph, uses, releaseFiles, folderOfFile, loopOfFile });
 ```
 */
export function pairsOf({
  graph,
  uses,
  releaseFiles,
  folderOfFile,
  loopOfFile,
}: {
  readonly graph: Graph;
  readonly uses: readonly Use[];
  readonly releaseFiles: readonly string[];
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly loopOfFile: ReadonlyMap<string, readonly string[]>;
},): readonly FolderPair[] {
  return mutualPairsOf({ graph, },)
    .map(function ended(pair) {
      /**
       The uses of each direction.
       */
      const both = usesBetween({
        uses,
        folderOfFile,
        pair,
      },);
      /**
       The files of the pair, each folder's own.
       */
      const first = releaseFiles.filter(function inFirst(file) {
        return folderOfFile.get(file,) === pair[0];
      },);
      /**
       The files of the pair's second folder.
       */
      const second = releaseFiles.filter(function inSecond(file) {
        return folderOfFile.get(file,) === pair[1];
      },);
      /**
       The loop between files that holds two of the pair's files, when one does.
       */
      const shared = [...new Set([
        ...first,
        ...second,
      ].map(function loopName(file) {
        return (loopOfFile.get(file,)
          ?? []).join('\u0000',);
      },)),]
        .filter(function named(name) {
          return name !== '';
        },)
        .map(function members(name) {
          return name.split('\u0000',);
        },)
        .find(function twoOfThem(loop: readonly string[],) {
          return [
            ...first,
            ...second,
          ].filter(function member(file) {
            return loop.includes(file,);
          },)
            .length
            > 1;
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
        moved: cut.moved,
        fileLoop: [],
        ...both,
      };
    },)
    .toSorted(function codeFirst(
      one: FolderPair,
      other: FolderPair,
    ) {
      if (one.ends !== other.ends)
        return one.ends === 'CODE' ? -1 : 1;
      if ((one.ends === 'ROW') && (one.moved
        .length
        !== other.moved
          .length))
        return one.moved
          .length
          - other.moved
            .length;
      if ((one.ends === 'CODE') && (one.fileLoop
        .length
        !== other.fileLoop
          .length))
        return other.fileLoop
          .length
          - one.fileLoop
            .length;
      /**
       The two folders, which break a tie of two equal pairs.
       */
      return `${one.first}\u0000${one.second}`.localeCompare(`${other.first}\u0000${other.second}`,);
    },);
}
