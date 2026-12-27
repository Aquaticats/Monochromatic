/**
 What the root `BUILD` and each crate's `BUILD` declare a Rust test reads outside its package, and the crates that a
 Cargo `path` entry makes depend on another crate.

 @module
 */

import { posix, } from 'node:path';

import {
  closureInputsOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  manifestGraphOf,
  type DependencyGraph,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
import type { RootDeclarations, } from './ci-push-checks-package-tests-declared-inputs.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { CRATE_TEST_EXTRA_READS, } from './ci-push-checks-rust-tests-extra-reads.data.ts';
import { packageFolderOf, } from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';

//region Shapes

/**
 What one checkout declares for its Rust crate tests.
 */
export type RustDeclarations = {
  /**
   What the root `BUILD` declares.
   */
  readonly declared: RootDeclarations;
  /**
   Each package folder's `BUILD` file text.
   */
  readonly buildTexts: ReadonlyMap<string, string>;
  /**
   The root `BUILD` file's text.
   */
  readonly rootBuildText: string;
  /**
   The folder of every crate, where its `Cargo.toml` sits.
   */
  readonly cargoFolders: ReadonlySet<string>;
  /**
   The dependency graph of the crates' `path =` entries.
   */
  readonly cargoGraph: DependencyGraph;
  /**
   Every tracked path of the tree.
   */
  readonly tracked: ReadonlySet<string>;
};

//endregion Shapes

//region Loading

/**
 Loads the declarations that start a Rust crate's tests.

 @param tree - the checkout

 @param rootBuildText - the root `BUILD` file's text

 @param declared - what the root `BUILD` declares

 @returns the crate declarations, empty when a planted tree holds none

 @example
 ```ts
 await rustDeclarationsOf({ tree, rootBuildText: '', declared });
 ```
 */
export async function rustDeclarationsOf({
  tree,
  rootBuildText,
  declared,
}: {
  readonly tree: CheckoutTree;
  readonly rootBuildText: string;
  readonly declared: RootDeclarations;
},): Promise<RustDeclarations> {
  /**
   The package folders' `BUILD` files and the crates' manifests.
   */
  const [buildTexts, cargoTexts,] = await Promise.all([
    textsOf({
      tree,
      paths: tree.paths
        .filter(function isABuild(path: string,): boolean {
          return path.startsWith('package/',) && (posix.basename(path,) === 'BUILD');
        },),
    },),
    textsOf({
      tree,
      paths: tree.paths
        .filter(function isACargoManifest(path: string,): boolean {
          return path.startsWith('package/',) && (posix.basename(path,) === 'Cargo.toml');
        },),
    },),
  ],);
  /**
   Each package folder's `BUILD` text.
   */
  const byFolder = new Map([...buildTexts,].map(function entryOf([path, text,]: readonly [
    string,
    string,
  ],): readonly [
    string,
    string,
  ] {
    return [
      posix.dirname(path,),
      text,
    ];
  },),);
  /**
   The crates' manifests.
   */
  const cargoManifests: ManifestFile[] = [...cargoTexts,].map(function manifestOf([path, text,]: readonly [
    string,
    string,
  ],): ManifestFile {
    return {
      path,
      text,
    };
  },);
  return {
    declared,
    buildTexts: byFolder,
    rootBuildText,
    cargoFolders: new Set(cargoManifests.map(function folderOf(manifest,): string {
      return posix.dirname(manifest.path,);
    },),),
    cargoGraph: manifestGraphOf(cargoManifests,),
    tracked: new Set(tree.paths,),
  };
}

//endregion Loading

//region What one crate declares

/**
 The folder of the crate a Rust test belongs to: the nearest ancestor holding a `Cargo.toml`, else its package folder.

 @param testFile - the test's path

 @param folder - the test's package folder

 @param cargoFolders - every crate folder

 @returns the crate's folder

 @example
 ```ts
 crateFolderOf({ testFile: 'package/a/b/tests/x.rs', folder: 'package/a/b', cargoFolders: new Set(['package/a/b']) });
 ```
 */
export function crateFolderOf({
  testFile,
  folder,
  cargoFolders,
}: {
  readonly testFile: string;
  readonly folder: string;
  readonly cargoFolders: ReadonlySet<string>;
},): string {
  for (
    let at = posix.dirname(testFile,);
    at.startsWith('package/',) || (at === 'package');
    at = posix.dirname(at,)
  ) {
    if (cargoFolders.has(at,)) return at;
    /**
     The folder above.
     */
    const above = posix.dirname(at,);
    if (above === at) break;
  }
  return folder;
}

/**
 Whether a target starts a crate's tests.

 @param name - the target's name

 @param target - the target

 @returns whether the target runs the crate's tests

 @example
 ```ts
 isCrateTestTarget({ name: 'test', target });
 ```
 */
function isCrateTestTarget({
  name,
  target,
}: {
  readonly name: string;
  readonly target: BuildTarget;
},): boolean {
  if ((name === 'test')
    || (name === 'test.unit')
    || (name === 'test.wayland')
    || (name === 'test.push-check')) return true;
  if (!name.startsWith('test.',)) return false;
  if (target.runnable === '//:cargo') return true;
  /**
   The target's own text.
   */
  const targetText = target.text;
  if (targetText.includes('nextest',)) return true;
  return targetText.includes('cargo test',);
}

/**
 Every path pattern outside a crate that starts its tests: its test target's closure, what the root `BUILD` declares and
 the crate's extra reads.

 @param declarations - the loaded declarations

 @param folder - the test's package folder

 @param crateFolder - the crate's folder

 @returns the patterns

 @example
 ```ts
 rustDeclaredPatternsOf({ declarations, folder: 'package/a/b', crateFolder: 'package/a/b' });
 ```
 */
export function rustDeclaredPatternsOf({
  declarations,
  folder,
  crateFolder,
}: {
  readonly declarations: RustDeclarations;
  readonly folder: string;
  readonly crateFolder: string;
},): readonly string[] {
  /**
   The `BUILD` folders whose test targets start the crate's tests.
   */
  const buildFolders = crateFolder === folder ? [folder,] : [
    crateFolder,
    folder,
  ];
  /**
   Each folder's targets, read once.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   Reads one folder's targets.

   @param named - the folder

   @returns its targets

   @example
   ```ts
   targetsOf('package/a/b');
   ```
   */
  function targetsOf(named: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets held from an earlier read.
     */
    const held = parsed.get(named,);
    if (held !== undefined) return held;
    /**
     The folder's own text, when the tree holds one.
     */
    const fileText = declarations.buildTexts
      .get(named,);
    /**
     The text of the folder's file, empty when it holds none.
     */
    const text = named === ''
      ? declarations.rootBuildText
      : (fileText ?? '');
    /**
     Its targets.
     */
    const targets = targetsIn(text,);
    parsed.set(
      named,
      targets,
    );
    return targets;
  }
  /**
   Every path pattern the test targets and the root declare.
   */
  const patterns: string[] = [];
  for (const buildFolder of buildFolders) {
    /**
     The targets of this folder's file.
     */
    const targets = targetsOf(buildFolder,);
    /**
     The names of the targets that start tests.
     */
    const names = [...targets.entries(),]
      .filter(function isTest([name, target,]: readonly [
        string,
        BuildTarget,
      ],): boolean {
        return isCrateTestTarget({
          name,
          target,
        },);
      },)
      .map(function nameOf([name,]: readonly [
        string,
        BuildTarget,
      ],): string {
        return name;
      },);
    if (names.length === 0) continue;
    try {
      patterns.push(...closureInputsOf({
        starts: names.map(function startOf(name: string,) {
          return {
            folder: buildFolder,
            name,
          };
        },),
        targetsOf,
      },),);
    }
    catch (error) {
      // A target that another package's BUILD file declares outside the tracked tree adds no pattern here.
      /**
       The error's text.
       */
      const message = String(error,);
      if (!message.includes('no target',)) throw error;
    }
  }
  /**
   The package's part of the root target names.
   */
  const key = folder.replaceAll(
    '/',
    '_',
  );
  /**
   What the root file declares.
   */
  const {
    declared,
  } = declarations;
  /**
   The package's declared external inputs.
   */
  const external = declared.external
    .get(key,)
    ?? [];
  /**
   The package's declared workspace sources.
   */
  const workspaceSources = declared.workspaceSources
    .get(key,)
    ?? [];
  /**
   The root and tool inputs every test is given.
   */
  const {
    rootInputs,
    toolInputs,
  } = declared;
  return [...new Set([
    ...patterns,
    ...external,
    ...workspaceSources,
    ...rootInputs,
    ...toolInputs,
    ...CRATE_TEST_EXTRA_READS[crateFolder] ?? [],
    ...CRATE_TEST_EXTRA_READS[folder] ?? [],
  ],),];
}

/**
 The package folder a candidate path belongs to, for Cargo path dependency matching.

 @param candidate - the path

 @param isFolder - whether it names a folder

 @returns the package folder, or an empty text for a path outside every package

 @example
 ```ts
 packageFolderOfPath({ candidate: 'package/a/b/src/x.rs', isFolder: false }); // 'package/a/b'
 ```
 */
function packageFolderOfPath({
  candidate,
  isFolder,
}: {
  readonly candidate: string;
  readonly isFolder: boolean;
},): string {
  return packageFolderOf(isFolder ? `${candidate}/x` : candidate,);
}

/**
 Whether a crate reaches another package folder through Cargo `path =` entries, directly or through other crates.

 @param start - the crate's package folder

 @param target - the candidate's package folder

 @param graph - the crate dependency graph

 @returns whether the crate depends on that package

 @example
 ```ts
 cargoReaches({ start: 'package/a/cli', target: 'package/b/core', graph });
 ```
 */
function cargoReaches({
  start,
  target,
  graph,
}: {
  readonly start: string;
  readonly target: string;
  readonly graph: DependencyGraph;
},): boolean {
  /**
   The folders already visited.
   */
  const seen = new Set<string>();
  /**
   The folders still to follow.
   */
  const pending = [start,];
  while (pending.length > 0) {
    /**
     The next folder.
     */
    const next = pending.pop() ?? '';
    /**
     The folders this folder declares.
     */
    const declaredFolders = graph.declares
      .get(next,)
      ?? [];
    for (const dependency of declaredFolders) {
      if (seen.has(dependency,)) continue;
      if (dependency === target) return true;
      seen.add(dependency,);
      pending.push(dependency,);
    }
  }
  return false;
}

/**
 Whether a declaration covers one candidate path, including a folder whose files one pattern names and a file in a
 Cargo path dependency.

 @param declarations - the loaded declarations

 @param patterns - the paths this crate declares

 @param folder - the test's package folder

 @param crateFolder - the crate's folder

 @param candidate - the path the test names

 @param isFolder - whether the path names a folder

 @returns whether some declaration covers it

 @example
 ```ts
 rustDeclaredPathOf({ declarations, patterns: [], folder: 'package/a/b', crateFolder: 'package/a/b', candidate: 'package/c/d/x', isFolder: false });
 ```
 */
export function rustDeclaredPathOf({
  declarations,
  patterns,
  folder,
  crateFolder,
  candidate,
  isFolder,
}: {
  readonly declarations: RustDeclarations;
  readonly patterns: readonly string[];
  readonly folder: string;
  readonly crateFolder: string;
  readonly candidate: string;
  readonly isFolder: boolean;
},): boolean {
  if (isFolder) {
    /**
     Whether any tracked file under the folder is declared.
     */
    const covered = [...declarations.tracked,]
      .filter(function isUnder(path: string,): boolean {
        return path.startsWith(`${candidate}/`,);
      },)
      .some(function isDeclared(path: string,): boolean {
        return anyPathMatches({
          path,
          patterns,
        },);
      },);
    if (covered) return true;
  }
  else if (anyPathMatches({
    path: candidate,
    patterns,
  },)) return true;
  /**
   The candidate's package folder.
   */
  const targetFolder = packageFolderOfPath({
    candidate,
    isFolder,
  },);
  if (targetFolder === '') return false;
  if (targetFolder === folder) return false;
  if (targetFolder === crateFolder) return false;
  /**
   The crate's package folder, which is the graph's node.
   */
  const start = packageFolderOf(`${crateFolder}/x`,);
  return cargoReaches({
    start,
    target: targetFolder,
    graph: declarations.cargoGraph,
  },);
}

//endregion What one crate declares
