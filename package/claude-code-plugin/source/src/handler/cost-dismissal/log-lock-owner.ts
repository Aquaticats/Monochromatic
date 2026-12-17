/**
 Process identity written into a cost-dismissal lock directory.

 A lock is taken over only when the process its record names is proven gone,
 never because the lock is old. The record carries the process number, its
 start tick, the boot id and the PID namespace inode so a reused number or a
 lock from another boot cannot read as the same holder.
 .
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';
import { randomUUID, } from 'node:crypto';
import {
  readFile,
  stat,
} from 'node:fs/promises';

/**
 Format marker telling a record this module wrote from other content.
 */
const LOCK_OWNER_FORMAT = 'cost-dismissal-log-lock/1' as const;

/**
 Module logger for platform identity reads that could not answer.
 */
const loggerForOwner = tagged({ tag: 'cost-dismissal-log-lock-owner', },);

/**
 Name of the owner record file inside a lock directory.
 */
const LOCK_OWNER_FILE_NAME = 'owner.json' as const;

/**
 Kernel's per-process stat line, whose fields 3 and 22 are state and start tick.
 */
const PROC_SELF_STAT = '/proc/self/stat' as const;

/**
 This boot's identity, so a record from an earlier boot names no live process.
 */
const PROC_BOOT_ID = '/proc/sys/kernel/random/boot_id' as const;

/**
 This process's PID namespace, whose inode every process inside it reports.
 */
const PROC_SELF_PID_NAMESPACE = '/proc/self/ns/pid' as const;

/**
 Process states that mean the process occupies no instruction any more.
 */
const DEAD_PROCESS_STATES: ReadonlySet<string> = new Set([
  'X',
  'x',
  'Z',
],);

/**
 Errno codes telling that reading a process stat found the process gone.
 */
const PROCESS_GONE_ERROR_CODES: ReadonlySet<string> = new Set([
  'ENOENT',
  'ESRCH',
],);

/**
 Errno codes telling that permission hid a process stat from this reader.
 */
const PROCESS_UNREADABLE_ERROR_CODES: ReadonlySet<string> = new Set([
  'EACCES',
  'EPERM',
],);

/**
 Zero-based index of the start tick after splitting past the command field.
 */
const STAT_START_TICKS_FIELD = 19;

/**
 Signal number zero, which probes whether a process exists.
 */
const EXISTENCE_PROBE_SIGNAL = 0 as const;

/**
 Sentinel for a value this platform did not publish.
 */
const PLATFORM_ABSENT: unique symbol = Symbol('cost-dismissal/log-lock-owner-value-absent',);

/**
 Sentinel returned when text is not an owner record.
 */
/**
 Sentinel returned when text is not a `/proc/<pid>/stat` line.
 */
const NOT_A_STAT_LINE: unique symbol = Symbol('cost-dismissal/log-lock-owner-not-a-stat-line',);

/**
 What a lock record knows about the process that wrote it.
 */
type LockOwnerRecord = {
  /**
   Record format marker.
   */
  readonly format: typeof LOCK_OWNER_FORMAT;

  /**
   Process number that holds the lock.
   */
  readonly pid: number;

  /**
   Process start tick, absent when the platform does not publish one.
   */
  readonly startTicks?: number;

  /**
   Boot id, absent when the platform does not publish one.
   */
  readonly boot?: string;

  /**
   PID namespace inode, absent when the platform exposes none.
   */
  readonly ns?: number;

  /**
   Per-acquisition nonce, so two holdings by one process are distinguishable.
   */
  readonly nonce: string;
};

/**
 One process's state and start tick as this PID namespace shows it.
 */
type ProcessIdentity = {
  /**
   State character from the stat line, or `?` when only an existence probe ran.
   */
  readonly processState: string;

  /**
   Start tick, absent when the platform does not publish one.
   */
  readonly startTicks?: number;
};

/**
 What this process can tell about one recorded holder.
 */
type ProcessObservation =
  | { readonly kind: 'gone'; }
    | {
      readonly kind: 'alive';
      readonly identity: ProcessIdentity
    }
    | { readonly kind: 'unknown'; };

