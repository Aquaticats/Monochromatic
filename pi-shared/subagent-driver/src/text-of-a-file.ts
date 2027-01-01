/**
 The text of one file, its absence, and a text read back as JSON: the three answers every reader of this package's queue folders gives
 apart.

 A reader that answered "nothing there" for a file its own folder denied it the way to would start a batch for an entry it never
 read, so absence and an unreadable file are kept apart here, once, rather than in each reader of a folder. The JSON reader answers
 the same way: a record this package wrote is read back or it is not, and the caller says what it does about that.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { errorCodeOf, } from './error-code-of.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What reading one file said: its text, that it is not there, or why it could not be read.
 */
export type TextOfAFile = {
  /**
   The file's whole text.
   */
  readonly text?: string;

  /**
   That no file of that path is there.
   */
  readonly missing?: true;

  /**
   Why a file that is there could not be read, in the operating system's own words.
   */
  readonly problem?: string;
};

/**
 Reads one file's whole text.

 @param path - the file's path

 @returns its text, that it is not there, or why it could not be read

 @example
 ```ts
 const read = await textOfAFile({ path: '/w/.98-a.claim' },);
 ```
 */
export async function textOfAFile({ path, }: { readonly path: string },): Promise<TextOfAFile> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    return (errorCodeOf(error,) === MISSING_PATH_CODE)
      ? { missing: true, }
      : { problem: String(error,), };
  }
}

/**
 Reads one text back as data.

 @param text - the text

 @returns the data, or why the text is no JSON

 @example
 ```ts
 const parsed = parsedJSON({ text: '{"file":"98-a"}' },);
 ```
 */
export function parsedJSON({ text, }: { readonly text: string },): { readonly value: unknown } | { readonly why: string } {
  try {
    return { value: JSON.parse(text,), };
  }
  catch (error) {
    return { why: `its content is no JSON (${String(error,)})`, };
  }
}
