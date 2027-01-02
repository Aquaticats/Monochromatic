/**
 Reads one number out of a macOS directory record, and waits a bounded moment
 for a fresh user or group record to answer one.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import type {
  CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 Which kind of directory record a read asks for.
 */
export type DirectoryRecordKind = 'group' | 'user';

/**
 How long a fresh directory record is awaited and how often it is read.
 */
export type DirectoryRecordWait = {
  /**
   Longest wait, in milliseconds.
   */
  readonly timeoutMs?: number;
  /**
   Time between two reads, in milliseconds.
   */
  readonly pollMs?: number;
};

/**
 A number read from a directory record, or none answered yet.
 */
export type DirectoryNumberAnswer = {
  /**
   Whether the record answered its number.
   */
  readonly found: boolean;
  /**
   Number the record answered, zero when absent.
   */
  readonly value: number;
};

//endregion Types

//region Constants

/**
 Longest wait for a fresh user's directory record, in milliseconds.
 */
export const USER_RECORD_WAIT_MS: number = 30_000;

/**
 Longest wait for a fresh group's directory record, in milliseconds.
 */
export const GROUP_RECORD_WAIT_MS: number = 30_000;

/**
 Time between two reads of a fresh directory record, in milliseconds.
 */
export const DIRECTORY_RECORD_POLL_MS: number = 500;

/**
 Digits that make up a directory number.
 */
const DIGITS = '0123456789';

/**
 Lowest group identifier these scripts hand out.
 */
const FIRST_FREE_GROUP_ID = 600;

//endregion Constants

//region Reading a directory number

/**
 Whether text is one or more digits and nothing else.

 @param text - text to scan

 @returns whether every character is a digit and text is not empty

 @example
 ```ts
 isDigits('600'); // true
 ```
 */
function isDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!DIGITS.includes(character,))
      return false;
  }
  return true;
}

/**
 Reads a numeric attribute from `dscl -read` output.

 @param key - attribute name, such as `UniqueID`

 @param output - `dscl` text

 @returns whether the attribute was found and its number

 @example
 ```ts
 attributeNumber({ key: 'UniqueID', output: 'UniqueID: 600\n' });
 ```
 */
export function attributeNumber({
  key,
  output,
}: {
  readonly key: string;
  readonly output: string;
},): DirectoryNumberAnswer {
  /**
   Prefix that starts the line of the named attribute.
   */
  const prefix = `${key}:`;
  for (const line of output.split('\n',)) {
    if (!line.startsWith(prefix,))
      continue;
    /**
     Attribute value without surrounding whitespace.
     */
    const text = line.slice(prefix.length,)
      .trim();
    if (isDigits(text,)) {
      return {
        found: true,
        value: Number(text,),
      };
    }
  }
  return {
    found: false,
    value: 0,
  };
}

//endregion Reading a directory number

//region Choosing a group identifier

/**
 Lists the numbers of a `dscl -list` two-column table.

 @param output - `dscl` text

 @returns used numbers

 @example
 ```ts
 listedNumbers('root 0\nstaff 20\n');
 ```
 */
export function listedNumbers(output: string,): readonly number[] {
  /**
   Numbers read so far.
   */
  const numbers: number[] = [];
  for (const line of output.split('\n',)) {
    /**
     Non-empty fields of one row.
     */
    const fields = line.trim()
      .split(' ',)
      .filter(function nonEmpty(field: string,): boolean {
        return field !== '';
      },);
    /**
     Last field of the row, which names the number.
     */
    const last = fields.at(-1,);
    if ((last === undefined) || (!Number.isInteger(Number(last,))))
      continue;
    numbers.push(Number(last,),);
  }
  return numbers;
}

/**
 Chooses the first free group identifier at or above the lowest one these
 scripts hand out.

 @param used - group identifiers already taken

 @returns free identifier

 @throws Error when no identifier up to one past the used count is free

 @example
 ```ts
 freeGroupId([600, 601]); // 602
 ```
 */
export function freeGroupId(used: readonly number[],): number {
  /**
   Group identifiers already taken, for one lookup each.
   */
  const taken = new Set(used,);
  for (
    let candidate = FIRST_FREE_GROUP_ID;
    candidate <= (FIRST_FREE_GROUP_ID + used.length);
    candidate += 1
  ) {
    if (!taken.has(candidate,))
      return candidate;
  }
  throw new Error('no group identifier is free above the lowest one',);
}

//endregion Choosing a group identifier

//region Waiting for a fresh record

/**
 Reads a directory record until it answers its number or the deadline passes.

 @param attribute - attribute the record answers

 @param deadline - moment after which no more reads are made

 @param path - record path `dscl` reads

 @param pollMs - time between two reads

 @param run - stand-in for running a program

 @returns whether the record answered and its number

 @example
 ```ts
 await pollDirectoryRecord({ attribute: 'UniqueID', deadline: Date.now() + 500, path: '/Users/mvm', pollMs: 100, run });
 ```
 */
async function pollDirectoryRecord({
  attribute,
  deadline,
  path,
  pollMs,
  run,
}: {
  readonly attribute: string;
  readonly deadline: number;
  readonly path: string;
  readonly pollMs: number;
  readonly run: CommandRunner;
},): Promise<DirectoryNumberAnswer> {
  /**
   Answer of one `dscl` read.
   */
  const answer = await run({
    args: [
      '/Local/Default',
      '-read',
      path,
    ],
    command: 'dscl',
  },);
  /**
   Number the read answered.
   */
  const found = attributeNumber({
    key: attribute,
    output: answer.stdout,
  },);
  if (found.found || (Date.now() >= deadline))
    return found;
  await delay(pollMs,);
  return await pollDirectoryRecord({
    attribute,
    deadline,
    path,
    pollMs,
    run,
  },);
}

/**
 Waits until a fresh directory record answers its numeric attribute, with a
 bound of its own.

 @param kind - whether the record is a user or a group

 @param name - user or group name

 @param recordWait - wait settings, absent for the defaults

 @param run - stand-in for running a program

 @returns the attribute number

 @throws Error when the bound runs out before the record answers

 @example
 ```ts
 await waitForDirectoryNumber({ kind: 'user', name: 'mvm', run });
 ```
 */
export async function waitForDirectoryNumber({
  kind,
  name,
  recordWait,
  run,
}: {
  readonly kind: DirectoryRecordKind;
  readonly name: string;
  readonly recordWait?: DirectoryRecordWait;
  readonly run: CommandRunner;
},): Promise<number> {
  /**
   Attribute the record answers.
   */
  const attribute = (kind === 'user') ? 'UniqueID' : 'PrimaryGroupID';
  /**
   Longest wait before the question is given up.
   */
  const timeoutMs = recordWait?.timeoutMs ?? (
    (kind === 'user') ? USER_RECORD_WAIT_MS : GROUP_RECORD_WAIT_MS
  );
  /**
   Answer of the bounded reads.
   */
  const found = await pollDirectoryRecord({
    attribute,
    deadline: Date.now() + timeoutMs,
    path: (kind === 'user') ? `/Users/${name}` : `/Groups/${name}`,
    pollMs: recordWait?.pollMs ?? DIRECTORY_RECORD_POLL_MS,
    run,
  },);
  if (!found.found) {
    throw new Error(`created ${kind} ${name} has no ${attribute} after ${String(timeoutMs,)} ms`,);
  }
  return found.value;
}

//endregion Waiting for a fresh record
