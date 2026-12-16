import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import nanoSpawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  inspectPackedTarball,
  missingEntryTargets,
  PackedTarballEntryError,
  PackedTarballSourceSubpathError,
  typescriptSourceSubpathExports,
} from '../dist/final/node/index.mjs';

/**
 Command-line checker the npm release workflows run after packing.
 */
const CHECK_COMMAND = join(import.meta.dirname, 'check-packed-tarballs.ts',);

//region Fixtures

/**
 Writes one fixture package archive holding the given files and packed manifest.

 @param manifest - Packed package manifest.

 @param files - Package-relative file paths and contents.

 @returns Absolute tarball path with disposable cleanup.
 */
async function makeArchive(
  {
    manifest,
    files,
  }: {
    readonly manifest: Readonly<Record<string, unknown>>;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<{
  readonly tarball: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Folder holding `package/` and the created archive.
   */
  const root = await mkdtemp(join(scratchRoot(), 'pnpr-packed-tarball-',),);
  /**
   Archived package folder.
   */
  const packageRoot = join(root, 'package',);
  await mkdir(packageRoot, { recursive: true, },);
  await writeFile(join(packageRoot, 'package.json',), JSON.stringify(manifest,), 'utf8',);
  await Promise.all(Object.entries(files,)
    .map(async function writeOne([file, content,],) {
      /**
       Destination path inside the archived package.
       */
      const destination = join(packageRoot, file,);
      await mkdir(dirname(destination,), { recursive: true, },);
      await writeFile(destination, content, 'utf8',);
    },),);
  /**
   Archive written from the fixture package folder.
   */
  const tarball = join(root, 'fixture.tgz',);
  await nanoSpawn('tar', [
    '--create',
    '--gzip',
    '--file',
    tarball,
    '--directory',
    root,
    'package',
  ],);
  return {
    tarball,
    [Symbol.asyncDispose](): Promise<void> {
      return rm(root, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Runs a body against a fixture archive and removes it afterwards.

 @param manifest - Packed package manifest.

 @param files - Package-relative file paths and contents.

 @param body - Receives the absolute tarball path.
 */
async function withArchive(
  {
    manifest,
    files,
    body,
  }: {
    readonly manifest: Readonly<Record<string, unknown>>;
    readonly files: Readonly<Record<string, string>>;
    readonly body: (tarball: string,) => Promise<void>;
  },
): Promise<void> {
  /**
   Fixture archive for this case.
   */
  await using archive = await makeArchive({
    manifest,
    files,
  },);
  await body(archive.tarball,);
}

/**
 Captures the error an async call rejects with.

 @param call - Operation expected to reject.

 @returns The rejection value, or `undefined` when the call resolved.

 @example
 ```ts
 const caught = await caughtBy(async () => { throw new Error('x'); });
 ```
 */
async function caughtBy(call: () => Promise<unknown>,): Promise<unknown> {
  try {
    await call();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: typescriptSourceSubpathExports.name,
      children: [
        it({
          name: 'lists the ./ts and ./ts/ subpaths a packed manifest still exports',
          fn: async () => {
            expect(typescriptSourceSubpathExports({
              exports: {
                '.': './dist/index.mjs',
                './ts': './src/index.ts',
                './ts/*': './src/*',
                './extra': './dist/extra.mjs',
              },
            },),).toEqual(['./ts', './ts/*',],);
            expect(typescriptSourceSubpathExports({ exports: { '.': './dist/index.mjs', }, },),).toEqual([],);
            expect(typescriptSourceSubpathExports({ exports: './dist/index.mjs', },),).toEqual([],);
            expect(typescriptSourceSubpathExports({},),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: missingEntryTargets.name,
      children: [
        it({
          name: 'accepts a manifest whose exports, main, module, types, and bin targets are all in the archive',
          fn: async () => {
            expect(missingEntryTargets({
              manifest: {
                exports: {
                  '.': {
                    types: './dist/index.d.mts',
                    default: './dist/index.mjs',
                  },
                  './extra': './dist/extra.mjs',
                },
                main: 'dist/main.cjs',
                module: 'dist/module.mjs',
                types: 'dist/global.d.ts',
                bin: {
                  tool: 'dist/tool.mjs',
                  alias: './dist/alias.mjs',
                },
              },
              files: [
                'dist/index.d.mts',
                'dist/index.mjs',
                'dist/extra.mjs',
                'dist/main.cjs',
                'dist/module.mjs',
                'dist/global.d.ts',
                'dist/tool.mjs',
                'dist/alias.mjs',
              ],
            },),).toEqual([],);
          },
        },),
        it({
          name: 'reports every entry target absent from the archive with its manifest field',
          fn: async () => {
            expect(missingEntryTargets({
              manifest: {
                exports: {
                  '.': {
                    types: './dist/index.d.mts',
                    default: './dist/index.mjs',
                  },
                  './extra': './dist/extra.mjs',
                },
                main: 'dist/main.cjs',
                module: 'dist/module.mjs',
                types: 'dist/global.d.ts',
                bin: {
                  tool: 'dist/tool.mjs',
                  alias: './dist/alias.mjs',
                },
              },
              files: [
                'dist/index.d.mts',
                'dist/extra.mjs',
                'dist/main.cjs',
                'dist/global.d.ts',
                'dist/tool.mjs',
              ],
            },),).toEqual([
              { field: 'exports', target: './dist/index.mjs', },
              { field: 'module', target: 'dist/module.mjs', },
              { field: 'bin', target: './dist/alias.mjs', },
            ],);
          },
        },),
        it({
          name: 'accepts a wildcard target when at least one archive file matches it',
          fn: async () => {
            expect(missingEntryTargets({
              manifest: { exports: { './locale/*.json': './locale/*.json', }, },
              files: ['locale/en.json',],
            },),).toEqual([],);
          },
        },),
        it({
          name: 'reports a wildcard target when no archive file matches it',
          fn: async () => {
            expect(missingEntryTargets({
              manifest: { exports: { './locale/*.json': './locale/*.json', }, },
              files: ['README.md',],
            },),).toEqual([
              { field: 'exports', target: './locale/*.json', },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: inspectPackedTarball.name,
      children: [
        it({
          name: 'accepts an archive whose packed manifest entry targets are present',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-good',
                version: '0.0.1',
                type: 'module',
                exports: {
                  '.': {
                    types: './dist/index.d.mts',
                    default: './dist/index.mjs',
                  },
                },
              },
              files: {
                'dist/index.mjs': 'export const value = 1;\n',
                'dist/index.d.mts': 'export declare const value: 1;\n',
              },
              body: async (tarball,) => {
                expect(await inspectPackedTarball({ tarball, },),).toBeUndefined();
              },
            },);
          },
        },),
        it({
          name: 'refuses an archive whose packed manifest still exports the ./ts source subpath',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-source',
                version: '0.0.1',
                type: 'module',
                exports: {
                  '.': './dist/index.mjs',
                  './ts': './src/index.ts',
                  './ts/*': './src/*',
                },
              },
              files: {
                'dist/index.mjs': 'export const value = 1;\n',
                'src/index.ts': 'export const value = 1;\n',
              },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await inspectPackedTarball({ tarball, },);
                },);
                expect(caught,).toBeInstanceOf(PackedTarballSourceSubpathError,);
                /**
                 Error narrowed after the instance assertion.
                 */
                const error = caught as PackedTarballSourceSubpathError;
                expect(error.message,).toContain('@monochromatic-dev/fixture-source@0.0.1',);
                expect(error.message,).toContain('./ts',);
                expect(error.message,).toContain('./ts/*',);
                expect(error.message,).toContain('publishConfig.exports',);
                expect(error.subpaths,).toEqual(['./ts', './ts/*',],);
              },
            },);
          },
        },),
        it({
          name: 'accepts an archive whose packed manifest stripped ./ts through publishConfig.exports',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-published',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
                publishConfig: { exports: { '.': './dist/index.mjs', }, },
              },
              files: { 'dist/index.mjs': 'export const value = 1;\n', },
              body: async (tarball,) => {
                expect(await inspectPackedTarball({ tarball, },),).toBeUndefined();
              },
            },);
          },
        },),
        it({
          name: 'refuses an archive whose packed manifest names an absent entry target',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-bad',
                version: '0.0.1',
                type: 'module',
                exports: {
                  '.': {
                    types: './dist/final/node/index.d.mts',
                    default: './dist/final/node/index.mjs',
                  },
                },
              },
              files: {},
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await inspectPackedTarball({ tarball, },);
                },);
                expect(caught,).toBeInstanceOf(PackedTarballEntryError,);
                /**
                 Error narrowed after the instance assertion.
                 */
                const error = caught as PackedTarballEntryError;
                expect(error.message,).toContain('@monochromatic-dev/fixture-bad@0.0.1',);
                expect(error.message,).toContain('exports',);
                expect(error.message,).toContain('./dist/final/node/index.mjs',);
                expect(error.message,).toContain('./dist/final/node/index.d.mts',);
                expect(error.tarball,).toBe(tarball,);
              },
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the packed-tarball check command',
      children: [
        it({
          name: 'exits zero for a pack directory whose archive names only files it holds',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-good',
                version: '0.0.1',
                exports: { '.': './dist/index.mjs', },
              },
              files: { 'dist/index.mjs': 'export const value = 1;\n', },
              body: async (tarball,) => {
                const result = await nanoSpawn(process.execPath, [CHECK_COMMAND,], {
                  env: { NPM_PACK_DIR: dirname(tarball,), },
                },);
                expect(result.output,).toContain('checked 1 packed tarball(s)',);
              },
            },);
          },
        },),
        it({
          name: 'fails naming the package and source subpath for a packed manifest that still exports ./ts',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-source',
                version: '0.0.1',
                exports: { '.': './dist/index.mjs', './ts': './src/index.ts', },
              },
              files: { 'dist/index.mjs': 'export const value = 1;\n', 'src/index.ts': 'export {};\n', },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await nanoSpawn(process.execPath, [CHECK_COMMAND,], {
                    env: { NPM_PACK_DIR: dirname(tarball,), },
                  },);
                },);
                expect(caught,).toBeInstanceOf(Error,);
                const output = (caught as { readonly output?: string; }).output ?? '';
                expect(output,).toContain('@monochromatic-dev/fixture-source@0.0.1',);
                expect(output,).toContain('./ts',);
              },
            },);
          },
        },),
        it({
          name: 'fails naming the package and missing target for a bad archive',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-bad',
                version: '0.0.1',
                exports: { '.': './dist/index.mjs', },
              },
              files: {},
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await nanoSpawn(process.execPath, [CHECK_COMMAND,], {
                    env: { NPM_PACK_DIR: dirname(tarball,), },
                  },);
                },);
                expect(caught,).toBeInstanceOf(Error,);
                const output = (caught as { readonly output?: string; }).output ?? '';
                expect(output,).toContain('@monochromatic-dev/fixture-bad@0.0.1',);
                expect(output,).toContain('./dist/index.mjs',);
              },
            },);
          },
        },),
      ],
    },),
  ],
},);
