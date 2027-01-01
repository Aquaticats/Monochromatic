/**
 Which packages one range reaches: the changed ones, those that read a changed package, and the shared inputs that reach
 every package. Linting the changed packages and testing them both select this way.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackageTestFileSelections, } from './ci-push-checks-package-tests-file-selection.ts';
import {
  isPackageFolder,
  PACKAGE_FILE_PATH_MIN_PARTS,
  PACKAGE_FOLDER_PART_COUNT,
} from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading the changed paths

/**
 The changed paths that match some shared input patterns, each once, ordered by path.

 @param paths - the changed paths of a range

 @param patterns - the shared inputs of one check

 @returns the changed paths that count as shared, ordered by path

 @example
 ```ts
 sharedPathsAmong({ paths: ['pants.toml', 'README.md'], patterns: ['pants.toml'] }); // ['pants.toml']
 ```
 */
export function sharedPathsAmong({
  paths,
  patterns,
}: {
  readonly paths: Iterable<string>;
  readonly patterns: readonly string[];
},): readonly string[] {
  return [...new Set([...paths,].filter(function isShared(path: string,): boolean {
    return isAmongSharedPaths({
      path,
      patterns,
    },);
  },),),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

/**
 Whether one changed path is one of some shared inputs: a pattern ending in a folder separator holds every path under that
 folder, one ending in a star every path that starts with what precedes it, and any other pattern one path.

 @param path - repository-relative path

 @param patterns - the shared inputs

 @returns whether the path is one of them

 @example
 ```ts
 isAmongSharedPaths({ path: 'oxlint.config.ts', patterns: ['oxlint.config.ts'] }); // true
 ```
 */
export function isAmongSharedPaths({
  path,
  patterns,
}: {
  readonly path: string;
  readonly patterns: readonly string[];
},): boolean {
  return patterns.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('/',)) return path.startsWith(pattern,);
    if (pattern.endsWith('*',)) {
      /**
       The path the wildcard pattern starts with, without its trailing star.
       */
      const prefix = pattern.slice(
        0,
        -1,
      );
      return path.startsWith(prefix,);
    }
    return path === pattern;
  },);
}

/**
 The package folder one changed path sits in, or nothing when it sits outside every package folder.

 @param path - repository-relative path

 @returns `package/<category>/<name>`, or nothing

 @example
 ```ts
 folderOfChangedPath('package/logger/core/src/wait.ts'); // 'package/logger/core'
 ```
 */
function folderOfChangedPath(path: string,): Absence<string> {
  /**
   The path's own parts.
   */
  const parts = path.split('/',);
  if ((parts.length < PACKAGE_FILE_PATH_MIN_PARTS) || (parts[0] !== 'package')) return NOTHING_FOUND;
  /**
   The three leading parts, which name the package folder.
   */
  const folder = parts.slice(
    0,
    PACKAGE_FOLDER_PART_COUNT,
  )
    .join('/',);
  return isPackageFolder(folder,) ? present(folder,) : NOTHING_FOUND;
}

/**
 The package folders some changed paths sit in, each once.

 @param paths - repository-relative paths

 @returns each package folder that holds one of them

 @example
 ```ts
 changedFoldersOf(['package/a/core/src/index.ts', 'README.md']); // ['package/a/core']
 ```
 */
export function changedFoldersOf(paths: Iterable<string>,): readonly string[] {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const path of paths) {
    /**
     The package folder this path belongs to, when it belongs to one.
     */
    const folder = folderOfChangedPath(path,);
    if (folder.present) folders.add(folder.value,);
  }
  return [...folders,];
}

//endregion Reading the changed paths

//region Following who reads a changed package

/**
 Every package folder that declares one folder as a dependency, directly or through another folder.

 @param graph - the dependency graph of the commit under test

 @returns a map from a folder to the folders that read it

 @example
 ```ts
 dependentFoldersOf(graph).get('package/logger/core'); // ['package/consumer/core']
 ```
 */
export function dependentFoldersOf(graph: DependencyGraph,): ReadonlyMap<string, readonly string[]> {
  /**
   Every folder that declares another, in the order the graph lists them.
   */
  const dependents = new Map<string, string[]>();
  for (const [folder, declares,] of graph.declares) {
    for (const dependency of declares) {
      /**
       The list of folders that already depend on this one.
       */
      const list = dependents.get(dependency,);
      if (list === undefined) dependents.set(
        dependency,
        [folder,],
      );
      else if (!list.includes(folder,)) list.push(folder,);
    }
  }
  return dependents;
}

/**
 Some folders and every folder that reads one of them, directly or through another folder.

 @param folders - the changed package folders

 @param graph - the dependency graph of the commit under test

 @returns the folders and their dependents, each once

 @example
 ```ts
 withDependentsOf({ folders: ['package/logger/core'], graph });
 ```
 */
export function withDependentsOf({
  folders,
  graph,
}: {
  readonly folders: readonly string[];
  readonly graph: DependencyGraph;
},): ReadonlySet<string> {
  /**
   The reverse dependency map, read once for this walk.
   */
  const dependents = dependentFoldersOf(graph,);
  /**
   The folders seen so far, in the order they were reached.
   */
  const seen = new Set<string>(folders,);
  /**
   The folders still to follow.
   */
  const stack = [...seen,];
  while (stack.length > 0) {
    /**
     The folder at the top of the stack, taken off so it is never followed twice.
     */
    const current = stack.pop() ?? '';
    for (const dependent of dependents.get(current,) ?? []) {
      if (seen.has(dependent,)) continue;
      seen.add(dependent,);
      stack.push(dependent,);
    }
  }
  return seen;
}

//endregion Following who reads a changed package

//region Selecting the packages of one push

/**
 The packages one run selected.
 */
export type PackageSelection = {
  /**
   Whether every package is selected, in which case {@link packages} is empty.
   */
  readonly all: boolean;
  /**
   The selected package folders, ordered, when {@link all} is false.
   */
  readonly packages: readonly string[];
  /**
   Why every package is selected, when that is more exact than the check's own words.
   */
  readonly reason?: string;
  /**
   A sentence a reason line adds for a selection less than every package.
   */
  readonly note?: string;
  /**
   The unit test files each selected package runs, when a check narrows them.
   */
  readonly testFiles?: PackageTestFileSelections;
};

/**
 Some package folders, ordered by path.

 @param folders - the folders, in any order and with repeats

 @returns each folder once, ordered

 @example
 ```ts
 orderedFoldersOf(['package/b/core', 'package/a/core']); // ['package/a/core', 'package/b/core']
 ```
 */
export function orderedFoldersOf(folders: Iterable<string>,): readonly string[] {
  return [...new Set(folders,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

//endregion Selecting the packages of one push
