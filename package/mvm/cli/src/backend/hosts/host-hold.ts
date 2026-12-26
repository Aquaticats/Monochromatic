/* oxlint-disable tsdoc/require-example, no-await-in-loop, unicorn/no-lonely-if -- a hold is claimed one exclusive create at a time in a retry loop */
/**
 One maker at a time per host: a host is held while a machine is made on it, so
 two agents who ask together do not both get the last memory.

 The hold is an exclusive file under the account's data folder. A process that
 dies while holding leaves the file; the next maker sees its process is gone and
 takes it.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  open,
  readFile,
  readdir,
  unlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { DATA_DIR, } from '../../config.ts';
import { computerMark, } from '../computer-mark.ts';

//region Constants

/**
 Folder holding host holds.
 */
const HOST_HOLDS_FOLDER_NAME = 'host-holds';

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
const NO_HOLD_RECORD: unique symbol = Symbol('hold file text was empty or damaged');

/**
 One holder recorded in the hold file.
 */
type HoldRecord = {
  readonly pid: number;
  readonly processStart: string;
  readonly computer: string;
};

/**
 Reads a process's start time from `/proc/<pid>/stat`.

 @param pid - process number

 @returns its start field, or empty text when not found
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
 Whether a hold record still names a live maker.

 @param record - hold record read from the file

 @returns whether its process is alive
 */
async function holderIsAlive(record: HoldRecord,): Promise<boolean> {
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
 Parses a hold file's text, or answers `undefined` when it is damaged.

 @param text - file content

 @returns the record, or undefined
 */
function holdRecordOf(text: string,): HoldRecord | typeof NO_HOLD_RECORD {
  try {
    /**
     Parsed value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return NO_HOLD_RECORD;
    if ((!('pid' in parsed)) || ((typeof parsed.pid) !== 'number'))
      return NO_HOLD_RECORD;
    if ((!('processStart' in parsed)) || ((typeof parsed.processStart) !== 'string'))
      return NO_HOLD_RECORD;
    if ((!('computer' in parsed)) || ((typeof parsed.computer) !== 'string'))
      return NO_HOLD_RECORD;
    return {
      computer: parsed.computer,
      pid: parsed.pid,
      processStart: parsed.processStart,
    };
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return NO_HOLD_RECORD;
  }
}

//endregion Holder identity

//region Path and wait

/**
 Environment variable moving the folder holding host holds, for tests and
 throwaway homes.
 */
export const HOST_HOLDS_DIR_ENV = 'MVM_HOST_HOLDS_DIR';

/**
 Folder holding host holds.

 @returns absolute folder path
 */
export function hostHoldsFolder(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HOST_HOLDS_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    DATA_DIR,
    HOST_HOLDS_FOLDER_NAME,
  );
}

/**
 Path of one host's hold file, named by a hash of the alias.

 @param alias - SSH alias of the host

 @returns absolute path
 */
export function hostHoldFile(alias: string,): string {
  /**
   Hash naming the hold file.
   */
  const hash = createHash('sha256',)
    .update(alias,)
    .digest('hex',)
    .slice(
    0,
    16,
    );
  return join(
    hostHoldsFolder(),
    `${hash}.lock`,
  );
}

/**
 How long a second maker waits for a held host.

 @returns milliseconds

 @throws Error when the environment names no whole number above zero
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

//endregion Path and wait

//region Taking and releasing

/**
 Takes the host's hold, waiting for another maker to release it.

 @param alias - SSH alias of the host

 @param waitMs - longest wait for another maker

 @throws Error when another live maker keeps the host past the wait

 @example
 ```ts
 await acquireHostHold({ alias: 'a-host' });
 ```
 */
export async function acquireHostHold({
  alias,
  waitMs = holdWaitMs(),
}: {
  readonly alias: string;
  readonly waitMs?: number;
},): Promise<void> {
  /**
   Folder holding hold files.
   */
  const folder = hostHoldsFolder();
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Path of this host's hold file.
   */
  const path = hostHoldFile(alias,);
  /**
   When this wait began.
   */
  const startedAt = Date.now();
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- the claim is one exclusive create at a time
      await using handle = await open(
        path,
        'wx',
      );
      /**
       This holder's record.
       */
      const record: HoldRecord = {
        computer: await computerMark(),
        pid: process.pid,
        processStart: await processStartOf(process.pid,),
      };
      // oxlint-disable-next-line no-await-in-loop -- one write for the claim
      await handle.writeFile(
        JSON.stringify(record,),
        'utf8',
      );
      return;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'EEXIST'))) {
        throw error;
      }
    }
    /**
     Record of the maker that holds the host.
     */
    let holder: HoldRecord | typeof NO_HOLD_RECORD = NO_HOLD_RECORD;
    try {
      // oxlint-disable-next-line no-await-in-loop -- reading the holder of the exclusive file just refused
      holder = holdRecordOf(await readFile(
        path,
        'utf8',
      ),);
    }
    catch (error: unknown) {
      // The holder may have released between the claim and the read.
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))) {
        if (!Error.isError(error,))
          throw error;
      }
    }
    if (((typeof holder) !== 'symbol') && (!await holderIsAlive(holder))) {
      // oxlint-disable-next-line no-await-in-loop -- clearing the stale hold before trying the claim again
      await unlink(path,);
      continue;
    }
    if ((holder === undefined) && ((await readdir(folder,)).includes(join(
      path,
    )
      .slice(folder.length + 1,),))) {
      // A damaged hold is taken as stale: no live maker can be read from it.
      try {
        // oxlint-disable-next-line no-await-in-loop -- clearing a damaged hold before trying the claim again
        await unlink(path,);
        continue;
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
    }
    if ((Date.now() - startedAt) >= waitMs) {
      throw new Error(`host ${alias} is held by another maker, so this machine is not made; wait for that maker to finish, or stop it`,);
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate wait for the other maker to release the host
    await wait(HOLD_POLL_MS,);
  }
}

/**
 Releases the host's hold, doing nothing when this process does not hold it.

 @param alias - SSH alias of the host
 */
export async function releaseHostHold({ alias, }: { readonly alias: string; },): Promise<void> {
  try {
    await unlink(hostHoldFile(alias,),);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return;
    throw error;
  }
}

/**
 Runs work while holding the host, releasing the hold afterwards.

 @param alias - SSH alias of the host

 @param fn - work that makes a machine on the host

 @returns what the work answered

 @example
 ```ts
 const made = await withHostHold({ alias: 'a-host', fn: async () => makeIt() });
 ```
 */
export async function withHostHold<T>({
  alias,
  fn,
}: {
  readonly alias: string;
  readonly fn: () => Promise<T>;
},): Promise<T> {
  await acquireHostHold({ alias, },);
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({ alias, },);
    },
  };
  return await fn();
}

//endregion Taking and releasing
