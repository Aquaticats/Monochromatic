/**
 The Rust crates of this repository as the push checks see them: which folders hold a crate, which crate a changed path
 belongs to, and which crates a change reaches through the dependency graph.

 Each check that looks at Rust crates one by one says which folders are its own, which changed paths it reads and which
 of them also reach the crates that depend on the changed one; this module does the walk they share.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { dependentFoldersOf, } from './ci-push-checks-oxlint-package-selection.ts';
import type { ChangedPaths, } from './ci-push-checks-types.ts';

//region Constants

/**
 The smallest number of parts a crate folder has: `package/<category>/<name>`.
 */
const CRATE_FOLDER_MIN_PARTS = 3;

//endregion Constants

//region Naming a crate folder

/**
 Whether one folder is a crate of this repository's packages: a folder under `package/`, at any depth, that is no fixture
 and no test's own crate.

 @param folder - the candidate folder

 @returns whether it is a crate folder of a package

 @example
 ```ts
 isRustCrateFolder('package/music-player/android-app/rust'); // true
 isRustCrateFolder('package/fy/cli-rust/tests/runner-registry-prefetch'); // false
 ```
 */
export function isRustCrateFolder(folder: string,): boolean {
  /**
   The folder's own parts.
   */
  const parts = folder.split('/',);
  if ((parts.length < CRATE_FOLDER_MIN_PARTS) || (parts[0] !== 'package')) return false;
  if (parts.some(function isEmpty(part: string,): boolean {
    return part === '';
  },)) return false;
  return !parts.some(function isFixture(part: string,): boolean {
    return (part === 'fixtures') || (part === 'tests');
  },);
}

/**
 Folders ordered by path, each once.

 @param folders - the folders

 @returns them sorted

 @example
 ```ts
 orderedCrateFoldersOf(['package/b/core', 'package/a/core', 'package/b/core']); // ['package/a/core', 'package/b/core']
 ```
 */
export function orderedCrateFoldersOf(folders: Iterable<string>,): readonly string[] {
  return [...new Set(folders,),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

//endregion Naming a crate folder

//region Reaching crates from a change

/**
 How far one changed path reaches: nowhere, the crate that holds it, or that crate and every crate depending on it.
 */
export type CrateReach = 'none' | 'crate' | 'crate-and-dependents';

/**
 The crate folder one changed path sits in, the longest one, so a nested crate is selected as itself.

 @param path - repository-relative changed path

 @param folders - the check's crate folders

 @returns the folder, or an empty string when the path sits in none

 @example
 ```ts
 crateFolderOfPath({ path: 'package/a/core/src/lib.rs', folders: ['package/a/core'] }); // 'package/a/core'
 ```
 */
function crateFolderOfPath({
  path,
  folders,
}: {
  readonly path: string;
  readonly folders: readonly string[];
},): string {
  /**
   Every folder of the check that holds the path.
   */
  const holding = folders.filter(function holdsPath(folder: string,): boolean {
    return path.startsWith(`${folder}/`,);
  },);
  return holding.reduce(
    function longest(
      held: string,
      folder: string,
    ): string {
      return folder.length > held.length ? folder : held;
    },
    '',
  );
}

/**
 Every crate folder that depends on one folder, directly or through other crates, that folder included.

 @param folder - the changed crate folder

 @param dependents - reverse dependency map

 @param cargoFolders - every folder that holds a crate, which the walk follows

 @returns the folder and every crate depending on it

 @example
 ```ts
 withDependentCratesOf({ folder: 'package/logger/core', dependents, cargoFolders });
 ```
 */
function withDependentCratesOf({
  folder,
  dependents,
  cargoFolders,
}: {
  readonly folder: string;
  readonly dependents: ReadonlyMap<string, readonly string[]>;
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   The folders seen so far, in the order they were reached.
   */
  const seen = new Set<string>([folder,],);
  /**
   The folders still to follow.
   */
  const stack = [folder,];
  while (stack.length > 0) {
    /**
     The folder at the top of the stack, taken off so it is never followed twice.
     */
    const current = stack.pop() ?? '';
    for (const dependent of dependents.get(current,) ?? []) {
      if (seen.has(dependent,)) continue;
      if (!cargoFolders.has(dependent,)) continue;
      seen.add(dependent,);
      stack.push(dependent,);
    }
  }
  return [...seen,];
}

/**
 The crates one range of changes reaches: the crates the changed paths sit in, the crates depending on those a path says
 it reaches that far, and the red ones. Only folders the check counts as its own are answered.

 @param changed - the changed paths of the range

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param redPackages - crates the last record said were red

 @param isOwnCrate - whether one folder is a crate this check looks at

 @param reachOf - how far one changed path reaches

 @returns the crate folders, ordered

 @example
 ```ts
 reachedCratesOf({ changed, graph, cargoFolders, redPackages: [], isOwnCrate, reachOf });
 ```
 */
export function reachedCratesOf({
  changed,
  graph,
  cargoFolders,
  redPackages,
  isOwnCrate,
  reachOf,
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly redPackages: readonly string[];
  readonly isOwnCrate: (folder: string,) => boolean;
  readonly reachOf: (path: string,) => CrateReach;
},): readonly string[] {
  /**
   The check's own crates.
   */
  const ownCrates = [...cargoFolders,].filter(isOwnCrate,);
  /**
   The reverse dependency map, read once for this selection.
   */
  const dependents = dependentFoldersOf(graph,);
  /**
   The folders selected because something they read changed, or because they were still red.
   */
  const selected = new Set<string>(redPackages,);
  for (const path of changed.paths) {
    /**
     How far this path reaches.
     */
    const reach = reachOf(path,);
    if (reach === 'none') continue;
    /**
     The crate folder this changed path belongs to, when it belongs to one.
     */
    const folder = crateFolderOfPath({
      path,
      folders: ownCrates,
    },);
    if (folder === '') continue;
    if (reach === 'crate') {
      selected.add(folder,);
      continue;
    }
    for (const affected of withDependentCratesOf({
      folder,
      dependents,
      cargoFolders,
    },)) selected.add(affected,);
  }
  return orderedCrateFoldersOf([...selected,].filter(isOwnCrate,),);
}

//endregion Reaching crates from a change