/**
 Reports whether two owner records describe the same holding.

 @param left - the first record, or the absent sentinel

 @param right - the second record, or the absent sentinel

 @returns whether every identity field matches

 @example
 ```ts
 sameOwnerRecord({ left: record, right: record }); // => true
 ```
 */
function sameOwnerRecord(
  {
    left,
    right,
  }: {
    readonly left: LockOwnerRecord | typeof PLATFORM_ABSENT;
    readonly right: LockOwnerRecord | typeof PLATFORM_ABSENT;
  },
): boolean {
  if ((left === PLATFORM_ABSENT) && (right === PLATFORM_ABSENT)) return true;
  if ((left === PLATFORM_ABSENT) || (right === PLATFORM_ABSENT)) return false;
  return (left.pid === right.pid)
    && (left.startTicks === right.startTicks)
    && (left.boot === right.boot)
    && (left.ns === right.ns)
    && (left.nonce === right.nonce);
}

/**
 Reads an optional field from parsed JSON as a number or a sentinel.

 @param value - parsed JSON field under test

 @returns the number when valid, otherwise the sentinel

 @example
 ```ts
 optionalNumber('x'); // => PLATFORM_ABSENT
 ```
 */
function optionalNumber(value: unknown,): number | typeof PLATFORM_ABSENT {
  return ((typeof value) === 'number') && Number.isInteger(value,) ? value : PLATFORM_ABSENT;
}

/**
 One parsed JSON text, or the fact that parsing failed.
 */
type JsonParseOutcome =
  | {
    readonly ok: true;
    readonly value: unknown
  }
    | { readonly ok: false; };

/**
 Parses arbitrary JSON text, logging failure and answering a failure outcome.

 @param text - JSON text to parse

 @returns the parsed value or a failed outcome

 @example
 ```ts
 tryParseJson('{"a":1}');
 ```
 */
function tryParseJson(text: string,): JsonParseOutcome {
  try {
    return {
      ok: true,
      value: JSON.parse(text,),
    };
  } catch (error) {
    loggerForOwner.debug(`lock owner JSON could not be parsed: ${String(error,)}`,);
    return { ok: false, };
  }
}

/**
 Reports whether a parsed JSON value is an object whose fields can be read.

 @param value - parsed JSON value under test

 @returns whether the value is a non-null, non-array object

 @example
 ```ts
 isJsonObject({ a: 1 }); // => true
 ```
 */
function isJsonObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Parses a lock owner record from its JSON text.

 @param text - file content under test

 @returns the record, or a sentinel when the text is not this module's record

 @example
 ```ts
 parseOwnerRecord('{"format":"cost-dismissal-log-lock/1"}');
 ```
 */
function parseOwnerRecord(text: string,): LockOwnerRecord | typeof PLATFORM_ABSENT {
  /**
   Parsed JSON value, or the absent sentinel when the text is not JSON.
   */
  const parsed = tryParseJson(text,);
  if (!parsed.ok) return PLATFORM_ABSENT;
  if (!isJsonObject(parsed.value,)) return PLATFORM_ABSENT;
  /**
   Parsed JSON object whose fields are checked below.
   */
  const candidate = parsed.value;
  if (candidate.format !== LOCK_OWNER_FORMAT) return PLATFORM_ABSENT;
  if (((typeof candidate.pid) !== 'number') || (!Number.isInteger(candidate.pid,))
    || (candidate.pid <= 0))
    return PLATFORM_ABSENT;
  if ((typeof candidate.nonce) !== 'string') return PLATFORM_ABSENT;
  /**
   Parsed start tick, or the absent sentinel.
   */
  const startTicks = optionalNumber(candidate.startTicks,);
  /**
   Parsed boot id, or the absent sentinel.
   */
  const boot = (typeof candidate.boot) === 'string' ? candidate.boot : PLATFORM_ABSENT;
  /**
   Parsed namespace inode, or the absent sentinel.
   */
  const ns = optionalNumber(candidate.ns,);
  return {
    format: LOCK_OWNER_FORMAT,
    pid: candidate.pid,
    ...(startTicks === PLATFORM_ABSENT ? {} : { startTicks, }),
    ...(boot === PLATFORM_ABSENT ? {} : { boot, }),
    ...(ns === PLATFORM_ABSENT ? {} : { ns, }),
    nonce: candidate.nonce,
  };
}

