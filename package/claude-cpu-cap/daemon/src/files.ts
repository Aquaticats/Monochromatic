import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  ABSENT,
  MICRO_PER_UNIT,
  MILLI_PER_UNIT,
  NOT_MEASURED,
} from './constants.ts';

/**
 Whether an error is a missing-file error, the one failure sensors are expected to produce.

 @param error - caught value

 @returns true for `ENOENT`

 @example
 ```ts
 isMissingFile(Object.assign(new Error('x'), { code: 'ENOENT', },),); // true
 ```
 */
export function isMissingFile(error: unknown,): boolean {
  return (Error.isError(error,)) && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Reads a text file, answering an empty string when the file does not exist so absent sensors yield empty fields.

 @param file - path to read

 @returns the file text, or an empty string when missing

 @throws on any read failure other than a missing file

 @example
 ```ts
 await readTextOrEmpty('/sys/class/hwmon/hwmon9/name',); // '' when the file is missing
 ```
 */
export async function readTextOrEmpty(file: string,): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  } catch (error) {
    if (isMissingFile(error,)) return ABSENT;
    throw error;
  }
}

/**
 Finds the first line of a file's text that starts with a prefix, and answers what follows that prefix on it.

 This is how the package reads a named field out of a kernel file without a regular expression, so no pattern is compiled per
 pass and no input can be made to backtrack.

 @param text - contents of the file

 @param prefix - text the line starts with, such as `MemTotal:`

 @returns what follows the prefix on the first matching line, with the line's spacing trimmed, or {@link ABSENT} when no line
 starts with it

 @example
 ```ts
 textAfterLinePrefix({ text: 'MemTotal:       67108864 kB\n', prefix: 'MemTotal:', },); // '67108864 kB'
 ```
 */
export function textAfterLinePrefix({
  text,
  prefix,
}: Readonly<{
  text: string;
  prefix: string;
}>,): string {
  for (const line of text.split('\n',)) {
    if (!line.startsWith(prefix,)) continue;
    return line.slice(prefix.length,)
      .trim();
  }
  return ABSENT;
}

/**
 Code point of the character `0`, the first of the ten ASCII digits.
 */
const ASCII_ZERO_CODE = '0'.codePointAt(0,) ?? 0;

/**
 Code point of the character `9`, the last of the ten ASCII digits.
 */
const ASCII_NINE_CODE = '9'.codePointAt(0,) ?? 0;

/**
 Tells whether a text is one or more digits and nothing else, the shape a process directory's name has.

 @param text - text to test

 @returns whether every character is an ASCII digit and the text is not empty

 @example
 ```ts
 isAllDigits('4242',); // true
 isAllDigits('42x2',); // false
 ```
 */
export function isAllDigits(text: string,): boolean {
  if (text === '') return false;
  for (const character of text) {
    /**
     Code of this character, which is a digit only inside the ASCII range.
     */
    const code = character.codePointAt(0,) ?? 0;
    if ((code < ASCII_ZERO_CODE) || (code > ASCII_NINE_CODE)) return false;
  }
  return true;
}

/**
 Reads the first space-separated field of a text, which is the number a kernel file puts first on a line.

 @param text - text whose first field to read

 @returns the first field, or {@link ABSENT} when the text holds none

 @example
 ```ts
 firstFieldOf('67108864 kB',); // '67108864'
 ```
 */
export function firstFieldOf(text: string,): string {
  /**
   The text's fields, without the spacing between them.
   */
  const fields = text.trim()
    .split(' ',)
    .filter(function isNotEmpty(field,): boolean {
      return field !== '';
    },);
  return fields[0] ?? ABSENT;
}

/**
 Tells whether a path exists, so a cgroup directory that Claude Code has not created yet is told apart from one
 that exists without the files a pass needs.

 @param path - file or directory to look for

 @returns false when the path does not exist

 @throws on any failure other than a missing path

 @example
 ```ts
 await pathExists('/sys/fs/cgroup/user.slice',); // true
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  } catch (error) {
    if (isMissingFile(error,)) return false;
    throw error;
  }
}

/**
 Parses a hwmon input's text as a finite number, treating blank or non-numeric content as unmeasured.

 @param text - contents of the sensor file

 @returns the number, or {@link NOT_MEASURED} for blank, non-numeric or non-finite content

 @example
 ```ts
 finiteSensorNumber('61500\n',); // 61500
 finiteSensorNumber('garbage\n',); // NaN
 ```
 */
function finiteSensorNumber(text: string,): number {
  if (text.trim() === ABSENT) return NOT_MEASURED;
  /**
   Number parsed from the sensor text.
   */
  const value = Number(text,);
  return Number.isFinite(value,) ? value : NOT_MEASURED;
}

/**
 Reads a hwmon temperature input and formats it in degrees Celsius with one decimal.

 
 @param dir - hwmon directory, or {@link ABSENT}
 
 @param name - input file name such as `temp1_input`

 @returns degrees Celsius, or an empty string when the sensor is absent

 @example
 ```ts
 await readMilliCelsius({ dir: '/sys/class/hwmon/hwmon4', name: 'temp1_input', },); // '61.5'
 ```
 */
export async function readMilliCelsius({
  dir,
  name,
}: Readonly<{
  dir: string;
  name: string
}>,): Promise<string> {
  if (dir === ABSENT) return ABSENT;
  /**
   Contents of the sensor file, empty when it does not exist.
   */
  const text = await readTextOrEmpty(join(
    dir,
    name,
  ),);
  /**
   Finite sensor reading, or NOT_MEASURED.
   */
  const value = finiteSensorNumber(text,);
  return Number.isNaN(value,) ? ABSENT : (value / MILLI_PER_UNIT).toFixed(1,);
}

/**
 Reads a hwmon fan input and formats it as whole revolutions per minute.

 @param dir - hwmon directory, or {@link ABSENT}

 @param name - input file name such as `fan1_input`

 @returns revolutions per minute, or an empty string when the sensor is absent

 @example
 ```ts
 await readRpm({ dir: '/sys/class/hwmon/hwmon1', name: 'fan1_input', },); // '1509'
 ```
 */
export async function readRpm({
  dir,
  name,
}: Readonly<{
  dir: string;
  name: string
}>,): Promise<string> {
  if (dir === ABSENT) return ABSENT;
  /**
   Contents of the sensor file, empty when it does not exist.
   */
  const text = await readTextOrEmpty(join(
    dir,
    name,
  ),);
  /**
   Finite sensor reading, or NOT_MEASURED.
   */
  const value = finiteSensorNumber(text,);
  return Number.isNaN(value,) ? ABSENT : String(value,);
}

/**
 Reads a hwmon power input and formats it in watts with one decimal.

 
 @param dir - hwmon directory, or {@link ABSENT}
 
 @param name - input file name such as `power1_average`

 @returns watts, or an empty string when the sensor is absent

 @example
 ```ts
 await readMicroWatts({ dir: '/sys/class/hwmon/hwmon2', name: 'power1_average', },); // '12.0'
 ```
 */
export async function readMicroWatts({
  dir,
  name,
}: Readonly<{
  dir: string;
  name: string
}>,): Promise<string> {
  if (dir === ABSENT) return ABSENT;
  /**
   Contents of the sensor file, empty when it does not exist.
   */
  const text = await readTextOrEmpty(join(
    dir,
    name,
  ),);
  /**
   Finite sensor reading, or NOT_MEASURED.
   */
  const value = finiteSensorNumber(text,);
  return Number.isNaN(value,) ? ABSENT : (value / MICRO_PER_UNIT).toFixed(1,);
}
