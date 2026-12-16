/**
 The tree's facts about a crate, and each source folder's files as the mover's own walk reads them.

 `the-crate-split-rounds-left-placements.ts` is this module's public surface and re-exports `placementTreeOf` from here.

 A placement is read against two kinds of fact that the plan's data does not hold: the modules standing in each source
 folder, which the split rule joins, and the `#[path]` line of each declared file, which names a sidecar's subject. Both
 are read from the tree a round has already walked, so no file is read twice, and the walk's own texts answer them.

 Two lists of a folder's files are answered, and the mover needs both: a folder's own files, which is what a sidecar's
 subject is looked for in, and the folder's own files with every file below it, which is what the move's own walk of that
 folder reads (`readSourceFiles` in `bin/native-source-folder-placement.ts`).

 Unapproved and non-final: the owner declares completion.
 */
import {
  type SourceFile,
  moduleOfFile,
  pathDeclarationsIn,
} from './native-source-folder-placement.ts';
import type {
  CrateSources,
} from './the-crate-split-rounds-left-reading.ts';
import {
  isSidecar,
  type Declaration,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  modulesStandingInEachFolderOf,
} from './the-crate-split-rounds-left-modules-standing-in-each-folder.ts';
import {
  subjectsOfSidecars,
} from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import type {
  PlacementTree,
} from './the-crate-split-rounds-left-what-a-placing-is-handed.ts';

//region The tree's facts

/**
 The tree's facts about a crate, read from the sources a round has already walked.

 @param sources - every file of the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the modules standing in each folder, each declared file's declaring file and module name by its path under
 `src`, and every source's path under that root

 @example
 ```ts
 const tree = placementTreeOf({ sources, sourceRoot });
 ```
 */
