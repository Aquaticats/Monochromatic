/**
 The reads a forbidden-strings scan fixture makes of the machine it runs on: which scanner the cases drive, and what a
 stand-in program recorded.

 The scanner is the released `forbidden-strings` on `PATH`, as the push checks install it, or the checkout's own built
 scanner when `PATH` has none. Both fail loudly rather than answer something plausible, because a fixture that quietly
 finds no scanner or reads no recorded call would make a case pass for the wrong reason.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  isExecutable,
  pathFacts,
  runProgram,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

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
  if (!(await isExecutable(path,))) return false;
  return (await pathFacts(path,)).isFile;
}

/**
 The scanner found on `PATH`, when one is executable there.

 @param path - The search path

 @returns The scanner's path, or nothing when `PATH` holds none

 @example
 ```ts
 const found = await scannerOnPath(process.env.PATH ?? '');
 ```
 */
async function scannerOnPath(path: string,): Promise<string | undefined> {
  /**
   The folders `PATH` lists, in search order.
   */
  const folders = path.split(delimiter,)
    .filter(function nonEmpty(folder: string,): boolean {
      return folder !== '';
    },);
  for (const folder of folders) {
    /**
     The scanner candidate in one folder.
     */
    const candidate = join(
      folder,
      SCANNER_PROGRAM,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the search order stops at the first executable scanner.
    if (await executableFile(candidate,)) return candidate;
  }
  return undefined;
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
  const printed = await runProgram({
    file: binary,
    args: ['--version',],
    cwd: REPOSITORY_ROOT,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (printed.status !== 0) {
    throw new Error(
      `The forbidden-strings scanner ${binary} ended with status ${String(printed.status,)} answering --version, and every case of this suite drives the real scanner.`,
    );
  }
  return withoutTrailingLineBreaks(printed.stdout,);
}

/**
 Finds the scanner a case drives: the released `forbidden-strings` on `PATH`, or the checkout's built scanner when
 `PATH` has none.

 @param search - The repository root and search path to look in

 @returns The scanner's path and version line

 @throws {@link Error} When neither `PATH` nor the checkout's built path holds an executable scanner, naming both ways
   to get one

 @example
 ```ts
 const scanner = await findScanner();
 ```
 */
export async function findScanner({
  repositoryRoot = REPOSITORY_ROOT,
  path = process.env
    .PATH
    ?? '',
}: ScannerSearch = {},): Promise<ScannerChoice> {
  /**
   The checkout's built scanner.
   */
  const built = join(
    repositoryRoot,
    BUILT_SCANNER_PATH,
  );
  /**
   The scanner on `PATH`, when one is executable there.
   */
  const onPath = await scannerOnPath(path,);
  /**
   The scanner this run drives: `PATH` first, then the checkout build.
   */
  const binary = onPath ?? ((await executableFile(built,)) ? built : undefined);
  if (binary === undefined) {
    throw new Error(
      `The forbidden-strings scan fixture found no forbidden-strings scanner: no executable forbidden-strings is on PATH (${path === '' ? 'PATH is empty' : path}), and the checkout's built scanner ${built} is not executable. Put the released scanner on PATH, as node package/monorepo-task/core-exec/src/forbidden-strings-cli-install.ts does in CI, or build the checkout's scanner with \`pants --no-pantsd export-codegen //package/forbidden-strings/cli:build\`.`,
    );
  }
  return {
    path: binary,
    version: await scannerVersion(binary,),
  };
}

/**
 The scanner choice this process made, so the scanner path is found and reported once per test file.

 The reported line names the scanner and the version it printed, so a run's log says which scanner answered every case.
 */
let chosenScanner: Promise<ScannerChoice> | undefined;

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

 @throws {@link Error} When neither `PATH` nor the checkout's built path holds an executable scanner

 @example
 ```ts
 const scanner = await scannerBinary();
 ```
 */
export async function scannerBinary(): Promise<string> {
  chosenScanner ??= chooseScanner();
  return (await chosenScanner).path;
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
