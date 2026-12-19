import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  BuiltFilesWithoutBuildTaskError,
  isJsonRecord,
  planPackageBuild,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Repository-relative directory used in diagnostics.
 */
const DIRECTORY = 'package/example/core';

/**
 `BUILD` that declares `build`.
 */
const BUILD_WITH_BUILD = 'adhoc_tool(\n    name="build",\n    runnable="//:node",\n    args=["-e", ""],\n)\n';

/**
 `BUILD` that declares targets other than `build`.
 */
const BUILD_WITHOUT_BUILD = 'adhoc_tool(\n    name="lint",\n    runnable="//:node",\n    args=["-e", ""],\n)\n';

/**
 `BUILD` whose scoped build target does not satisfy the plain `build` check.
 */
const BUILD_WITH_SCOPED_BUILD = 'adhoc_tool(\n    name="build.js",\n    runnable="//:node",\n    args=["-e", ""],\n)\n';

/**
 `BUILD` whose text names the build target only inside an argument string.
 */
const BUILD_NAMING_BUILD_IN_A_STRING = 'adhoc_tool(\n    name="lint",\n    args=["-e", "name=\\"build\\","],\n)\n';

/**
 Manifest whose entry points name built output under `dist/`.
 */
const MANIFEST_WITH_BUILT_ENTRIES = JSON.stringify({
  name: '@monochromatic-dev/example-core',
  version: '1.0.0',
  exports: {
    '.': {
      types: './dist/final/node/index.d.mts',
      default: './dist/final/node/index.mjs',
    },
  },
},);

/**
 Manifest whose bin entry and file list name built output under `bundle/` and `dist/`.
 */
const MANIFEST_WITH_BUILT_BIN_AND_FILES = JSON.stringify({
  name: '@monochromatic-dev/example-core',
  version: '1.0.0',
  bin: { example: './bundle/node/index.mjs', },
  files: ['dist/final', 'LICENSES',],
},);

/**
 Manifest whose entry points name checked-in source rather than built output.
 */
const MANIFEST_WITH_SOURCE_ENTRY = JSON.stringify({
  name: '@monochromatic-dev/example-core',
  version: '1.0.0',
  main: './src/index.ts',
},);

/**
 Manifest that is valid JSON but not an object.
 */
const MANIFEST_NOT_AN_OBJECT = '[]\n';

/**
 Disposable package directory; removed on scope exit.
 */
