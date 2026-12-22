/**
 Process identity records for the settings transaction reservation.

 A reservation is reclaimed only when its recorded process is proven gone; its record names
 the process number, start tick, boot identifier, and a per-acquisition nonce.
 */

import { randomUUID, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';

import { isErrorCode, } from './install-settings-error.ts';

//region Constants

/**
 Format marker stored in a reservation owned by this package.
 */
export const LOCK_OWNER_FORMAT = 'pi-resource-limit-install-lock/1' as const;

/**
 Process states that mean the recorded holder no longer runs.
 */
const DEAD_PROCESS_STATES: ReadonlySet<string> = new Set([
  'X',
  'x',
  'Z',
],);

/**
 Index of the process start tick after splitting past the command field of `/proc/<pid>/stat`.
 */
const STAT_START_TICKS_INDEX = 19;

/**
 Sentinel for a platform value that could not be read.
 */
const PLATFORM_ABSENT: unique symbol = Symbol('resource-limit lock platform value absent',);

/**
 Sentinel for text that is not a lock owner record.
 */
export const INVALID_OWNER: unique symbol = Symbol('resource-limit lock owner invalid',);

//endregion Constants

//region Types

/**
 One reservation record naming its holding process.
 */
export type LockOwner = {
  /**
   Record format marker.
   */
  readonly format: typeof LOCK_OWNER_FORMAT;

  /**
   Process identifier that owns the reservation.
   */
  readonly pid: number;

  /**
   Unique value per acquisition, distinguishing two holdings by one process.
   */
  readonly nonce: string;

  /**
   Kernel start tick of the owning process when the platform publishes one.
   */
  readonly startTicks?: number;

  /**
   Boot identifier when the platform publishes one.
   */
  readonly bootId?: string;
};

/**
 One process identity read from `/proc`.
 */
type ProcessStat = {
  /**
   Single-character process state.
   */
  readonly state: string;

  /**
   Kernel start tick of the process.
   */
  readonly startTicks: number;
};

//endregion Types

//region Platform reads

/**
 Reads the boot identifier when the platform publishes one.

 @returns boot identifier text or the absent sentinel

 @example
 ```ts
 const bootId = await readBootId();
 ```
 */
export async function readBootId(): Promise<string | typeof PLATFORM_ABSENT> {
  try {
    /**
     Boot identifier text read from the kernel.
     */
    const text = await readFile(
      '/proc/sys/kernel/random/boot_id',
      { encoding: 'utf8', },
    );
    return text.trim();
  }
  catch (_error) {
    return PLATFORM_ABSENT;
  }
}

/**
 Parses one `/proc/<pid>/stat` line into state and start tick.

 @param text - complete stat line

 @returns parsed state and start tick, or the absent sentinel when malformed

 @example
 ```ts
 const stat = parseProcessStat(await readFile(`/proc/${String(process.pid,)}/stat`, 'utf8'));
 ```
 */
function parseProcessStat(text: string,): ProcessStat | typeof PLATFORM_ABSENT {
  /**
   Position of the closing command parenthesis in the stat line.
   */
  const commandEnd = text.lastIndexOf(')',);
  if (commandEnd === (-1)) {
    return PLATFORM_ABSENT;
  }
  /**
   Fields after the command name in the stat line.
   */
  const fields = text.slice(commandEnd + 2,)
    .split(' ',);
  /**
   Single-character process state.
   */
  const [state,] = fields;
  /**
   Kernel start tick of the process.
   */
  const startTicks = Number(fields[STAT_START_TICKS_INDEX],);
  if ((state === undefined) || (!Number.isSafeInteger(startTicks,))) {
    return PLATFORM_ABSENT;
  }
  return {
    state,
    startTicks,
  };
}

/**
 Reads one process's state and start tick from `/proc`.

 @param pid - process identifier to read

 @returns process state or the absent sentinel when unreadable

 @example
 ```ts
 const stat = await readProcessStat(process.pid);
 ```
 */
async function readProcessStat(pid: number,): Promise<ProcessStat | typeof PLATFORM_ABSENT> {
  try {
    /**
     Stat line read for the requested process.
     */
    const text = await readFile(
      `/proc/${String(pid,)}/stat`,
      { encoding: 'utf8', },
    );
    return parseProcessStat(text,);
  }
  catch (_error) {
    return PLATFORM_ABSENT;
  }
}

/**
 Builds the reservation record for this process.

 @returns the owner record to publish

 @example
 ```ts
 const owner = await currentLockOwner();
 ```
 */
export async function currentLockOwner(): Promise<LockOwner> {
  /**
   Process state and start tick of this process.
   */
  const stat = await readProcessStat(process.pid,);
  /**
   Boot identifier when the platform publishes one.
   */
  const bootId = await readBootId();
  return {
    format: LOCK_OWNER_FORMAT,
    pid: process.pid,
    nonce: randomUUID(),
    ...(stat === PLATFORM_ABSENT ? {} : { startTicks: stat.startTicks, }),
    ...(bootId === PLATFORM_ABSENT ? {} : { bootId, }),
  };
}

//endregion Platform reads

//region Owner records

/**
 One JSON parse outcome, carrying the parsed value or the failure marker.
 */
type ParsedJson =
  | {
    readonly ok: true;
    readonly value: unknown
  }
    | { readonly ok: false };

/**
 Parses JSON text, reporting unparseable text without a thrown value.

 @param text - JSON text to parse

 @returns parsed outcome

 @example
 ```ts
 const parsed = parseJsonText('{"ok":true}');
 ```
 */
function parseJsonText(text: string,): ParsedJson {
  try {
    return {
      ok: true,
      value: JSON.parse(text,),
    };
  }
  catch (_error) {
    return { ok: false, };
  }
}

/**
 Parses and validates a reservation record.

 @param text - file text found at a reservation path

 @returns validated owner record or the invalid sentinel

 @example
 ```ts
 const owner = parseLockOwner(text);
 ```
 */
export function parseLockOwner(text: string,): LockOwner | typeof INVALID_OWNER {
  /**
   Parsed JSON outcome before its value shape is known.
   */
  const parsed = parseJsonText(text,);
  if (!parsed.ok) {
    return INVALID_OWNER;
  }
  /**
   Parsed JSON value before its shape is checked.
   */
  const {value} = parsed;
  if (((typeof value) !== 'object') || (value === null)
    || Array.isArray(value,)) {
    return INVALID_OWNER;
  }
  /**
   Record format marker value to validate.
   */
  const format: unknown = Reflect.get(
    value,
    'format',
  );
  /**
   Process identifier value to validate.
   */
  const pid: unknown = Reflect.get(
    value,
    'pid',
  );
  /**
   Acquisition nonce value to validate.
   */
  const nonce: unknown = Reflect.get(
    value,
    'nonce',
  );
  if (format !== LOCK_OWNER_FORMAT) {
    return INVALID_OWNER;
  }
  if (((typeof pid) !== 'number') || (!Number.isSafeInteger(pid,))
    || (pid <= 0)) {
    return INVALID_OWNER;
  }
  if (((typeof nonce) !== 'string') || (nonce.length === 0)) {
    return INVALID_OWNER;
  }
  /**
   Optional process start tick value to validate.
   */
  const startTicks: unknown = Reflect.get(
    value,
    'startTicks',
  );
  if ((startTicks !== undefined)
    && (((typeof startTicks) !== 'number') || (!Number.isSafeInteger(startTicks,)))) {
    return INVALID_OWNER;
  }
  /**
   Optional boot identifier value to validate.
   */
  const bootId: unknown = Reflect.get(
    value,
    'bootId',
  );
  if ((bootId !== undefined) && ((typeof bootId) !== 'string')) {
    return INVALID_OWNER;
  }
  return {
    format: LOCK_OWNER_FORMAT,
    pid,
    nonce,
    ...(startTicks === undefined ? {} : { startTicks, }),
    ...(bootId === undefined ? {} : { bootId, }),
  };
}

/**
 Says whether two owner records describe one holding.

 @param left - one record

 @param right - another record

 @returns whether every identity field matches

 @example
 ```ts
 const same = sameOwner({ left: owner, right: parsed });
 ```
 */
export function sameOwner({
  left,
  right,
}: {
  readonly left: LockOwner;
  readonly right: LockOwner;
},): boolean {
  return (left.pid === right.pid)
    && (left.nonce === right.nonce)
    && (left.startTicks === right.startTicks)
    && (left.bootId === right.bootId);
}

/**
 Says whether a recorded holder is proven gone.

 @param owner - validated reservation record

 @returns whether no live process matches the record

 @example
 ```ts
 const gone = await holderIsGone({ owner });
 ```
 */
export async function holderIsGone({ owner, }: { readonly owner: LockOwner; },): Promise<boolean> {
  if (owner.bootId !== undefined) {
    /**
     Current boot identifier when the platform publishes one.
     */
    const bootId = await readBootId();
    if ((bootId !== PLATFORM_ABSENT) && (bootId !== owner.bootId)) {
      return true;
    }
  }
  if (owner.pid === process.pid) {
    return false;
  }
  try {
    process.kill(
      owner.pid,
      0,
    );
  }
  catch (error) {
    return isErrorCode({
      error,
      code: 'ESRCH',
    },);
  }
  /**
   Process state and start tick of the recorded holder.
   */
  const stat = await readProcessStat(owner.pid,);
  if (stat === PLATFORM_ABSENT) {
    return false;
  }
  if (DEAD_PROCESS_STATES.has(stat.state,)) {
    return true;
  }
  if (owner.startTicks !== undefined) {
    return stat.startTicks !== owner.startTicks;
  }
  return false;
}

//endregion Owner records
