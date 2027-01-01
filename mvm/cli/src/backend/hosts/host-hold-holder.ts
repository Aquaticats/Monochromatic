/**
 Identity of a hold's holder: what one holder wrote into the hold file and
 whether the process that wrote it still lives on this computer.

 @module
 */

import { readFile, } from 'node:fs/promises';

//region Constants

/**
 Index of the process start field in `/proc/<pid>/stat`: field 22 overall, and
 field 3 stands at index 0.
 */
const PROCESS_START_FIELD_INDEX = 19;

//endregion Constants

//region Holder identity

/**
 What one holder wrote into the hold file.
 */
export type HoldRecord = {
  readonly attempt: string;
  readonly computer: string;
  readonly createdAt: number;
  readonly pid: number;
  readonly processStart: string;
};

/**
 Marker returned when hold file text is empty or damaged.
 */
export const DAMAGED_HOLD: unique symbol = Symbol('hold file text could not be parsed as a holder record');

/**
 Marker returned when an attempt found no standing holder record.
 */
export const NO_HOLDER: unique symbol = Symbol('hold attempt ended with no holder record standing');

/**
 Reads a process's start time from `/proc/<pid>/stat`.

 @param pid - process number

 @returns its start field, or empty text when not found

 @example
 ```ts
 await processStartOf(process.pid);
 ```
 */
export async function processStartOf(pid: number,): Promise<string> {
  try {
    /**
     Stat line of the process.
     */
    const text = await readFile(
      `/proc/${String(pid,)}/stat`,
      'utf8',
    );
    /**
     Offset after the process name.
     */
    const close = text.lastIndexOf(')',);
    if (close === (-1))
      return '';
    /**
     Fields after the process name.
     */
    const fields = text.slice(close + 2,)
      .trim()
      .split(' ',);
    return fields.at(PROCESS_START_FIELD_INDEX,) ?? '';
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return '';
  }
}

/**
 Whether a process number names a live process.

 @param pid - process number

 @returns whether it is alive

 @example
 ```ts
 processIsAlive(process.pid); // true
 ```
 */
function processIsAlive(pid: number,): boolean {
  if (pid <= 0)
    return false;
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error))
      return error.code === 'EPERM';
    return false;
  }
}

/**
 Whether a hold record still names a live maker on this computer.

 @param record - hold record read from the file

 @param computer - this computer's mark

 @returns whether its process is alive here

 @example
 ```ts
 await holderIsAliveHere({ record, computer: 'test-computer' });
 ```
 */
export async function holderIsAliveHere({
  computer,
  record,
}: {
  readonly computer: string;
  readonly record: HoldRecord;
},): Promise<boolean> {
  if (record.computer !== computer)
    return true;
  if (!processIsAlive(record.pid,))
    return false;
  if (record.processStart === '')
    return true;
  /**
   Current start time of the process.
   */
  const start = await processStartOf(record.pid,);
  return (start !== '') && (start === record.processStart);
}

/**
 Parses a hold file's text.

 @param text - file content

 @returns the record, or {@link DAMAGED_HOLD}

 @example
 ```ts
 holdRecordOf('{"attempt":"a","computer":"c","createdAt":1,"pid":2,"processStart":"3"}');
 ```
 */
export function holdRecordOf(text: string,): HoldRecord | typeof DAMAGED_HOLD {
  /**
   Parsed value, or the damaged marker.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return DAMAGED_HOLD;
    }
  })();
  if (((typeof parsed) === 'symbol') || ((typeof parsed) !== 'object')
    || (parsed === null))
    return DAMAGED_HOLD;
  if ((!('attempt' in parsed)) || ((typeof parsed.attempt) !== 'string'))
    return DAMAGED_HOLD;
  if ((!('computer' in parsed)) || ((typeof parsed.computer) !== 'string'))
    return DAMAGED_HOLD;
  if ((!('createdAt' in parsed)) || ((typeof parsed.createdAt) !== 'number'))
    return DAMAGED_HOLD;
  if ((!('pid' in parsed)) || ((typeof parsed.pid) !== 'number'))
    return DAMAGED_HOLD;
  if ((!('processStart' in parsed)) || ((typeof parsed.processStart) !== 'string'))
    return DAMAGED_HOLD;
  return {
    attempt: parsed.attempt,
    computer: parsed.computer,
    createdAt: parsed.createdAt,
    pid: parsed.pid,
    processStart: parsed.processStart,
  };
}

//endregion Holder identity
