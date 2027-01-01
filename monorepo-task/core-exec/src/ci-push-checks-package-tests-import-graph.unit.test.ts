/**
 Cases for the package tests check's file import graph: relative paths, workspace names through each package's own
 `exports`, private `#` imports, text imports, built output mapped back to source, built paths named literally, and the
 fallbacks that mark a package the graph cannot trust.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  exportTargetsForSubpath,
  importersClosureOf,
  importGraphOf,
  importGraphOfCommit,
  workspacePackagesOf,

  type ImportGraph,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The manifest of package `a`: a built root export, a `/ts` export with its subpaths, and a private `#` import.
 */
const MANIFEST_A = JSON.stringify({
  name: '@scope/a',
  exports: {
    '.': {
      types: './dist/final/node/index.d.mts',
      default: './dist/final/node/index.mjs',
    },
    './ts': './src/index.ts',
    './ts/*': './src/*',
  },
  imports: { '#sink': './src/sink.ts', },
});

/**
 The manifest of package `b`, whose root export is source.
 */
const MANIFEST_B = JSON.stringify({
  name: '@scope/b',
  exports: { '.': './src/index.ts', },
});

/**
 The manifests of the fixture tree.
 */
const MANIFESTS = [
  {
    path: 'package/a/core/package.json',
    text: MANIFEST_A,
  },
  {
    path: 'package/b/core/package.json',
    text: MANIFEST_B,
  },
  {
    path: 'package/broken/core/package.json',
    text: '{',
  },
];

/**
 The paths of the fixture tree.
 */
const PATHS = [
  'package/a/core/package.json',
  'package/a/core/src/index.ts',
  'package/a/core/src/helper.ts',
  'package/a/core/src/sink.ts',
  'package/a/core/src/style.css',
  'package/a/core/src/bad.ts',
  'package/a/core/src/loose.ts',
  'package/b/core/package.json',
  'package/b/core/src/index.ts',
  'package/b/core/src/user.ts',
  'package/b/core/src/runner.ts',
  'package/b/core/src/frames.ts',
  'package/b/core/src/by-path.ts',
  'package/broken/core/package.json',
];

/**
 The texts of the fixture tree's package source files.
 */
const TEXTS = new Map<string, string>([
  ['package/a/core/src/index.ts', "export { helper, } from './helper.js';\nimport './style.css' with { type: 'text', };\nimport { sink, } from '#sink';\n",],
  ['package/a/core/src/helper.ts', 'export const helper = 1;\n',],
  ['package/a/core/src/sink.ts', 'export const sink = 1;\n',],
  ['package/a/core/src/style.css', 'body {}\n',],
  ['package/a/core/src/bad.ts', 'export const bad: = 1;\n',],
  ['package/a/core/src/loose.ts', "import './missing.ts';\n",],
  ['package/b/core/src/index.ts', "export { user, } from './user.ts';\n",],
  ['package/b/core/src/user.ts', "import '@scope/a';\nimport '@scope/a/ts/helper.ts';\n",],
  ['package/b/core/src/runner.ts', "export const built = new URL('../../../a/core/dist/final/node/index.mjs', import.meta.url,);\n",],
  ['package/b/core/src/frames.ts', "export const folder = 'package/a/core/src/';\n",],
  ['package/b/core/src/by-path.ts', "import { helper, } from '../../../a/core/src/helper.ts';\n",],
],);

/**
 The fixture graph.
 */
const GRAPH: ImportGraph = importGraphOf({
  paths: PATHS,
  texts: TEXTS,
  manifests: MANIFESTS,
},);

