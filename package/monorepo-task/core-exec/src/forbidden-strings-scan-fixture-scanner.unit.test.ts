/**
 The scanner the forbidden-strings scan fixture chooses: the released scanner on `PATH` first, then the checkout's built
 scanner, then the main checkout's, and a red refusal naming both ways to get one when none exists.

 Each case gives `findScanner` a disposable checkout root and search path, so no scanner of the machine running these
 tests can hide a missing one.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  findScanner,
  type ScannerSearch,
} from './forbidden-strings-scan-fixture-machine-reads.ts';
import {
  collect,
  writeScript,
} from './github-actions-step-fixture-process.ts';

//region Fixtures

/**
 The version line every stand-in scanner prints for `--version`.
 */
const FAKE_VERSION = 'forbidden-strings 9.9.9';

/**
 The source of a stand-in scanner that prints {@link FAKE_VERSION} for `--version`.
 */
const FAKE_SCANNER_SOURCE = `console.log(${JSON.stringify(FAKE_VERSION,)});\n`;

/**
 The built scanner's path inside a checkout root.
 */
const BUILT_SCANNER_PATH = 'package/forbidden-strings/cli/target/release/forbidden-strings';

/**
 Writes a stand-in scanner at one path.

 @param path - Where the scanner lands

 @example
 ```ts
 await writeScanner(join(root, 'bin', 'forbidden-strings'));
 ```
 */
async function writeScanner(path: string,): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeScript({
    path,
    source: FAKE_SCANNER_SOURCE,
  },);
}

/**
 A disposable checkout root with a programs folder beside it. It is a repository of its own, so Git never answers with
 the checkout these tests run in.

 @returns The checkout root and programs folder, removed when the case ends
 */
async function scannerFolders(): Promise<{
  readonly checkout: string;
  readonly programs: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The disposable folder holding both roots.
   */
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'forbidden-strings-fixture-scanner-',
  ),);
  /**
   The fake checkout root.
   */
  const checkout = join(
    directory.path,
    'checkout',
  );
  /**
   The folder on `PATH` holding a stand-in scanner.
   */
  const programs = join(
    directory.path,
    'programs',
  );
  await Promise.all([
    mkdir(
      checkout,
      { recursive: true, },
    ),
    mkdir(
      programs,
      { recursive: true, },
    ),
  ],);
  /**
   How making the repository ended.
   */
  const made = await collect({
    command: [
      'git',
      'init',
      '--quiet',
    ],
    env: {
      HOME: directory.path,
      PATH: process.env
        .PATH
        ?? '',
    },
    cwd: checkout,
  },);
  if (made.status !== 0) throw new Error(`git init in ${checkout} ended with ${String(made.status,)}: ${made.stderr}`,);
  return {
    checkout,
    programs,
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 The error message a call threw.

 @param work - Call expected to refuse

 @returns The thrown value as text

 @throws When the call did not throw
 */
async function thrownMessageOf(work: () => Promise<unknown>,): Promise<string> {
  try {
    await work();
  }
  catch (error) {
    return String(error,);
  }
  throw new Error('the call was expected to fail, and did not',);
}

/**
 The search arguments one case gives `findScanner`.

 @param folders - The disposable checkout and programs folders

 @param path - The search path

 @returns The search arguments

 @example
 ```ts
 const search = searchOf({ folders, path: folders.programs });
 ```
 */
function searchOf({
  folders,
  path,
}: {
  readonly folders: Awaited<ReturnType<typeof scannerFolders>>;
  readonly path: string;
},): ScannerSearch {
  return {
    repositoryRoot: folders.checkout,
    path,
  };
}

//endregion Fixtures

await describe({
  name: findScanner.name,
  children: [
    it({
      name: 'takes the scanner on PATH before the checkout build and answers the version it printed',
      fn: async function pathScanner() {
        await using folders = await scannerFolders();
        /**
         The scanner on `PATH`.
         */
        const fromPath = join(
          folders.programs,
          'forbidden-strings',
        );
        await Promise.all([
          writeScanner(fromPath,),
          writeScanner(join(
            folders.checkout,
            BUILT_SCANNER_PATH,
          ),),
        ],);
        const choice = await findScanner(searchOf({
          folders,
          path: folders.programs,
        },),);
        expect(choice,).toStrictEqual({
          path: fromPath,
          version: FAKE_VERSION,
        },);
      },
    },),
    it({
      name: 'falls back to the checkout built scanner when PATH has none',
      fn: async function builtScanner() {
        await using folders = await scannerFolders();
        /**
         The checkout's built scanner.
         */
        const built = join(
          folders.checkout,
          BUILT_SCANNER_PATH,
        );
        await writeScanner(built,);
        const choice = await findScanner(searchOf({
          folders,
          path: folders.programs,
        },),);
        expect(choice,).toStrictEqual({
          path: built,
          version: FAKE_VERSION,
        },);
      },
    },),
    it({
      name: 'takes the main checkout built scanner in a linked worktree that built none',
      fn: async function scannerOfTheMainCheckout() {
        await using folders = await scannerFolders();
        /**
         The linked worktree, with the files `git worktree add` leaves there and in the repository folder.
         */
        const worktree = join(
          folders.checkout,
          '.claude/worktrees/fresh',
        );
        /**
         The worktree's own record inside the main checkout's repository folder.
         */
        const record = join(
          folders.checkout,
          '.git/worktrees/fresh',
        );
        await Promise.all([
          mkdir(
            worktree,
            { recursive: true, },
          ),
          mkdir(
            record,
            { recursive: true, },
          ),
        ],);
        await Promise.all([
          writeFile(
            join(
              worktree,
              '.git',
            ),
            `gitdir: ${record}\n`,
          ),
          writeFile(
            join(
              record,
              'gitdir',
            ),
            `${join(
              worktree,
              '.git',
            )}\n`,
          ),
          writeFile(
            join(
              record,
              'commondir',
            ),
            '../..\n',
          ),
          writeFile(
            join(
              record,
              'HEAD',
            ),
            'ref: refs/heads/fresh\n',
          ),
        ],);
        /**
         The main checkout's built scanner.
         */
        const built = join(
          folders.checkout,
          BUILT_SCANNER_PATH,
        );
        await writeScanner(built,);
        expect(await findScanner({
          repositoryRoot: worktree,
          path: folders.programs,
        },),).toStrictEqual({
          path: built,
          version: FAKE_VERSION,
        },);
      },
    },),
    it({
      name: 'ends red naming both ways to get a scanner when PATH and the checkout build hold none',
      fn: async function noScanner() {
        await using folders = await scannerFolders();
        /**
         The refusal's message.
         */
        const message = await thrownMessageOf(async function refuse(): Promise<unknown> {
          return await findScanner(searchOf({
            folders,
            path: folders.programs,
          },),);
        },);
        expect(message,).toContain('no forbidden-strings scanner',);
        expect(message,).toContain('forbidden-strings-cli-install.ts',);
        expect(message,).toContain('pants --no-pantsd export-codegen //package/forbidden-strings/cli:build',);
        expect(message,).toContain(join(
          folders.checkout,
          BUILT_SCANNER_PATH,
        ),);
      },
    },),
  ],
},);
