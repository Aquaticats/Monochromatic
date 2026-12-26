/**
 Cases for the package tests check's import-graph selection: the changed package itself, the packages that import a
 changed file directly or through other files, the task, tsconfig, built-path and declared-read edges, and the present
 rule fallback for a package whose imports or manifest cannot be trusted.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  declaredReadersOf,
  importGraphOf,
  manifestFallbackFoldersOf,
  manifestFallbackOf,
  narrowedFoldersOf,
  type DependencyGraph,
  type ImportGraph,
  type PackageTestTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 One package's test target, with only the edges a case names.

 @param folder - the package folder

 @param options - its task and tsconfig edges

 @returns the target

 @example
 ```ts
 targetOf('package/a/core');
 ```
 */
function targetOf(
  folder: string,
  options: {
    readonly taskDependencyFolders?: readonly string[];
    readonly tsconfigFolders?: readonly string[];
  } = {},
): PackageTestTarget {
  return {
    folder,
    unitTestTask: `//${folder}:test.unit`,
    typeCheckTask: '',
    testTasks: [],
    taskDependencyFolders: options.taskDependencyFolders ?? [],
    tsconfigFolders: options.tsconfigFolders ?? [],
    outsideReads: [],
    namedFileReads: [],
  };
}

/**
 The test targets of a fixture set of folders.

 @param folders - the package folders

 @returns the tested map, each target with no extra edge

 @example
 ```ts
 testedOf(['package/a/core', 'package/b/core']);
 ```
 */
function testedOf(folders: readonly string[],): ReadonlyMap<string, PackageTestTarget> {
  return new Map(folders.map(function entryOf(folder: string,) {
    return [folder, targetOf(folder,),] as const;
  },),);
}

/**
 The dependency graph of a fixture, with the manifest edges a case names.

 @param declares - each folder's declared folders

 @returns the graph

 @example
 ```ts
 dependencyGraphOf({ 'package/b/core': ['package/a/core'] });
 ```
 */
function dependencyGraphOf(declares: Readonly<Record<string, readonly string[]>>,): DependencyGraph {
  /**
   Every folder and its dependencies as entries.
   */
  const entries = Object.entries(declares,)
    .map(function normalized([folder, dependencies,],) {
      return [folder, dependencies,] as const;
    },);
  return {
    folderOfName: new Map(),
    declares: new Map(entries,),
  };
}

/**
 A fixture import graph with the edges a case names.

 @param options - the file importers and package built-path readers

 @returns the graph

 @example
 ```ts
 importGraphOfEdges({ importersOf: { 'package/a/core/src/helper.ts': ['package/b/core/src/user.ts'] } });
 ```
 */
function importGraphOfEdges({
  importersOf = {},
  builtPathReadersOf = {},
  literalPathNamingPackagesOf = {},
  unparseablePackages = [],
  unresolvedPackages = [],
  unreadableManifestFolders = [],
}: {
  readonly importersOf?: Readonly<Record<string, readonly string[]>>;
  readonly builtPathReadersOf?: Readonly<Record<string, readonly string[]>>;
  readonly literalPathNamingPackagesOf?: Readonly<Record<string, readonly string[]>>;
  readonly unparseablePackages?: readonly string[];
  readonly unresolvedPackages?: readonly string[];
  readonly unreadableManifestFolders?: readonly string[];
},): ImportGraph {
  return {
    paths: new Set(),
    importsOf: new Map(),
    importersOf: new Map(Object.entries(importersOf,),),
    builtPathReadersOf: new Map(Object.entries(builtPathReadersOf,),),
    literalPathNamingPackagesOf: new Map(Object.entries(literalPathNamingPackagesOf,),),
    unparseablePackages: new Set(unparseablePackages,),
    unresolvedPackages: new Set(unresolvedPackages,),
    unreadableManifestFolders: new Set(unreadableManifestFolders,),
  };
}

/**
 The check's package set for a fixture tree, with manifest edges and task edges.

 @param declares - each folder's manifest dependencies

 @returns the dependency graph

 @example
 ```ts
 graphOf({ 'package/b/core': ['package/a/core'] });
 ```
 */
const GRAPH_A_TO_B: DependencyGraph = dependencyGraphOf({
  'package/b/core': ['package/a/core',],
  'package/c/core': ['package/b/core',],
},);

