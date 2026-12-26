/**
 One maker at a time per host: a host is held while a machine is made on it, so
 two agents who ask together do not both get the last memory.

 The hold is a file in `mvm`'s own folder on the host, made with an exclusive
 create there. A process that dies while holding leaves the file; the next maker
 reads that its process is gone and replaces it.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { computerMark, } from '../computer-mark.ts';
import type { HostOs, } from './config.ts';
import {
  createHostFileExclusively,
  hostHoldPath,
  readHostText,
  removeHostFileIfMatches,
} from './host-files.ts';

//region Constants

/**
 Milliseconds between tries while another maker holds the host.
 */
const HOLD_POLL_MS = 50;

/**
 Longest a second maker waits for the host before refusing, unless
 `MVM_HOST_HOLD_WAIT_MS` says otherwise.
 */
const DEFAULT_HOLD_WAIT_MS = 120_000;

/**
 Environment variable naming the milliseconds a second maker waits for a held
 host.
 */
export const HOST_HOLD_WAIT_ENV = 'MVM_HOST_HOLD_WAIT_MS';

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
type HoldRecord = {
  readonly attempt: string;
  readonly computer: string;
  readonly createdAt: number;
  readonly pid: number;
  readonly processStart: string;
};

/**
 Marker returned when hold file text is empty or damaged.
 */
const DAMAGED_HOLD: unique symbol = Symbol('hold file text could not be parsed as a holder record');

/**
 Reads a process's start time from `/proc/<pid>/stat`.

 @param pid - process number

 @returns its start field, or empty text when not found

 @example
 ```ts
 await processStartOf(process.pid);
 ```
 */