type DisposablePackage = {
  readonly packageDirectory: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable package directory holding the given files.

 @param files - File contents by file name; an absent name means the file does not exist.

 @param directories - Names to create as directories above the files of the same name.

 @returns Handle to use with `await using`.

 @example
 ```ts
 await using fixture = await makePackage({ files: { 'BUILD': BUILD_WITH_BUILD } });
 ```
 */
async function makePackage(
  {
    files,
    directories = [],
  }: {
    readonly files: Readonly<Record<string, string>>;
    readonly directories?: readonly string[];
  },
): Promise<DisposablePackage> {
  /**
   Disposable package directory.
   */
  const packageDirectory = await mkdtemp(join(scratchRoot(), 'pnpr-build-plan-',),);
  await Promise.all([
    ...Object.entries(files,)
      .map(async function writeOne([name, text,],) {
        await writeFile(join(packageDirectory, name,), text, 'utf8',);
      },),
    ...directories.map(async function makeOne(name,) {
      await mkdir(join(packageDirectory, name,), { recursive: true, },);
    },),
  ],);
  return {
    packageDirectory,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(packageDirectory, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Runs a body in a disposable package directory holding the given files.

 @param files - File contents by file name; an absent name means the file does not exist.

 @param directories - Names to create as directories above the files of the same name.

 @param body - Receives the absolute package directory.

 @example
 ```ts
 await withPackage({ files: { 'BUILD': BUILD_WITH_BUILD }, body: async (directory) => { void directory; } });
 ```
 */
async function withPackage(
  {
    files,
    directories = [],
    body,
  }: {
    readonly files: Readonly<Record<string, string>>;
    readonly directories?: readonly string[];
    readonly body: (packageDirectory: string,) => Promise<void>;
  },
): Promise<void> {
  await using fixture = await makePackage({
    files,
    directories,
  },);
  await body(fixture.packageDirectory,);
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
  name: planPackageBuild.name,
  children: [
    it({
      name: 'plans a task build when BUILD declares build',
      fn: async () => {
        await withPackage({
          files: { 'BUILD': BUILD_WITH_BUILD, },
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'task', },);
          },
        },);
      },
    },),
    it({
      name: 'plans no build when BUILD declares only a scoped build target',
      fn: async () => {
        await withPackage({
          files: { 'BUILD': BUILD_WITH_SCOPED_BUILD, },
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'none', },);
          },
        },);
      },
    },),
    it({
      name: 'plans no build when BUILD names the build target only inside a string',
      fn: async () => {
        await withPackage({
          files: { 'BUILD': BUILD_NAMING_BUILD_IN_A_STRING, },
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'none', },);
          },
        },);
      },
    },),
    it({
      name: 'surfaces a filesystem failure instead of calling it a missing BUILD',
      fn: async () => {
        await withPackage({
          files: {},
          directories: ['BUILD'],
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(isJsonRecord(caught,) && caught.code,).toBe('EISDIR',);
          },
        },);
      },
    },),
    it({
      name: 'refuses a package whose manifest points at built files with no build task',
      fn: async () => {
        await withPackage({
          files: { 'package.json': MANIFEST_WITH_BUILT_ENTRIES, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof BuiltFilesWithoutBuildTaskError,).toBe(true,);
            if (!(caught instanceof BuiltFilesWithoutBuildTaskError))
              throw new Error('rejection was not a BuiltFilesWithoutBuildTaskError',);
            expect(caught.message,).toContain(`${DIRECTORY}/package.json`,);
            expect(caught.message,).toContain('./dist/final/node/index.mjs',);
            expect(caught.message,).toContain(`${DIRECTORY}/BUILD`,);
            expect(caught.message,).toContain('PNPR_EXCLUDED_PACKAGES',);
          },
        },);
      },
    },),
    it({
      name: 'refuses a package whose bin entry and file list point at built files with no build task',
      fn: async () => {
        await withPackage({
          files: { 'package.json': MANIFEST_WITH_BUILT_BIN_AND_FILES, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof BuiltFilesWithoutBuildTaskError,).toBe(true,);
            if (!(caught instanceof BuiltFilesWithoutBuildTaskError))
              throw new Error('rejection was not a BuiltFilesWithoutBuildTaskError',);
            expect(caught.message,).toContain('./bundle/node/index.mjs',);
            expect(caught.message,).toContain('dist/final',);
          },
        },);
      },
    },),
    it({
      name: 'fails naming the file when package.json is not a JSON object',
      fn: async () => {
        await withPackage({
          files: { 'package.json': MANIFEST_NOT_AN_OBJECT, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(Error.isError(caught,),).toBe(true,);
            if (!Error.isError(caught,))
              throw new Error('rejection was not an Error',);
            expect(caught.message,).toBe(`${DIRECTORY}/package.json is not a JSON object`,);
          },
        },);
      },
    },),
    it({
      name: 'plans no build when a manifest without built files has no build task',
      fn: async () => {
        await withPackage({
          files: { 'package.json': MANIFEST_WITH_SOURCE_ENTRY, },
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'none', },);
          },
        },);
      },
    },),
    it({
      name: 'plans no build when BUILD declares no build target',
      fn: async () => {
        await withPackage({
          files: {
            'BUILD': BUILD_WITHOUT_BUILD,
          },
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'none', },);
          },
        },);
      },
    },),
    it({
      name: 'plans no build for a package with no task files at all',
      fn: async () => {
        await withPackage({
          files: {},
          body: async (packageDirectory,) => {
            expect(await planPackageBuild({
              packageDirectory,
              directory: DIRECTORY,
            },),).toEqual({ kind: 'none', },);
          },
        },);
      },
    },),
  ],
},);
