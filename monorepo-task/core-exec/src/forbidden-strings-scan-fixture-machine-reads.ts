/**
 The reads a forbidden-strings scan fixture makes of the machine it runs on: which scanner the cases drive, and what a
 stand-in program recorded.

 The scanner is the released `forbidden-strings` on `PATH`, as the push checks install it, else the checkout's own built
 scanner, else the main checkout's, because a new worktree brings no build folder. Both reads fail loudly rather than
 answer something plausible, because a fixture that quietly finds no scanner or reads no recorded call would make a case
 pass for the wrong reason.

 @module
 */

import {
  access,
  constants,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import {
  collect,
} from './github-actions-step-fixture-process.ts';

/**
 The repository root, which the scanner crate's folder is found under.
 */
const REPOSITORY_ROOT: string = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The scanner's program name on `PATH`, which is what `.github/workflows/push-checks.yml` installs.
 */
const SCANNER_PROGRAM = 'forbidden-strings';

/**
 The checkout's built scanner, relative to the repository root.
 */
const BUILT_SCANNER_PATH = 'package/forbidden-strings/cli/target/release/forbidden-strings';

/**
 The answer when no place holds an executable scanner.
 */
const NO_SCANNER: unique symbol = Symbol('the forbidden-strings scanner stands neither on PATH nor built in a checkout',);

/**
 The scanner choices this process made, so the scanner is found and reported once per test file.
 */
const scannerChoices = new Map<string, Promise<ScannerChoice>>();

/**
 The key of this process's one scanner choice.
 */
const SCANNER_CHOICE_KEY = 'forbidden-strings';

/**
 Where to look for the scanner: the repository root holding its crate, and the search path.
 */
export type ScannerSearch = {
  /**
   The repository root holding the scanner crate.
   */
  readonly repositoryRoot?: string;
  /**
   The search path, as the process runs with.
   */
  readonly path?: string;
};

/**
 The scanner a case drives and the version its `--version` printed.
 */
export type ScannerChoice = {
  /**
   The scanner's path.
   */
  readonly path: string;
  /**
   The version line its `--version` printed.
   */
  readonly version: string;
};

/**
 Whether a path is an executable regular file.

 @param path - The path to test

 @returns True when the path exists, is a file and is executable

 @example
 ```ts
 const runnable = await executableFile('/usr/bin/env');
 ```
 */
async function executableFile(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      constants.X_OK,
    );
  }
  catch (error) {
    if (!(Error.isError(error,))) throw error;
    return false;
  }
  return (await stat(path,)).isFile();
}

/**
 The places a search path names for the scanner, in search order.

 @param path - The search path

 @returns One candidate path per folder `PATH` lists

 @example
 ```ts
 const candidates = scannersNamedBy(process.env.PATH ?? '');
 ```
 */
function scannersNamedBy(path: string,): readonly string[] {
  return path.split(delimiter,)
    .filter(function nonEmpty(folder: string,): boolean {
      return folder !== '';
    },)
    .map(function candidateIn(folder: string,): string {
      return join(
        folder,
        SCANNER_PROGRAM,
      );
    },);
}

/**
 The first candidate that is an executable file.

 @param candidates - The paths to look at, in search order

 @returns The scanner's path, or {@link NO_SCANNER} when no candidate is executable

 @example
 ```ts
 const found = await firstScannerOf(scannersNamedBy(process.env.PATH ?? ''));
 ```
 */
async function firstScannerOf(candidates: readonly string[],): Promise<string | typeof NO_SCANNER> {
  for (const candidate of candidates) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the search order stops at the first executable scanner.
    if (await executableFile(candidate,)) return candidate;
  }
  return NO_SCANNER;
}

/**
 The main checkout of the repository a folder stands in, which every linked worktree of it shares.

 @param folder - The folder to ask about

 @returns The main checkout, or the folder itself when Git knows no repository there, as in a packed test sandbox

 @example
 ```ts
 const main = await mainCheckoutOf('/r/.claude/worktrees/fresh'); // '/r'
 ```
 */
async function mainCheckoutOf(folder: string,): Promise<string> {
  /**
   Git's answer: the repository folder all worktrees share, `<main checkout>/.git`.
   */
  const asked = await collect({
    command: [
      'git',
      'rev-parse',
      '--path-format=absolute',
      '--git-common-dir',
    ],
    env: {
      HOME: process.env
        .HOME
        ?? '',
      PATH: process.env
        .PATH
        ?? '',
    },
    cwd: folder,
  },);
  return (asked.status === 0) ? dirname(asked.stdout
    .trim(),) : folder;
}

/**
 Runs the scanner's `--version` and answers the line it printed.

 @param binary - The scanner's path

 @returns The version line, without its trailing line breaks

 @throws {@link Error} When the scanner does not answer `--version` with status 0

 @example
 ```ts
 const version = await scannerVersion('/usr/bin/forbidden-strings');
 ```
 */
