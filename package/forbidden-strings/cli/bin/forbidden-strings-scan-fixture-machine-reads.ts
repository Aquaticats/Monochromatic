/**
 The two reads a forbidden-strings scan fixture makes of the machine it runs on: where the repository's release scanner is,
 and what a stand-in program recorded.

 Both fail loudly rather than answer something plausible, because a fixture that quietly finds no scanner or reads no
 recorded call would make a case pass for the wrong reason.

 @module
 */

import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The repository root, which the scanner crate's folder is found under.
 */
const REPOSITORY_ROOT: string = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The scanner crate's folder, whose release binary is the scanner every case uses.
 */
const SCANNER_CRATE_FOLDER: string = join(
  REPOSITORY_ROOT,
  'package/forbidden-strings/cli',
);

/**
 The scanner binary every case drives.

 `FORBIDDEN_STRINGS_BIN` names another one, which is how a case can prove the suite fails when the binary is missing.

 @returns The binary's path

 @throws {@link Error} When it is not built, naming the task that builds it

 @example
 ```ts
 const scanner = await scannerBinary();
 ```
 */
export async function scannerBinary(): Promise<string> {
  /**
   The binary's path, as the crate's own build task leaves it.
   */
  const binary = process.env
    .FORBIDDEN_STRINGS_BIN
    ?? join(
      SCANNER_CRATE_FOLDER,
      'target/release/forbidden-strings',
    );
  try {
    await access(binary,);
  }
  catch (error) {
    throw new Error(
      `The scanner binary ${binary} is not executable, and every case of this suite drives the real scanner. Build it with \`pants --no-pantsd export-codegen //package/forbidden-strings/cli:build\`, or set FORBIDDEN_STRINGS_BIN to a built scanner.`,
      { cause: error },
    );
  }
  return binary;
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