await describe({
  name: '',
  children: [
    describe({
      name: importGraphOf.name,
      children: [
        it({
          name: 'follows a relative import by path into another package',
          fn: async () => {
            expect(GRAPH.importsOf.get('package/b/core/src/by-path.ts',),).toContain('package/a/core/src/helper.ts',);
            expect(GRAPH.importersOf.get('package/a/core/src/helper.ts',),).toContain('package/b/core/src/by-path.ts',);
          },
        },),
        it({
          name: 'follows a relative .js import to its TypeScript source and an index folder import',
          fn: async () => {
            expect(GRAPH.importsOf.get('package/a/core/src/index.ts',),).toContain('package/a/core/src/helper.ts',);
            expect(GRAPH.importersOf.get('package/a/core/src/helper.ts',),).toContain('package/a/core/src/index.ts',);
          },
        },),
        it({
          name: 'follows a workspace package root through its exports to the source entry its built target comes from',
          fn: async () => {
            expect(GRAPH.importersOf.get('package/a/core/src/index.ts',),).toContain('package/b/core/src/user.ts',);
          },
        },),
        it({
          name: 'follows a workspace package subpath through its wildcard export',
          fn: async () => {
            expect(GRAPH.importsOf.get('package/b/core/src/user.ts',),).toContain('package/a/core/src/helper.ts',);
          },
        },),
        it({
          name: 'follows a private # import through the importing package\'s imports map',
          fn: async () => {
            expect(GRAPH.importersOf.get('package/a/core/src/sink.ts',),).toContain('package/a/core/src/index.ts',);
          },
        },),
        it({
          name: 'follows a text import to the file it reads',
          fn: async () => {
            expect(GRAPH.importersOf.get('package/a/core/src/style.css',),).toContain('package/a/core/src/index.ts',);
          },
        },),
        it({
          name: 'records a literal path to a built file or a folder as a naming package edge that stops at the naming package',
          fn: async () => {
            expect(GRAPH.literalPathNamingPackagesOf.get('package/a/core/src/index.ts',),).toContain('package/b/core',);
            expect(GRAPH.importersOf.get('package/a/core/src/index.ts',) ?? [],).not.toContain('package/b/core/src/runner.ts',);
            expect(GRAPH.builtPathReadersOf.has('package/a/core',),).toBe(false,);
            expect(GRAPH.literalPathNamingPackagesOf.get('package/a/core/src/helper.ts',),).toContain('package/b/core',);
            expect(GRAPH.importersOf.get('package/a/core/src/helper.ts',) ?? [],).not.toContain('package/b/core/src/frames.ts',);
          },
        },),
        it({
          name: 'marks the package of an unresolved import and the package of a file that cannot be parsed',
          fn: async () => {
            expect(GRAPH.unresolvedPackages.has('package/a/core',),).toBe(true,);
            expect(GRAPH.unparseablePackages.has('package/a/core',),).toBe(true,);
          },
        },),
        it({
          name: 'marks a package whose manifest is not JSON as unreadable',
          fn: async () => {
            expect(GRAPH.unreadableManifestFolders.has('package/broken/core',),).toBe(true,);
          },
        },),
        it({
          name: 'does not mark a package with no unparseable file or unresolved import',
          fn: async () => {
            expect(GRAPH.unparseablePackages.has('package/b/core',),).toBe(false,);
            expect(GRAPH.unresolvedPackages.has('package/b/core',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: importersClosureOf.name,
      children: [
        it({
          name: 'reaches an importer through the files between it and the changed file',
          fn: async () => {
            /**
             Every file that imports the helper directly or through another file.
             */
            const files = importersClosureOf({
              files: ['package/a/core/src/helper.ts',],
              graph: GRAPH,
            },);
            expect(files.has('package/a/core/src/index.ts',),).toBe(true,);
            expect(files.has('package/b/core/src/user.ts',),).toBe(true,);
            expect(files.has('package/b/core/src/index.ts',),).toBe(true,);
          },
        },),
        it({
          name: 'reaches no importer of a file no source reads',
          fn: async () => {
            expect(importersClosureOf({
              files: ['package/a/core/src/loose.ts',],
              graph: GRAPH,
            },)
              .size,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: workspacePackagesOf.name,
      children: [
        it({
          name: 'reads each package name and folder and leaves out a nested package.json',
          fn: async () => {
            /**
             The fixture index with one manifest of a nested folder added.
             */
            const index = workspacePackagesOf([
              ...MANIFESTS,
              {
                path: 'package/a/core/fixture/package.json',
                text: JSON.stringify({ name: '@scope/nested', },),
              },
            ],);
            expect(index.byName.get('@scope/a',)
              ?.folder,).toBe('package/a/core',);
            expect(index.byFolder.has('package/a/core/fixture',),).toBe(false,);
            expect(index.unreadableFolders.has('package/broken/core',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: importGraphOfCommit.name,
      children: [
        it({
          name: 'reads only package source files and marks a source file whose text is missing as unparseable',
          fn: async () => {
            /**
             The paths handed to the reader.
             */
            const requested: (readonly string[])[] = [];
            /**
             The graph of a commit whose second source file could not be read.
             */
            const graph = await importGraphOfCommit({
              paths: PATHS,
              manifests: MANIFESTS,
              textsOf: async function textsOf(paths,) {
                requested.push(paths,);
                return new Map([['package/a/core/src/index.ts', "import './helper.ts';\n",],],);
              },
            },);
            expect(requested[0],).toContain('package/a/core/src/index.ts',);
            expect(requested[0],).toContain('package/a/core/src/helper.ts',);
            expect(requested[0],).not.toContain('package/a/core/src/style.css',);
            expect(graph.unparseablePackages.has('package/a/core',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: exportTargetsForSubpath.name,
      children: [
        it({
          name: 'puts what the star of a key stands for at every star of its target, as it is written',
          fn: async () => {
            expect(exportTargetsForSubpath({
              exportsField: { './*': './dist/*/*.mjs', },
              subpath: './a$&b',
            },),).toEqual(['./dist/a$&b/a$&b.mjs',],);
          },
        },),
      ],
    },),
  ],
},);