/**
 The changed package's own file tree: `b/core` imports `a/core`'s helper, `c/core` imports `b/core`.
 */
const TREE = importGraphOf({
  paths: [
    'package/a/core/package.json',
    'package/a/core/src/index.ts',
    'package/a/core/src/helper.ts',
    'package/a/core/src/helper.unit.test.ts',
    'package/a/core/README.md',
    'package/b/core/package.json',
    'package/b/core/src/index.ts',
    'package/b/core/src/user.ts',
    'package/c/core/package.json',
    'package/c/core/src/index.ts',
  ],
  manifests: [
    {
      path: 'package/a/core/package.json',
      text: JSON.stringify({
        name: '@scope/a',
        exports: {
          '.': './src/index.ts',
          './ts/*': './src/*',
        },
      },),
    },
    {
      path: 'package/b/core/package.json',
      text: JSON.stringify({
        name: '@scope/b',
        exports: { '.': './src/index.ts', },
      },),
    },
    {
      path: 'package/c/core/package.json',
      text: JSON.stringify({
        name: '@scope/c',
        exports: { '.': './src/index.ts', },
      },),
    },
  ],
  texts: new Map<string, string>([
    ['package/a/core/src/index.ts', 'export const a = 1;\n',],
    ['package/a/core/src/helper.ts', 'export const helper = 1;\n',],
    ['package/a/core/src/helper.unit.test.ts', 'export const test = 1;\n',],
    ['package/b/core/src/index.ts', "export { user, } from './user.ts';\n",],
    ['package/b/core/src/user.ts', "import '@scope/a/ts/helper.ts';\n",],
    ['package/c/core/src/index.ts', "import '@scope/b';\n",],
  ],),
},);

/**
 The fixture's tested packages, each with a type check target.
 */
const TESTED = testedOf([
  'package/a/core',
  'package/b/core',
  'package/c/core',
  'package/d/core',
  'package/e/core',
  'package/f/core',
  'package/g/core',
  'package/u/core',
  'package/v/core',
],);

/**
 One selection over the fixture tree.

 @param options - the changed paths and the fixture's extra edges

 @returns the selected folders

 @example
 ```ts
 selectFolders({ changedPaths: ['package/a/core/src/helper.ts'] });
 ```
 */
