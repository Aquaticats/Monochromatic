/**
 Reading and rewriting one numeric scalar in a TypeScript data file that holds measured times.
 */

import {
  formatTsNumber,
  parseTsNumber,
} from './ci-push-checks-measured-times-ts-files.ts';

/**
 The value of one numeric scalar in a TypeScript data file.

 @param text - the file's text

 @param name - the exported constant's name

 @returns the number

 @throws Error when the file holds no such constant

 @example
 ```ts
 tsScalarValueOf({ text, name: 'A' }); // 96000
 ```
 */
export function tsScalarValueOf({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
},): number {
  /**
   The file's lines.
   */
  const lines = text.split('\n',);
  /**
   Where the constant is declared.
   */
  const at = lines.findIndex(function isScalar(line: string,): boolean {
    return line.startsWith(`export const ${name}:`,);
  },);
  if (at === (-1)) throw new Error(`no constant named ${name} in the measured-time data file`,);
  /**
   The declaration line.
   */
  const line = lines[at] ?? '';
  /**
   Where its assignment begins.
   */
  const equalsAt = line.indexOf(' = ',);
  /**
   Where the declaration ends.
   */
  const endAt = line.lastIndexOf(';',);
  if ((equalsAt === (-1)) || (endAt <= equalsAt)) throw new Error(`measured-time constant ${name} has no number: ${line}`,);
  return parseTsNumber(line.slice(
    equalsAt + 3,
    endAt,
  ),);
}

/**
 A TypeScript data file with one numeric scalar rewritten.

 @param text - the file's text

 @param name - the exported constant's name

 @param value - the number to write

 @returns the renewed file's text

 @throws Error when the file holds no such constant

 @example
 ```ts
 renewedTsScalarText({ text, name: 'A', value: 96_000 });
 ```
 */
export function renewedTsScalarText({
  text,
  name,
  value,
}: {
  readonly text: string;
  readonly name: string;
  readonly value: number;
},): string {
  /**
   The file's lines.
   */
  const lines = text.split('\n',);
  /**
   Where the constant is declared.
   */
  const at = lines.findIndex(function isScalar(line: string,): boolean {
    return line.startsWith(`export const ${name}:`,);
  },);
  if (at === (-1)) throw new Error(`no constant named ${name} in the measured-time data file`,);
  /**
   The declaration line.
   */
  const line = lines[at] ?? '';
  /**
   Where its assignment begins.
   */
  const equalsAt = line.indexOf(' = ',);
  /**
   Where the declaration ends.
   */
  const endAt = line.lastIndexOf(';',);
  if ((equalsAt === (-1)) || (endAt <= equalsAt)) throw new Error(`measured-time constant ${name} has no number: ${line}`,);
  lines[at] = `${line.slice(
    0,
    equalsAt + 3,
  )}${formatTsNumber(value,)}${line.slice(endAt,)}`;
  return lines.join('\n',);
}