/**
 Reads a file's text, or reports that it could not be read.

 @param path - file path to read

 @returns its text, or the absent sentinel when unreadable

 @example
 ```ts
 await readOptionalText('/proc/sys/kernel/random/boot_id');
 ```
 */
async function readOptionalText(path: string,): Promise<string | typeof PLATFORM_ABSENT> {
  try {
    return await readFile(
      path,
      { encoding: 'utf8', },
    );
  } catch (error) {
    loggerForOwner.debug(`identity source ${path} could not be read: ${String(error,)}`,);
    return PLATFORM_ABSENT;
  }
}

/**
 Reads this boot's identity.

 @returns boot id text, or the absent sentinel when unavailable

 @example
 ```ts
 await bootIdentity();
 ```
 */
async function bootIdentity(): Promise<string | typeof PLATFORM_ABSENT> {
  /**
   Boot id file text, or the absent sentinel.
   */
  const text = await readOptionalText(PROC_BOOT_ID,);
  if (text === PLATFORM_ABSENT) return PLATFORM_ABSENT;
  /**
   Trimmed boot id text.
   */
  const trimmed = text.trim();
  return trimmed === '' ? PLATFORM_ABSENT : trimmed;
}

/**
 Reads the inode of one PID namespace path.

 @param path - `/proc/<pid>/ns/pid` path

 @returns namespace inode, or the absent sentinel when unreadable

 @example
 ```ts
 await pidNamespaceAt('/proc/self/ns/pid');
 ```
 */
async function pidNamespaceAt(path: string,): Promise<number | typeof PLATFORM_ABSENT> {
  try {
    /**
     Metadata of the namespace path.
     */
    const stats = await stat(path,);
    return stats.ino;
  } catch (error) {
    loggerForOwner.debug(`PID namespace path ${path} could not be read: ${String(error,)}`,);
    return PLATFORM_ABSENT;
  }
}

/**
 Parses state and start tick from one `/proc/<pid>/stat` line.

 @param statText - stat file text

 @returns state and start tick, or a sentinel when the text is not a stat line

 @example
 ```ts
 identityFromStat('1 (node) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20');
 ```
 */
function identityFromStat(statText: string,): ProcessIdentity | typeof NOT_A_STAT_LINE {
  /**
   Position of the command field's closing parenthesis.
   */
  const close = statText.lastIndexOf(')',);
  if (close === (-1)) return NOT_A_STAT_LINE;
  /**
   Fields after the command field, the state first.
   */
  const fields = statText.slice(close + 2,)
    .split(' ',);
  /**
   State character of the process.
   */
  const [processState,] = fields;
  if ((processState === undefined) || (processState === '')) return NOT_A_STAT_LINE;
  /**
   Parsed start tick.
   */
  const startTicks = Number(fields[STAT_START_TICKS_FIELD],);
  return Number.isFinite(startTicks,)
    ? {
      processState,
      startTicks,
    }
    : { processState, };
}

/**
 Reads one process's state and start tick as this PID namespace shows it.

 @param pid - process number to inspect

 @returns whether that process is alive, gone, or unreadable

 @example
 ```ts
 await processIdentityOf(process.pid);
 ```
 */