async function scannerVersion(binary: string,): Promise<string> {
  /**
   What the scanner printed, both streams captured.
   */
  const printed = await collect({
    command: [
      binary,
      '--version',
    ],
    env: {
      PATH: process.env
        .PATH
        ?? '',
    },
    cwd: REPOSITORY_ROOT,
  },);
  if (printed.status !== 0) {
    throw new Error(
      `The forbidden-strings scanner ${binary} ended with status ${String(printed.status,)} answering --version, and every case of this suite drives the real scanner.`,
    );
  }
  return printed.stdout
    .trimEnd();
}

/**
 Finds the scanner a case drives: the released `forbidden-strings` on `PATH`, else the checkout's built scanner, else the
 main checkout's built scanner, which a linked worktree without a build of its own shares.

 @param search - The repository root holding the scanner crate and the search path to look in

 @returns The scanner's path and version line

 @throws {@link Error} When none of these places holds an executable scanner, naming both ways to get one

 @example
 ```ts
 const scanner = await findScanner();
 ```
 */
export async function findScanner(search: ScannerSearch = {},): Promise<ScannerChoice> {
  /**
   The repository root to look under.
   */
  const repositoryRoot = search.repositoryRoot ?? REPOSITORY_ROOT;
  /**
   The search path the process runs with.
   */
  const envPath = process.env
    .PATH
    ?? '';
  /**
   The search path to look along.
   */
  const path = search.path
    ?? envPath;
  /**
   The checkout's built scanner.
   */
  const built = join(
    repositoryRoot,
    BUILT_SCANNER_PATH,
  );
  /**
   The main checkout's built scanner, which is the same path in the main checkout itself.
   */
  const builtInMainCheckout = join(
    await mainCheckoutOf(repositoryRoot,),
    BUILT_SCANNER_PATH,
  );
  /**
   The first place that holds an executable scanner.
   */
  const found = await firstScannerOf([
    ...scannersNamedBy(path,),
    built,
    builtInMainCheckout,
  ],);
  if (found === NO_SCANNER) {
    throw new Error(
      `The forbidden-strings scan fixture found no forbidden-strings scanner: no executable forbidden-strings is on PATH (${path === '' ? 'PATH is empty' : path}), and neither the checkout's built scanner ${built} nor the main checkout's ${builtInMainCheckout} is executable. Put the released scanner on PATH, as node package/monorepo-task/core-exec/src/forbidden-strings-cli-install.ts does in CI, or build a checkout's scanner with \`pants --no-pantsd export-codegen //package/forbidden-strings/cli:build\`.`,
    );
  }
  return {
    path: found,
    version: await scannerVersion(found,),
  };
}

/**
 Finds the scanner and reports it once.

 @returns The scanner choice this process uses
 */
async function chooseScanner(): Promise<ScannerChoice> {
  /**
   The scanner this process drives.
   */
  const choice = await findScanner();
  console.log(`forbidden-strings scan fixture: using scanner ${choice.path} (${choice.version})`,);
  return choice;
}

/**
 The scanner binary every case drives, reporting once which scanner and version this process uses.

 @returns The binary's path

 @throws {@link Error} When no place {@link findScanner} looks at holds an executable scanner

 @example
 ```ts
 const scanner = await scannerBinary();
 ```
 */
export async function scannerBinary(): Promise<string> {
  /**
   The scanner choice this process made, or a fresh one.
   */
  const pending = scannerChoices.get(SCANNER_CHOICE_KEY,)
    ?? chooseScanner();
  scannerChoices.set(
    SCANNER_CHOICE_KEY,
    pending,
  );
  return (await pending).path;
}

/**
 Tests whether one parsed record line is an argument list.

 @param value - What `JSON.parse` answered

 @returns True for an array of strings, which is what a stand-in writes

 @example
 ```ts
 const calls = parsed.filter(isArgumentList);
 ```
 */
function isArgumentList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,)
    && value.every(function isText(entry: unknown,) {
      return (typeof entry) === 'string';
    },);
}

/**
 Reads the JSON lines a stand-in recorded.

 @param path - The record file

 @returns One parsed argument list per line, in the order the calls were made

 @throws {@link Error} When a line is not an argument list, so a broken stand-in fails loudly

 @example
 ```ts
 const calls = await readCalls(path);
 ```
 */
export async function readCalls(path: string,): Promise<readonly (readonly string[])[]> {
  /**
   The record file's own text.
   */
  const text = await readFile(
    path,
    'utf8',
  );
  return text.split('\n',)
    .filter(function isLine(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      /**
       What the line holds.
       */
      const value = JSON.parse(line,) as unknown;
      if (!isArgumentList(value,)) {
        throw new Error(
          `The stand-in record ${path} holds a line that is not an argument list: ${line}`,
        );
      }
      return value;
    },);
}
