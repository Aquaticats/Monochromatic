/**
 Reading the JSON the connection's stand-ins pass each other.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Instance number the listing gives a machine the world names none for.
 */
export const STAND_IN_INSTANCE_ID = '1234567890123456789';

/**
 Whether a file stands.

 @param path - where

 @returns whether it does

 @example
 ```ts
 await standInFileStands('/x');
 ```
 */
export async function standInFileStands(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error: unknown) {
    process.stderr
      .write(`no file yet: ${String(error,)}\n`,);
    return false;
  }
}

/**
 A parsed JSON object.
 */
export type StandInRecord = Readonly<Record<string, unknown>>;

/**
 Whether a parsed value is an object.

 @param value - parsed value

 @returns whether it is

 @example
 ```ts
 isStandInRecord({ n: 1 }); // true
 ```
 */
export function isStandInRecord(value: unknown,): value is StandInRecord {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The object one line holds.

 @param line - JSON text

 @returns the object

 @throws Error when the line holds no object

 @example
 ```ts
 standInRecordOf('{"n":1}'); // { n: 1 }
 ```
 */
export function standInRecordOf(line: string,): StandInRecord {
  /**
   Parsed value of the line.
   */
  const value: unknown = JSON.parse(line,);
  if (!isStandInRecord(value,))
    throw new Error(`a stand-in line holds no object: ${line}`,);
  return value;
}

/**
 One field's text, empty when it holds none.

 @param record - object

 @param name - field

 @returns the text

 @example
 ```ts
 standInText({ record: { a: 'b' }, name: 'a' }); // 'b'
 ```
 */
export function standInText({
  record,
  name,
}: {
  readonly record: StandInRecord;
  readonly name: string;
},): string {
  /**
   The field.
   */
  const value = record[name];
  return ((typeof value) === 'string') ? value : '';
}

/**
 The stand-in `gcloud`'s world as it stands now.

 @param state - state directory

 @returns the world

 @example
 ```ts
 const world = await standInWorld(state);
 ```
 */
export async function standInWorld(state: string,): Promise<StandInRecord> {
  return standInRecordOf(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),);
}