function selectFolders({
  changedPaths,
  changedFolders,
  importGraph = TREE,
  graph = GRAPH_A_TO_B,
  tested = TESTED,
  readers = [],
  nonFileReached = new Set<string>(),
  manifestFallback = [],
}: {
  readonly changedPaths: readonly string[];
  readonly changedFolders?: readonly string[];
  readonly importGraph?: ImportGraph;
  readonly graph?: DependencyGraph;
  readonly tested?: ReadonlyMap<string, PackageTestTarget>;
  readonly readers?: readonly string[];
  readonly nonFileReached?: ReadonlySet<string>;
  readonly manifestFallback?: readonly string[];
},): readonly string[] {
  return narrowedFoldersOf({
    changedPaths,
    changedFolders: changedFolders ?? changedPaths.map(function folderOf(path: string,): string {
      return path.split('/',)
        .slice(
        0,
        3,
        )
        .join('/',);
    },),
    importGraph,
    graph,
    tested,
    readers,
    nonFileReached,
    manifestFallback,
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: narrowedFoldersOf.name,
      children: [
        it({
          name: 'chooses the changed package and the packages that import its changed helper through other files',
          fn: async () => {
            expect(selectFolders({ changedPaths: ['package/a/core/src/helper.ts',], }),).toStrictEqual([
              'package/a/core',
              'package/b/core',
              'package/c/core',
            ],);
          },
        },),
        it({
          name: 'chooses the changed package alone for a test file or a README no source imports',
          fn: async () => {
            expect(selectFolders({ changedPaths: ['package/a/core/src/helper.unit.test.ts',], }),).toStrictEqual(['package/a/core',],);
            expect(selectFolders({ changedPaths: ['package/a/core/README.md',], }),).toStrictEqual(['package/a/core',],);
          },
        },),
        it({
          name: 'chooses no package that neither changed nor imports a changed file',
          fn: async () => {
            expect(selectFolders({ changedPaths: ['package/a/core/src/helper.ts',], }),)
              .not.toContain('package/d/core',);
          },
        },),
        it({
          name: 'keeps a task edge from a package whose task runs another package\'s build first',
          fn: async () => {
            /**
             The tested packages with one task edge from `d/core` to `a/core`.
             */
            const tested = new Map(TESTED,);
            tested.set('package/d/core', targetOf('package/d/core', { taskDependencyFolders: ['package/a/core',], },),);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              tested,
            },),).toContain('package/d/core',);
            expect(declaredReadersOf(tested,)
              .get('package/a/core',),).toContain('package/d/core',);
          },
        },),
        it({
          name: 'keeps a tsconfig edge from a package whose tsconfig names another package\'s file',
          fn: async () => {
            /**
             The tested packages with one tsconfig edge from `e/core` to `a/core`.
             */
            const tested = new Map(TESTED,);
            tested.set('package/e/core', targetOf('package/e/core', { tsconfigFolders: ['package/a/core',], },),);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              tested,
            },),).toContain('package/e/core',);
            expect(declaredReadersOf(tested,)
              .get('package/a/core',),).toContain('package/e/core',);
          },
        },),
        it({
          name: 'keeps a built-path edge from a package that names another package\'s built file',
          fn: async () => {
            /**
             The graph with one built-path read from `f/core` of `a/core`'s built file.
             */
            const graph = importGraphOfEdges({ builtPathReadersOf: { 'package/a/core': ['package/f/core',], }, },);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              importGraph: graph,
            },),).toContain('package/f/core',);
          },
        },),
        it({
          name: 'chooses only the package naming a changed path in text, not the packages importing that naming file',
          fn: async () => {
            /**
             The graph with `g/core` naming `a/core`'s helper in text, while `f/core` imports `g/core`.
             */
            const graph = importGraphOfEdges({
              importersOf: { 'package/g/core/src/namer.ts': ['package/f/core/src/user.ts',], },
              literalPathNamingPackagesOf: { 'package/a/core/src/helper.ts': ['package/g/core',], },
            },);
            /**
             What a change of the named helper selects.
             */
            const selected = selectFolders({
              changedPaths: ['package/a/core/src/helper.ts',],
              importGraph: graph,
            },);
            expect(selected,).toContain('package/g/core',);
            expect(selected,).not.toContain('package/f/core',);
          },
        },),
        it({
          name: 'chooses a package naming a path in text when a changed file reaches that path through true importers',
          fn: async () => {
            /**
             The graph with `g/core` naming `a/core`'s helper in text, while `a/core`'s entry imports the helper.
             */
            const graph = importGraphOfEdges({
              importersOf: { 'package/a/core/src/helper.ts': ['package/a/core/src/index.ts',], },
              literalPathNamingPackagesOf: { 'package/a/core/src/index.ts': ['package/g/core',], },
            },);
            /**
             What a change of the imported helper selects.
             */
            const selected = selectFolders({
              changedPaths: ['package/a/core/src/helper.ts',],
              importGraph: graph,
            },);
            expect(selected,).toContain('package/g/core',);
          },
        },),
        it({
          name: 'keeps a declared-read edge from a package whose declared inputs name a changed path',
          fn: async () => {
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              readers: ['package/g/core',],
            },),).toContain('package/g/core',);
          },
        },),
        it({
          name: 'falls back to the present rule for a package with an unresolved import',
          fn: async () => {
            /**
             The graph with `u/core` holding an unresolved import, and its manifest depending on `b/core`.
             */
            const graph = dependencyGraphOf({
              'package/b/core': ['package/a/core',],
              'package/u/core': ['package/b/core',],
              'package/v/core': ['package/u/core',],
            },);
            /**
             The import graph with no source edge into the fallback package.
             */
            const importGraph = importGraphOfEdges({ unresolvedPackages: ['package/u/core',], },);
            expect(selectFolders({
              changedPaths: ['package/b/core/README.md',],
              changedFolders: ['package/b/core',],
              graph,
              importGraph,
            },),).toContain('package/u/core',);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              changedFolders: ['package/a/core',],
              graph,
              importGraph,
            },),).toContain('package/u/core',);
          },
        },),
        it({
          name: 'falls back to the present rule for a package with an unparseable file',
          fn: async () => {
            /**
             The graph with `u/core` renamed in the import graph as unparseable.
             */
            const graph = dependencyGraphOf({ 'package/u/core': ['package/a/core',], },);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              graph,
              importGraph: importGraphOfEdges({ unparseablePackages: ['package/u/core',], },),
            },),).toContain('package/u/core',);
          },
        },),
        it({
          name: 'falls back to the present rule for every user of a package whose manifest changed',
          fn: async () => {
            /**
             The graph with `v/core` depending on `b/core`.
             */
            const graph = dependencyGraphOf({ 'package/v/core': ['package/b/core',], },);
            expect(selectFolders({
              changedPaths: ['package/b/core/package.json',],
              changedFolders: ['package/b/core',],
              graph,
              importGraph: importGraphOfEdges({},),
              manifestFallback: ['package/b/core',],
            },),).toContain('package/v/core',);
          },
        },),
        it({
          name: 'leaves a fallback package out when no changed package it depends on was touched',
          fn: async () => {
            /**
             The graph with `u/core` depending on `b/core`, while `a/core` changed.
             */
            const graph = dependencyGraphOf({ 'package/u/core': ['package/b/core',], },);
            expect(selectFolders({
              changedPaths: ['package/a/core/README.md',],
              graph,
              importGraph: importGraphOfEdges({ unresolvedPackages: ['package/u/core',], },),
            },),).not.toContain('package/u/core',);
          },
        },),
      ],
    },),
    describe({
      name: manifestFallbackOf.name,
      children: [
        it({
          name: 'answers false when only the version changed or keys reordered',
          fn: async () => {
            expect(manifestFallbackOf({
              before: '{"version":"1.0.0","scripts":{"a":"b"}}',
              after: '{"version":"1.0.1","scripts":{"a":"b"}}',
            },),).toBe(false,);
            expect(manifestFallbackOf({
              before: '{"scripts":{"a":"b","c":"d"}}',
              after: '{"scripts":{"c":"d","a":"b"}}',
            },),).toBe(false,);
            expect(manifestFallbackOf({
              before: 'same',
              after: 'same',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'answers true when exports, dependencies or scripts changed',
          fn: async () => {
            expect(manifestFallbackOf({
              before: '{"exports":{".":"./a.ts"}}',
              after: '{"exports":{".":"./b.ts"}}',
            },),).toBe(true,);
            expect(manifestFallbackOf({
              before: '{"dependencies":{}}',
              after: '{"dependencies":{"x":"1"}}',
            },),).toBe(true,);
            expect(manifestFallbackOf({
              before: '{"devDependencies":{"x":"1"}}',
              after: '{"devDependencies":{"x":"2"}}',
            },),).toBe(true,);
            expect(manifestFallbackOf({
              before: '{"scripts":{"a":"b"}}',
              after: '{"scripts":{"a":"c"}}',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'answers true when either manifest is malformed or absent',
          fn: async () => {
            expect(manifestFallbackOf({
              before: '{',
              after: '{}',
            },),).toBe(true,);
            expect(manifestFallbackOf({
              before: '',
              after: '{}',
            },),).toBe(true,);
            expect(manifestFallbackOf({
              before: '[]',
              after: '{}',
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: manifestFallbackFoldersOf.name,
      children: [
        it({
          name: 'reads each changed package manifest at its range\'s two commits',
          fn: async () => {
            /**
             The manifest texts by commit and path.
             */
            const texts: Record<string, Record<string, string>> = {
              start: {
                'package/a/core/package.json': '{"scripts":{"test":"a"}}',
                'package/b/core/package.json': '{"version":"1.0.0"}',
              },
              head: {
                'package/a/core/package.json': '{"scripts":{"test":"b"}}',
                'package/b/core/package.json': '{"version":"1.0.1"}',
              },
            };
            expect(await manifestFallbackFoldersOf({
              paths: [
                'package/a/core/package.json',
                'package/b/core/package.json',
                'package/c/core/README.md',
              ],
              startCommit: 'start',
              headCommit: 'head',
              textAt: async function textAt({ commit, path, },) {
                return texts[commit]?.[path] ?? '';
              },
            },),).toStrictEqual(['package/a/core',],);
          },
        },),
      ],
    },),
  ],
},);