async function processStartOf(pid: number,): Promise<string> {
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
async function holderIsAliveHere({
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
function holdRecordOf(text: string,): HoldRecord | typeof DAMAGED_HOLD {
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

//region Wait

/**
 How long a second maker waits for a held host.

 @returns milliseconds

 @throws Error when the environment names no whole number above zero

 @example
 ```ts
 const ms = holdWaitMs(); // 120000 when nothing named another bound
 ```
 */
function holdWaitMs(): number {
  /**
   Value the environment names, empty text when unset.
   */
  const value = process.env[HOST_HOLD_WAIT_ENV] ?? '';
  if (value === '')
    return DEFAULT_HOLD_WAIT_MS;
  /**
   The number the value names.
   */
  const ms = Number(value,);
  if ((!Number.isInteger(ms,)) || (ms <= 0)) {
    throw new Error(`${HOST_HOLD_WAIT_ENV} must be a whole number of milliseconds above zero`,);
  }
  return ms;
}

//endregion Wait

//region Taking and releasing

/**
 What one hold attempt found.
 */
type HoldAttempt = {
  readonly held: boolean;
  readonly text: string;
};

/**
 Tries to take the host's hold once.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param computer - this computer's mark

 @returns held, or busy with the holder still alive

 @example
 ```ts
 await tryHoldOnce({ alias: 'a-host', os: 'macos', computer: 'c' });
 ```
 */
async function tryHoldOnce({
  alias,
  computer,
  os,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly os: HostOs;
},): Promise<HoldAttempt> {
  /**
   Path of this host's hold file.
   */
  const path = hostHoldPath(os,);
  /**
   This holder's record.
   */
  const record: HoldRecord = {
    attempt: randomUUID(),
    computer,
    createdAt: Date.now(),
    pid: process.pid,
    processStart: await processStartOf(process.pid,),
  };
  /**
   Text this holder would write.
   */
  const text = JSON.stringify(record,);
  if (await createHostFileExclusively({
    alias,
    os,
    path,
    text,
  },))
    return {
      held: true,
      text,
    };
  /**
   Text of the standing hold file.
   */
  const existing = await readHostText({
    alias,
    os,
    path,
  },);
  /**
   Standing holder, or the damaged marker.
   */
  const holder = holdRecordOf(existing,);
  if (((typeof holder) === 'symbol') || (!await holderIsAliveHere({
    computer,
    record: holder,
  },))) {
    await removeHostFileIfMatches({
      alias,
      os,
      path,
      text: existing,
    },);
    return {
      held: false,
      text: '',
    };
  }
  return {
    held: false,
    text: '',
  };
}

/**
 Waits for the host's hold and takes it, or refuses after the wait bound.

 @param alias - SSH alias of the host

 @param computer - this computer's mark

 @param os - host operating system

 @param startedAt - when the wait began

 @param tries - polls still allowed

 @param waitMs - longest wait

 @returns the holder text written on the host

 @throws Error when another live maker keeps the host past the wait

 @example
 ```ts
 const text = await waitForHold({ alias: 'a-host', os: 'macos', startedAt: Date.now(), waitMs: 1000, tries: 20 });
 ```
 */
async function waitForHold({
  alias,
  computer,
  os,
  startedAt,
  tries,
  waitMs,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly os: HostOs;
  readonly startedAt: number;
  readonly tries: number;
  readonly waitMs: number;
},): Promise<string> {
  /**
   What this try found.
   */
  const attempt = await tryHoldOnce({
    alias,
    computer,
    os,
  },);
  if (attempt.held)
    return attempt.text;
  if ((Date.now() - startedAt) >= waitMs) {
    throw new Error(`host ${alias} is held by another maker, so this machine is not made; wait for that maker to finish, or stop it`,);
  }
  if (tries <= 0) {
    throw new Error(`host ${alias} is held by another maker, so this machine is not made; wait for that maker to finish, or stop it`,);
  }
  await wait(HOLD_POLL_MS,);
  return await waitForHold({
    alias,
    computer,
    os,
    startedAt,
    tries: tries - 1,
    waitMs,
  },);
}

/**
 Takes the host's hold, waiting for another maker to release it.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param waitMs - longest wait for another maker

 @throws Error when another live maker keeps the host past the wait

 @example
 ```ts
 await acquireHostHold({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function acquireHostHold({
  alias,
  os,
  waitMs = holdWaitMs(),
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly waitMs?: number;
},): Promise<void> {
  /**
   When this wait began.
   */
  const startedAt = Date.now();
  /**
   How many polls fit in the wait.
   */
  const tries = Math.max(
    1,
    Math.ceil(waitMs / HOLD_POLL_MS,),
  );
  await waitForHold({
    alias,
    computer: await computerMark(),
    os,
    startedAt,
    tries,
    waitMs,
  },);
}

/**
 Releases the host's hold when this process took it.

 @param alias - SSH alias of the host

 @param os - host operating system

 @example
 ```ts
 await releaseHostHold({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function releaseHostHold({
  alias,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
},): Promise<void> {
  /**
   Path of this host's hold file.
   */
  const path = hostHoldPath(os,);
  /**
   Text of the standing hold file.
   */
  const existing = await readHostText({
    alias,
    os,
    path,
  },);
  if (existing === '')
    return;
  /**
   Standing holder, or the damaged marker.
   */
  const holder = holdRecordOf(existing,);
  /**
   This computer's mark.
   */
  const computer = await computerMark();
  if (((typeof holder) === 'symbol') || (holder.computer !== computer)
    || (holder.pid !== process.pid)) {
    return;
  }
  await removeHostFileIfMatches({
    alias,
    os,
    path,
    text: existing,
  },);
}

/**
 Runs work while holding the host, releasing the hold afterwards.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param fn - work that makes a machine on the host

 @returns what the work answered

 @example
 ```ts
 const made = await withHostHold({ alias: 'a-host', os: 'macos', fn: async () => makeIt() });
 ```
 */
export async function withHostHold<T>({
  alias,
  fn,
  os,
}: {
  readonly alias: string;
  readonly fn: () => Promise<T>;
  readonly os: HostOs;
},): Promise<T> {
  await acquireHostHold({
    alias,
    os,
  },);
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({
        alias,
        os,
      },);
    },
  };
  return await fn();
}

//endregion Taking and releasing
