/**
 The text the plan step writes and the job step reads for a package's unit test file selection.

 It is compressed, because it travels in the environment of a step and Linux gives one variable 128 KiB. Written out, the
 selection of 51 packages took 118,199 characters on 2027-01-01, and the job that gives the one status, which gets every
 output of the plan in one variable, could not start its shell any more ("Argument list too long", run 53180517917).
 Compressed it is a ninth of that or less.

 Imports only `node:` builtins and sibling modules that do, because the plan and the job run it with the runner's own
 Node.

 @module
 */

import { Buffer, } from 'node:buffer';
import { promisify, } from 'node:util';
import {
  brotliCompress,
  brotliDecompress,
} from 'node:zlib';

import type {
  PackageTestFileSelection,
  PackageTestFileSelections,
  SelectedUnitTestFile,
} from './ci-push-checks-package-tests-file-selection.ts';

//region Reading and writing the selection text

/**
 Compresses bytes.
 */
const compressed = promisify(brotliCompress,);

/**
 Gives the bytes back that were compressed.
 */
const decompressed = promisify(brotliDecompress,);

/**
 Whether text is a parsed object with named fields.

 @param value - the value to test

 @returns whether fields can be read from it by name

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The text the job step reads for a package test file selection map, with no newline.

 @param selections - the selection by package folder

 @returns the JSON text, compressed and written in Base64

 @example
 ```ts
 await encodeTestFileSelections({ selections: new Map([['package/a/core', { all: true, reason: 'the daily run' }]]) });
 ```
 */
export async function encodeTestFileSelections({
  selections,
}: {
  readonly selections: PackageTestFileSelections;
}): Promise<string> {
  /**
   The selections as JSON.
   */
  const text = JSON.stringify(Object.fromEntries(selections,),);
  return (await compressed(text,)).toString('base64',);
}

/**
 Reads the package test file selection map the plan step wrote for the job step.

 @param text - what {@link encodeTestFileSelections} wrote, empty when the plan wrote none

 @returns the selection by package folder, empty when the text is empty

 @throws When the text is not a selection map, so a lost selection never runs a narrowed package as a whole silently

 @example
 ```ts
 await decodeTestFileSelections({ text: '' }); // an empty map
 ```
 */
export async function decodeTestFileSelections({
  text,
}: {
  readonly text: string;
}): Promise<PackageTestFileSelections> {
  if (text === '') return new Map();
  /**
   The bytes the text stands for.
   */
  const bytes = await decompressed(Buffer.from(
    text,
    'base64',
  ),);
  /**
   The parsed text.
   */
  const parsed: unknown = JSON.parse(bytes.toString('utf8',),);
  if (!isRecord(parsed,)) throw new Error('the package test file selection is not a JSON object',);
  /**
   The decoded selections.
   */
  const decoded = new Map<string, PackageTestFileSelection>();
  for (const [folder, value,] of Object.entries(parsed,)) {
    if (!isRecord(value,)) throw new Error(`the package test file selection of ${folder} is not an object`,);
    if (value.all === true) {
      if ((typeof value.reason) !== 'string') throw new Error(`the package test file selection of ${folder} has no reason`,);
      decoded.set(
        folder,
        {
          all: true,
          reason: value.reason,
        },
      );
      continue;
    }
    if (value.all !== false) throw new Error(`the package test file selection of ${folder} is malformed`,);
    if ((typeof value.reason) !== 'string') throw new Error(`the package test file selection of ${folder} is malformed`,);
    if (!Array.isArray(value.files,)) throw new Error(`the package test file selection of ${folder} is malformed`,);
    if ((typeof value.total) !== 'number') throw new Error(`the package test file selection of ${folder} is malformed`,);
    if ((typeof value.omitted) !== 'number') throw new Error(`the package test file selection of ${folder} is malformed`,);
    /**
     The selected files read from the value.
     */
    const files: SelectedUnitTestFile[] = [];
    for (const item of value.files) {
      if (!isRecord(item,)) throw new Error(`a selected file of ${folder} is malformed`,);
      if ((typeof item.file) !== 'string') throw new Error(`a selected file of ${folder} is malformed`,);
      if ((typeof item.reason) !== 'string') throw new Error(`a selected file of ${folder} is malformed`,);
      files.push({
        file: item.file,
        reason: item.reason,
      },);
    }
    decoded.set(
      folder,
      {
        all: false,
        reason: value.reason,
        files,
        total: value.total,
        omitted: value.omitted,
      },
    );
  }
  return decoded;
}

//endregion Reading and writing the selection text