async function processIdentityOf(pid: number,): Promise<ProcessObservation> {
  if ((!Number.isInteger(pid,)) || (pid <= 0)) return { kind: 'gone', };
  try {
    /**
     Stat file text of the process.
     */
    const statText = await readFile(
      `/proc/${String(pid,)}/stat`,
      { encoding: 'utf8', },
    );
    /**
     Parsed identity of the process.
     */
    const identity = identityFromStat(statText,);
    if (identity === NOT_A_STAT_LINE) return { kind: 'unknown', };
    if (DEAD_PROCESS_STATES.has(identity.processState,)) return { kind: 'gone', };
    return {
      kind: 'alive',
      identity,
    };
  } catch (error) {
    /**
     Errno code of the failed read, empty when the error carries none.
     */
    const code = ((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      ? String(error.code,)
      : '';
    loggerForOwner.debug(`process ${String(pid,)} stat read failed with ${code}: ${String(error,)}`,);
    if (errorCodeIn({
      error,
      codes: PROCESS_GONE_ERROR_CODES,
    },)) return { kind: 'gone', };
    if (errorCodeIn({
      error,
      codes: PROCESS_UNREADABLE_ERROR_CODES,
    },)) return { kind: 'unknown', };
    try {
      process.kill(
        pid,
        EXISTENCE_PROBE_SIGNAL,
      );
      return {
        kind: 'alive',
        identity: { processState: '?', },
      };
    } catch (probeError) {
      loggerForOwner.debug(`process ${String(pid,)} existence probe failed: ${String(probeError,)}`,);
      return { kind: 'gone', };
    }
  }
}

/**
 Reads this process's own start tick.

 @returns start tick, or the absent sentinel when unavailable

 @example
 ```ts
 await ownStartTicks();
 ```
 */
async function ownStartTicks(): Promise<number | typeof PLATFORM_ABSENT> {
  /**
   This process's stat file text, or the absent sentinel.
   */
  const text = await readOptionalText(PROC_SELF_STAT,);
  if (text === PLATFORM_ABSENT) return PLATFORM_ABSENT;
  /**
   Parsed identity of this process.
   */
  const identity = identityFromStat(text,);
  if (identity === NOT_A_STAT_LINE) return PLATFORM_ABSENT;
  return identity.startTicks ?? PLATFORM_ABSENT;
}

/**
 Builds the record this process writes when it takes a lock.

 @returns fresh owner record with its own nonce

 @example
 ```ts
 await createSelfOwnerRecord();
 ```
 */
async function createSelfOwnerRecord(): Promise<LockOwnerRecord> {
  /**
   This process's start tick, or the absent sentinel.
   */
  const startTicks = await ownStartTicks();
  /**
   Boot id, or the absent sentinel.
   */
  const boot = await bootIdentity();
  /**
   PID namespace inode, or the absent sentinel.
   */
  const ns = await pidNamespaceAt(PROC_SELF_PID_NAMESPACE,);
  return {
    format: LOCK_OWNER_FORMAT,
    pid: process.pid,
    ...(startTicks === PLATFORM_ABSENT ? {} : { startTicks, }),
    ...(boot === PLATFORM_ABSENT ? {} : { boot, }),
    ...(ns === PLATFORM_ABSENT ? {} : { ns, }),
    nonce: randomUUID(),
  };
}

/**
 What this process can tell about the holder a record names.

 @param record - owner record read from a lock

 @returns `gone` only on proof the named process cannot exist now

 @example
 ```ts
 await holderState(record); // => 'alive'
 ```
 */
async function holderState(record: LockOwnerRecord,): Promise<'gone' | 'alive' | 'unknown'> {
  /**
   This boot's id, or the absent sentinel.
   */
  const currentBoot = await bootIdentity();
  if ((record.boot !== undefined) && (currentBoot !== PLATFORM_ABSENT)
    && (record.boot !== currentBoot))
    return 'gone';
  if (record.ns === undefined) return 'unknown';
  /**
   This process's PID namespace inode, or the absent sentinel.
   */
  const ownNamespace = await pidNamespaceAt(PROC_SELF_PID_NAMESPACE,);
  if (ownNamespace === PLATFORM_ABSENT) return 'unknown';
  if (record.ns !== ownNamespace) return 'unknown';
  /**
   Observation of the recorded process.
   */
  const observation = await processIdentityOf(record.pid,);
  if (observation.kind === 'gone') return 'gone';
  if (observation.kind === 'unknown') return 'unknown';
  if ((record.startTicks === undefined) || (observation.identity
    .startTicks
    === undefined))
    return 'unknown';
  if (observation.identity
    .startTicks
    !== record.startTicks) return 'gone';
  return 'alive';
}

export type { LockOwnerRecord, };

export {
  createSelfOwnerRecord,
  holderState,
  LOCK_OWNER_FILE_NAME,
  PLATFORM_ABSENT,
  parseOwnerRecord,
  sameOwnerRecord,
};
