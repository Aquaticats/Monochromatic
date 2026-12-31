import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  win32,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import nanoSpawn from 'nano-spawn';

import {
  replacePropertyValue,
  withEnvironmentVariables,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PackedTarballSmokeError,
  smokeParent,
  smokeTestPackedTarballs,
} from '../dist/final/node/index.mjs';

/**
 Command-line smoke checker the npm release workflows run after packing.
 */
const SMOKE_COMMAND = join(import.meta.dirname, 'smoke-packed-tarballs.ts',);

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
  const root = await mkdtemp(join(scratchRoot(), 'pnpr-smoke-tarball-',),);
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
      name: smokeTestPackedTarballs.name,
      children: [
        it({
          name: 'installs and imports a packed library from outside the workspace',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-good',
                version: '0.0.1',
                type: 'module',
                exports: {
                  '.': {
                    types: './dist/index.d.mts',
                    node: './dist/index.mjs',
                    default: './dist/index.mjs',
                  },
                  './extra': ['./dist/extra.mjs',],
                  './types-only': { types: './dist/types-only.d.mts', },
                  './wild/*': './dist/*.mjs',
                  './ts': './src/index.ts',
                },
              },
              files: {
                'dist/index.mjs': 'export const value = 1;\n',
                'dist/extra.mjs': 'export const extra = 2;\n',
                'dist/types-only.d.mts': 'export declare const onlyType: true;\n',
                'dist/wild.mjs': 'export {};\n',
                'src/index.ts': 'export {};\n',
              },
              body: async (tarball,) => {
                expect(await smokeTestPackedTarballs({
                  tarballs: [tarball,],
                  temporaryParent: scratchRoot(),
                },),).toBeUndefined();
              },
            },);
          },
        },),
        it({
          name: 'installs all tarballs together so a workspace dependency in the batch resolves',
          fn: async () => {
            await using dependency = await makeArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-dependency',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
              },
              files: { 'dist/index.mjs': 'export const value = 21;\n', },
            },);
            await using consumer = await makeArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-consumer',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
                dependencies: { '@monochromatic-dev/fixture-smoke-dependency': '0.0.1', },
              },
              files: {
                'dist/index.mjs': 'import { value } from \'@monochromatic-dev/fixture-smoke-dependency\';\nexport const doubled = value * 2;\n',
              },
            },);
            expect(await smokeTestPackedTarballs({
              tarballs: [consumer.tarball, dependency.tarball,],
              temporaryParent: scratchRoot(),
            },),).toBeUndefined();
          },
        },),
        it({
          name: 'imports a package whose main field is its only entry',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-main',
                version: '0.0.1',
                type: 'module',
                main: './dist/index.mjs',
              },
              files: { 'dist/index.mjs': 'export const value = 1;\n', },
              body: async (tarball,) => {
                expect(await smokeTestPackedTarballs({
                  tarballs: [tarball,],
                  temporaryParent: scratchRoot(),
                },),).toBeUndefined();
              },
            },);
          },
        },),
        it({
          name: 'runs a packed bin with --help from outside the workspace',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-cli',
                version: '0.0.1',
                type: 'module',
                bin: { fixture: './dist/cli.mjs', },
              },
              files: {
                'dist/cli.mjs': 'if (process.argv.includes(\'--help\')) {\n  console.log(\'Usage: fixture\');\n  process.exit(0);\n}\nprocess.exit(1);\n',
              },
              body: async (tarball,) => {
                expect(await smokeTestPackedTarballs({
                  tarballs: [tarball,],
                  temporaryParent: scratchRoot(),
                },),).toBeUndefined();
              },
            },);
          },
        },),
        it({
          name: 'refuses a packed library whose import throws',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-bad-import',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
              },
              files: { 'dist/index.mjs': 'throw new Error(\'import smoke failure\');\n', },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await smokeTestPackedTarballs({
                    tarballs: [tarball,],
                    temporaryParent: scratchRoot(),
                  },);
                },);
                expect(caught,).toBeInstanceOf(PackedTarballSmokeError,);
                /**
                 Error narrowed after the instance assertion.
                 */
                const error = caught as PackedTarballSmokeError;
                expect(error.message,).toContain('@monochromatic-dev/fixture-smoke-bad-import@0.0.1',);
                expect(error.message,).toContain('failed its import smoke test',);
                expect(error.message,).toContain('import smoke failure',);
                expect(error.tarball,).toBe(tarball,);
                expect(error.packageName,).toBe('@monochromatic-dev/fixture-smoke-bad-import',);
                expect(error.version,).toBe('0.0.1',);
              },
            },);
          },
        },),
        it({
          name: 'refuses a packed bin that fails its --help command',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-bad-cli',
                version: '0.0.1',
                type: 'module',
                bin: { fixture: './dist/cli.mjs', },
              },
              files: { 'dist/cli.mjs': 'process.exit(3);\n', },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await smokeTestPackedTarballs({
                    tarballs: [tarball,],
                    temporaryParent: scratchRoot(),
                  },);
                },);
                expect(caught,).toBeInstanceOf(PackedTarballSmokeError,);
                const error = caught as PackedTarballSmokeError;
                expect(error.message,).toContain('failed its CLI smoke test',);
                expect(error.message,).toContain('--help',);
              },
            },);
          },
        },),
        it({
          name: 'refuses a packed tarball with neither a runtime entry nor a bin',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-types-only',
                version: '0.0.1',
                type: 'module',
                exports: { './types-only': { types: './dist/index.d.mts', }, },
              },
              files: { 'dist/index.d.mts': 'export declare const onlyType: true;\n', },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await smokeTestPackedTarballs({
                    tarballs: [tarball,],
                    temporaryParent: scratchRoot(),
                  },);
                },);
                expect(caught,).toBeInstanceOf(PackedTarballSmokeError,);
                expect((caught as PackedTarballSmokeError).message,).toContain('neither an importable runtime entry nor a bin',);
              },
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the packed-tarball smoke check command',
      children: [
        it({
          name: 'exits zero for a pack directory whose archive installs and imports',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-command-good',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
              },
              files: { 'dist/index.mjs': 'export const value = 1;\n', },
              body: async (tarball,) => {
                const result = await nanoSpawn(process.execPath, [SMOKE_COMMAND,], {
                  env: {
                    NPM_PACK_DIR: dirname(tarball,),
                    RUNNER_TEMP: scratchRoot(),
                  },
                },);
                expect(result.output,).toContain('smoke-tested 1 packed tarball(s)',);
              },
            },);
          },
        },),
        it({
          name: 'fails naming the package when an archive cannot be imported outside the workspace',
          fn: async () => {
            await withArchive({
              manifest: {
                name: '@monochromatic-dev/fixture-smoke-command-bad',
                version: '0.0.1',
                type: 'module',
                exports: { '.': './dist/index.mjs', },
              },
              files: { 'dist/index.mjs': 'throw new Error(\'command import failure\');\n', },
              body: async (tarball,) => {
                const caught = await caughtBy(async () => {
                  await nanoSpawn(process.execPath, [SMOKE_COMMAND,], {
                    env: {
                      NPM_PACK_DIR: dirname(tarball,),
                      RUNNER_TEMP: scratchRoot(),
                    },
                  },);
                },);
                expect(caught,).toBeInstanceOf(Error,);
                const output = (caught as { readonly output?: string; }).output ?? '';
                expect(output,).toContain('@monochromatic-dev/fixture-smoke-command-bad@0.0.1',);
                expect(output,).toContain('command import failure',);
              },
            },);
          },
        },),
      ],
    },),

    describe({
      name: smokeParent.name,
      concurrency: 1,
      children: [
        it({
          name: 'keeps the Linux user cache path under home .cache monochromatic-dev',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: '/fixture/home', },
                { name: 'XDG_CACHE_HOME', },
                { name: 'RUNNER_TEMP', },
              ],
            },);
            expect(smokeParent(),).toBe('/fixture/home/.cache/monochromatic-dev/pnpr-smoke',);
          },
        },),
        it({
          name: 'keeps the macOS user cache path under home .cache monochromatic-dev',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'darwin', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: '/fixture/home', },
                { name: 'XDG_CACHE_HOME', },
                { name: 'RUNNER_TEMP', },
              ],
            },);
            expect(smokeParent(),).toBe('/fixture/home/.cache/monochromatic-dev/pnpr-smoke',);
          },
        },),
        it({
          name: 'uses an absolute XDG_CACHE_HOME under monochromatic-dev',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: '/fixture/home', },
                { name: 'XDG_CACHE_HOME', value: '/fixture/cache', },
                { name: 'RUNNER_TEMP', },
              ],
            },);
            expect(smokeParent(),).toBe('/fixture/cache/monochromatic-dev/pnpr-smoke',);
          },
        },),
        it({
          name: 'ignores a relative XDG_CACHE_HOME, as the XDG base directory rules say',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: '/fixture/home', },
                { name: 'XDG_CACHE_HOME', value: 'relative-cache', },
                { name: 'RUNNER_TEMP', },
              ],
            },);
            expect(smokeParent(),).toBe('/fixture/home/.cache/monochromatic-dev/pnpr-smoke',);
          },
        },),
        it({
          name: 'puts the Windows user cache path under LOCALAPPDATA monochromatic-dev',
          fn: async () => {
            /**
             Whether the test process itself runs on Windows, so the fixture path is already a Windows path.
             */
            const hostIsWindows = process.platform === 'win32';
            /**
             Windows home folder the case gives the process on a host whose paths are not Windows.
             */
            const windowsHome = String.raw`C:\Users\example`;
            /**
             Local application data folder Windows names, kept inside the fixture on a Windows host.
             */
            const localAppData = hostIsWindows
              ? join(scratchRoot(), 'pnpr-smoke-local-app-data',)
              : win32.join(windowsHome, 'AppData', 'Local',);
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'win32', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: hostIsWindows ? scratchRoot() : windowsHome, },
                { name: 'LOCALAPPDATA', value: localAppData, },
                { name: 'XDG_CACHE_HOME', },
                { name: 'RUNNER_TEMP', },
              ],
            },);
            expect(smokeParent(),).toBe(win32.join(localAppData, 'monochromatic-dev', 'pnpr-smoke',),);
          },
        },),
        it({
          name: 'keeps RUNNER_TEMP as the parent in Actions',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'RUNNER_TEMP', value: '/fixture/runner', },
                { name: 'XDG_CACHE_HOME', value: '/fixture/cache', },
              ],
            },);
            expect(smokeParent(),).toBe('/fixture/runner/monochromatic-pnpr-smoke',);
          },
        },),
      ],
    },),
  ],
},);
