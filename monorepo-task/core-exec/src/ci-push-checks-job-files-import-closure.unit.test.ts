/**
 Controls for the files a job's programs import, found file by file in one commit's tree.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  importClosureOf,
  workspacePackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The files of a small tree by path: a program, a helper of its own, and a package it imports by name.
 */
const TREE: ReadonlyMap<string, string> = new Map([
  [
    'package/a/task/src/program.ts',
    [
      "import { help, } from './help.ts';",
      "import { named, } from '@monochromatic-dev/b-lib/ts';",
      "import { gone, } from './generated.ts';",
      "import type { Shape, } from './shape.ts';",
      "export type { Other, } from './other-shape.ts';",
      "import { type Loaded, } from './loaded-for-its-effect.ts';",
      "import type { Both, } from './both.ts';",
      "import { both, } from './both.ts';",
      "import { readFile, } from 'node:fs/promises';",
      "import { z, } from 'zod';",
    ].join('\n',),
  ],
  [
    'package/a/task/src/help.ts',
    'export const help = 1;',
  ],
  [
    'package/a/task/src/shape.ts',
    "import { more, } from './more-behind-a-type.ts';",
  ],
  [
    'package/a/task/src/more-behind-a-type.ts',
    'export const more = 1;',
  ],
  [
    'package/a/task/src/other-shape.ts',
    'export type Other = 1;',
  ],
  [
    'package/a/task/src/loaded-for-its-effect.ts',
    'export type Loaded = 1;',
  ],
  [
    'package/a/task/src/both.ts',
    'export type Both = 1; export const both = 1;',
  ],
  [
    'package/a/task/src/unused.ts',
    'export const unused = 1;',
  ],
  [
    'package/b/lib/src/index.ts',
    "export { named, } from './named.ts';",
  ],
  [
    'package/b/lib/src/named.ts',
    'export const named = 1;',
  ],
  [
    'package/b/lib/src/other.ts',
    'export const other = 1;',
  ],
],);

/**
 The files the program imports in that tree.

 @param exportsField - the `exports` of the package it imports by name

 @returns the paths, sorted

 @example
 ```ts
 await filesWith({ './ts': './src/index.ts' });
 ```
 */
async function filesWith(exportsField: Readonly<Record<string, string>>,): Promise<readonly string[]> {
  const files = await importClosureOf({
    entries: ['package/a/task/src/program.ts',],
    textsOf: async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
      return new Map([...TREE,].filter(function isAsked([path,]: readonly [string, string],): boolean {
        return paths.includes(path,);
      },),);
    },
    folderOfName: new Map(),
    resolution: {
      paths: new Set(TREE.keys(),),
      packages: workspacePackagesOf([
        {
          path: 'package/a/task/package.json',
          text: JSON.stringify({ name: '@monochromatic-dev/a-task', },),
        },
        {
          path: 'package/b/lib/package.json',
          text: JSON.stringify({
            name: '@monochromatic-dev/b-lib',
            exports: exportsField,
          },),
        },
      ],),
    },
  },);
  return files.toSorted();
}

await describe({
  name: importClosureOf.name,
  children: [
    it({
      name: 'names the files the program loads, and neither a file behind an import of types nor others of the same packages',
      fn: async () => {
        expect(await filesWith({ './ts': './src/index.ts', },),).toStrictEqual([
          'package/a/task/src/both.ts',
          'package/a/task/src/help.ts',
          'package/a/task/src/loaded-for-its-effect.ts',
          'package/a/task/src/program.ts',
          'package/b/lib/src/index.ts',
          'package/b/lib/src/named.ts',
        ],);
      },
    },),
    it({
      name: 'counts every file of a package whose import no export leads to a file',
      fn: async () => {
        expect(await filesWith({ './other-name': './src/index.ts', },),).toStrictEqual([
          'package/a/task/src/both.ts',
          'package/a/task/src/help.ts',
          'package/a/task/src/loaded-for-its-effect.ts',
          'package/a/task/src/program.ts',
          'package/b/lib/src/index.ts',
          'package/b/lib/src/named.ts',
          'package/b/lib/src/other.ts',
        ],);
      },
    },),
  ],
},);
