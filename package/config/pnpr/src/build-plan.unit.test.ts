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
  MiseTomlParseError,
  MissingCiBuildTaskError,
  planPackageBuild,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Repository-relative directory used in diagnostics.
 */
const DIRECTORY = 'package/example/core';

/**
 `task.ts` that declares `build`, shaped like the repository's package task files.
 */
const TASK_WITH_BUILD = 'export default { build: { extends: \'build\', }, lint: { extends: \'lint\', }, };\n';

/**
 `task.ts` that declares tasks other than `build`.
 */
const TASK_WITHOUT_BUILD = 'export default { lint: { extends: \'lint\', }, };\n';

/**
 `mise.toml` that declares `build`.
 */
const MISE_WITH_BUILD = '[tasks.build]\nextends = "build"\n';

/**
 `mise.toml` that declares tasks other than `build`.
 */
const MISE_WITHOUT_BUILD = '[tasks.lint]\nextends = "lint"\n';

/**
 `mise.toml` that declares `build` as a dotted key rather than a table header.
 */
const MISE_WITH_BUILD_DOTTED = 'tasks.build = { extends = "build" }\n';

/**
 `mise.toml` that declares `build` on a header line which also carries a comment.
 */
const MISE_WITH_BUILD_COMMENTED = '[tasks.build] # builds dist before packing\nrun = "node build.ts"\n';

/**
 `mise.toml` whose text names the build header only inside a multiline string.
 */
const MISE_NAMING_BUILD_IN_A_STRING = 'description = """\n[tasks.build]\n"""\n';

/**
 `mise.toml` whose text the TOML parser rejects: the header never closes.
 */
const MISE_NOT_TOML = '[tasks.build\nextends = "build"\n';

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
 await using fixture = await makePackage({ files: { 'task.ts': TASK_WITH_BUILD } });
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
 await withPackage({ files: { 'task.ts': TASK_WITH_BUILD }, body: async (directory) => { void directory; } });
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
      name: 'plans a task build when task.ts declares build',
      fn: async () => {
        await withPackage({
          files: { 'task.ts': TASK_WITH_BUILD, },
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
      name: 'plans a task build when task.ts and mise.toml both declare build',
      fn: async () => {
        await withPackage({
          files: {
            'task.ts': TASK_WITH_BUILD,
            'mise.toml': MISE_WITH_BUILD,
          },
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
      name: 'refuses a package whose build exists only in mise.toml and names every way out',
      fn: async () => {
        await withPackage({
          files: { 'mise.toml': MISE_WITH_BUILD, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MissingCiBuildTaskError,).toBe(true,);
            if (!(caught instanceof MissingCiBuildTaskError))
              throw new Error('rejection was not a MissingCiBuildTaskError',);
            expect(caught.message,).toContain(`${DIRECTORY}/mise.toml declares a build task`,);
            expect(caught.message,).toContain('doc/decision/mise-free-ci.md',);
            expect(caught.message,).toContain(`add ${DIRECTORY}/task.ts`,);
            expect(caught.message,).toContain('PNPR_EXCLUDED_PACKAGES',);
          },
        },);
      },
    },),
    it({
      name: 'refuses a package whose task.ts lacks build while mise.toml declares it',
      fn: async () => {
        await withPackage({
          files: {
            'task.ts': TASK_WITHOUT_BUILD,
            'mise.toml': MISE_WITH_BUILD,
          },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MissingCiBuildTaskError,).toBe(true,);
          },
        },);
      },
    },),
    it({
      name: 'refuses a package whose build task is a dotted key',
      fn: async () => {
        await withPackage({
          files: { 'mise.toml': MISE_WITH_BUILD_DOTTED, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MissingCiBuildTaskError,).toBe(true,);
          },
        },);
      },
    },),
    it({
      name: 'refuses a package whose build task header carries a comment',
      fn: async () => {
        await withPackage({
          files: { 'mise.toml': MISE_WITH_BUILD_COMMENTED, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MissingCiBuildTaskError,).toBe(true,);
          },
        },);
      },
    },),
    it({
      name: 'plans no build when mise.toml names the build header only inside a string',
      fn: async () => {
        await withPackage({
          files: { 'mise.toml': MISE_NAMING_BUILD_IN_A_STRING, },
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
      name: 'fails naming the file when mise.toml is not valid TOML',
      fn: async () => {
        await withPackage({
          files: { 'mise.toml': MISE_NOT_TOML, },
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MiseTomlParseError,).toBe(true,);
            if (!(caught instanceof MiseTomlParseError))
              throw new Error('rejection was not a MiseTomlParseError',);
            expect(caught.message,).toContain(`${DIRECTORY}/mise.toml is not valid TOML`,);
          },
        },);
      },
    },),
    it({
      name: 'surfaces a filesystem failure instead of calling it a parse error',
      fn: async () => {
        await withPackage({
          files: {},
          directories: ['mise.toml'],
          body: async (packageDirectory,) => {
            const caught = await caughtBy(async () => {
              await planPackageBuild({
                packageDirectory,
                directory: DIRECTORY,
              },);
            },);
            expect(caught instanceof MiseTomlParseError,).toBe(false,);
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
            expect(caught.message,).toContain(`${DIRECTORY}/task.ts`,);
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
      name: 'plans no build when neither file declares build',
      fn: async () => {
        await withPackage({
          files: {
            'task.ts': TASK_WITHOUT_BUILD,
            'mise.toml': MISE_WITHOUT_BUILD,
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