export function placementTreeOf({
  sources,
  sourceRoot,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): PlacementTree {
  /**
   Each source's path under the crate's `src` folder, keyed by the source's absolute path.
   */
  const underOf = new Map<string, string>();
  for (const file of sources.sources) {
    underOf.set(
      file,
      nameInTree({
        root: sourceRoot,
        path: file,
      },),
    );
  }
  /**
   Each declared file's declaring file, by the same reading round 7 asks, keyed by the path under `src` a placement names
   both of them with.
   */
  const subjects = new Map<string, Declaration>();
  for (const [declared, declaration] of subjectsOfSidecars({
    sources,
    underOf,
  },)) {
    /**
     The declared file's own path under `src`.
     */
    const under = underOf.get(declared,);
    if (under !== undefined) {
      subjects.set(
        under,
        declaration.module === undefined
          ? { declaringFile: underOf.get(declaration.declaringFile,)
            ?? '', }
          : {
            declaringFile: underOf.get(declaration.declaringFile,)
              ?? '',
            module: declaration.module,
          },
      );
    }
  }
  /**
   Every `#[path]` line of the crate's sources, read from the texts this walk has already read: the mover names a
   sidecar's subject by this map, and one parser serves the tree and the move.
   */
  const declarers: ReadonlyMap<string, readonly string[]> = pathDeclarationsIn({
    files: sources.sources
      .map(function oneSource(source: string): {
        readonly path: string;
        readonly text: string
      } {
        return {
          path: underOf.get(source,) ?? '',
          text: sources.texts
            .get(source,)
            ?? '',
        };
      },),
  },);
  return {
    standing: modulesStandingInEachFolderOf({
      sources,
      sourceRoot,
    },),
    subjects,
    paths: new Set(underOf.values(),),
    sources,
    sourceRoot,
    declarers,
  };
}

//endregion

//region Each source folder's files

/**
 Each source folder's files, as the mover's rule reads them: its path under `src`, its module, its text, whether it is a
 sidecar and whether the crate's manifest names it a test target's root.

 The walk is the tree's own, so no file is read twice, and the manifest's roots are the data's own reading of the crate's
 `Cargo.toml`.

 Two lists are answered, keyed the same way. The first holds a folder's own files, which is what a sidecar's subject is
 looked for in. The second holds the folder's own files and every file below it, which is what the move's own walk of that
 folder reads (`readSourceFiles` in `bin/native-source-folder-placement.ts`): an index's `mod` lines may declare a folder
 below it, and only a file below it says where that index's declarations land.

 @param tree - the tree's facts, whose walk and declarations the files are built from

 @param testTargets - the roots of the crate's test targets, as their paths under `src/`

 @returns each folder's own files and the files of it and every folder below it, keyed by the folder's path under `src`,
 the crate's root being the empty text

 @example
 ```ts
 const files = filesOfEachFolderOf({ tree, testTargets: data.testTargets ?? new Set() });
 ```
 */
export function filesOfEachFolderOf({
  tree,
  testTargets,
}: {
  readonly tree: PlacementTree;
  readonly testTargets: ReadonlySet<string>;
},): {
  readonly own: ReadonlyMap<string, readonly SourceFile[]>;
  readonly below: ReadonlyMap<string, readonly SourceFile[]>;
} {
  /**
   Each folder's files.
   */
  const files = new Map<string, SourceFile[]>();
  for (const source of tree.sources
    .sources) {
    /**
     The file's path under the crate's `src` folder, which the mover names it by.
     */
    const under = nameInTree({
      root: tree.sourceRoot,
      path: source,
    },);
    /**
     The module the file declares.
     */
    const module = moduleOfFile({ file: source, },);
    /**
     The folder the file stands in, as its path under the crate's `src` folder.
     */
    const named = under.includes('/',) ? under.slice(
      0,
      under.lastIndexOf('/',),
    ) : '';
    /**
     The file as the mover's rule reads it.
     */
    const one: SourceFile = {
      path: under,
      module,
      text: tree.sources
        .texts
        .get(source,)
        ?? '',
      sidecar: isSidecar({ pathUnderSource: under, },),
      testTarget: testTargets.has(under,),
      declaredBy: tree.declarers
        .get(`${module}.rs`,)
        ?? [],
    };
    /**
     The files already read of that folder.
     */
    const held: SourceFile[] = files.get(named,)
      ?? [];
    held.push(one,);
    files.set(
      named,
      held,
    );
  }
  /**
   Each folder, and every folder above it, which the mover's walk of that folder reads its files from. Every list is a list
   of its own: the folder's own files are the reading a sidecar's subject is looked for in, and a folder's list must not
   grow with the files below it.
   */
  const heldByEveryAncestor = new Map<string, SourceFile[]>();
  for (const [folder, held] of files) {
    heldByEveryAncestor.set(
      folder,
      [...held,],
    );
  }
  for (const [folder, own] of files) {
    /**
     The folder the walk would read this folder's files from, built one segment at a time: every folder above this one
     stands at the segments before its last, and the crate's own root stands above the first.
     */
    let above = '';
    for (const segment of folder === '' ? [] : folder.split('/',)) {
      /**
       The files that folder holds, this folder's own among them.
       */
      const withBelow: SourceFile[] = heldByEveryAncestor.get(above,)
        ?? [];
      withBelow.push(...own,);
      heldByEveryAncestor.set(
        above,
        withBelow,
      );
      above = above === '' ? segment : `${above}/${segment}`;
    }
  }
  return {
    own: filesInTheWalksOrder({ lists: files, },),
    below: filesInTheWalksOrder({ lists: heldByEveryAncestor, },),
  };
}

/**
 One set of file lists, each in the order the tree's walk reads it.

 The order is the tree's own and not the order a map was built in, so a reading that walks a folder reads its files as the
 move's walk of that folder does.

 @param lists - the lists, keyed by the folder's path under `src`

 @returns the lists, each sorted by the file's path

 @example
 ```ts
 const lists = filesInTheWalksOrder({ lists });
 ```
 */
function filesInTheWalksOrder({ lists, }: {
  readonly lists: ReadonlyMap<string, readonly SourceFile[]>;
},): ReadonlyMap<string, readonly SourceFile[]> {
  /**
   The lists in the walk's order.
   */
  const ordered = new Map<string, readonly SourceFile[]>();
  for (const [folder, held] of lists) {
    ordered.set(
      folder,
      sortedByPath({ files: held, },),
    );
  }
  return ordered;
}

/**
 One folder's files, in the order the tree's walk reads them.

 @param files - the folder's files

 @returns the same files, sorted by the path each stands at

 @example
 ```ts
 const sorted = sortedByPath({ files });
 ```
 */
function sortedByPath({ files, }: {
  readonly files: readonly SourceFile[];
},): readonly SourceFile[] {
  return files.toSorted(function byPath(
    left,
    right,
  ): number {
    return left.path < right.path ? -1 : (left.path > right.path ? 1 : 0);
  },);
}

//endregion
