/**
 One reading of an owner process's start time, namespace and liveness, shared by
 the provider record sweep and the run-commit machine lock.

 @module
 */

import {
  readFile,
  readlink,
} from 'node:fs/promises';

import type {
  ProcessStartAnswer,
  ProviderRecordIo,
} from './provider-record-types.ts';

//region Constants

/**
 Index of the start-time field after the parenthesized process name in
 `/proc/<pid>/stat`: field 22 overall, and field 3 stands at index 0.
 */
const PROCESS_START_FIELD_INDEX = 19;

/**
 Link of a Linux computer's first PID namespace.
 `/usr/include/linux/nsfs.h:51` names this inode `PID_NS_INIT_INO = 0xEFFFFFFCU`
 (4026531836).
 */
export const INITIAL_PID_NAMESPACE_LINK = 'pid:[4026531836]';

//endregion Constants

//region Readings

/**
 Reads one process's start time from `/proc/<pid>/stat`.

 @param pid - process number to read

 @returns its start field when readable, or that it was not found with whether it is proved gone

 @example
 ```ts
 await readProcessStart(process.pid);
 ```
 */
export async function readProcessStart(pid: number,): Promise<ProcessStartAnswer> {
  try {
    /**
     Stat line of the process.
     */
    const text = await readFile(
      `/proc/${String(pid,)}/stat`,
      'utf8',
    );
    /**
     Offset after the process name, whose parentheses may hold spaces.
     */
    const close = text.lastIndexOf(')',);
    if (close === (-1)) {
      return {
        found: false,
        gone: false,
      };
    }
    /**
     Fields after the process name, starting at field 3.
     */
    const fields = text.slice(close + 2,)
      .trim()
      .split(' ',);
    /**
     Start field at index 19 after field 3.
     */
    const start = fields.at(PROCESS_START_FIELD_INDEX,);
    return (start === undefined)
      ? {
        found: false,
        gone: false,
      }
      : {
        found: true,
        start,
      };
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    /**
     Whether the operating system proved the process does not exist.
     */
    const gone = ('code' in error) && ((error.code === 'ENOENT') || (error.code === 'ESRCH'));
    return {
      found: false,
      gone,
    };
  }
}

/**
 Reads one process's start time as text, empty when unreadable.

 @param pid - process number to read

 @returns start field, or empty text

 @example
 ```ts
 await readProcessStartId(process.pid);
 ```
 */
export async function readProcessStartId(pid: number,): Promise<string> {
  /**
   Answer of the stat read.
   */
  const answer = await readProcessStart(pid,);
  return answer.found ? answer.start : '';
}

/**
 Reads one process's PID namespace link.

 @param pid - process number to read, this process when omitted

 @returns namespace identity, or empty text when procfs exposes none

 @example
 ```ts
 await readProcessNamespace();
 ```
 */
export async function readProcessNamespace(pid: number = process.pid,): Promise<string> {
  try {
    return await readlink(`/proc/${String(pid,)}/ns/pid`,);
  }
  catch (error: unknown) {
    // A platform without procfs or a link this account may not read has no identity to compare.
    if (!(Error.isError(error,)))
      throw error;
    return '';
  }
}

/**
 Whether a process number names a live process, counting every failure but
 `ESRCH` as alive.

 @param pid - process number to check

 @returns whether the process is alive or liveness is unproved

 @example
 ```ts
 processNumberIsAlive(process.pid); // true
 ```
 */
export function processNumberIsAlive(pid: number,): boolean {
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
      return error.code !== 'ESRCH';
    return false;
  }
}

//endregion Readings

//region Owner liveness

/**
 The process readings an owner liveness check uses.
 */
export type OwnerProcessIo = Pick<
  ProviderRecordIo,
  'isAlive' | 'processNamespaceOf' | 'processStartOf'
  >;

/**
 Default process readings, from procfs and `process.kill`.
 */
export const DEFAULT_OWNER_PROCESS_IO: OwnerProcessIo = {
  isAlive: processNumberIsAlive,
  processNamespaceOf: readProcessNamespace,
  processStartOf: readProcessStart,
};

/**
 Whether the owner process of a record or lock still lives. Namespace is asked
 before the process number, so an owner in another namespace, or a record
 without a namespace seen outside the first namespace, counts as alive. A stat
 read that failed without proving the process gone also counts as alive.

 @param pid - owner process number

 @param processStart - recorded start time

 @param processNamespace - recorded namespace, absent for an older record

 @param io - process reads, defaulting to procfs

 @returns whether the owner counts as alive

 @example
 ```ts
 const alive = await ownerProcessIsAlive({ pid: 42, processStart: '123', processNamespace: 'pid:[1]' });
 ```
 */
export async function ownerProcessIsAlive({
  io = DEFAULT_OWNER_PROCESS_IO,
  pid,
  processNamespace,
  processStart,
}: {
  readonly io?: OwnerProcessIo;
  readonly pid: number;
  readonly processNamespace?: string;
  readonly processStart: string;
},): Promise<boolean> {
  /**
   Namespace this process lives in now.
   */
  const currentNamespace = await io.processNamespaceOf(process.pid,);
  /**
   Whether the owner recorded a namespace.
   */
  const carriesNamespace = (processNamespace !== undefined) && (processNamespace !== '');
  if (carriesNamespace) {
    if (currentNamespace === '')
      return true;
    if (processNamespace !== currentNamespace)
      return true;
  }
  else if ((currentNamespace !== '') && (currentNamespace !== INITIAL_PID_NAMESPACE_LINK)) {
    return true;
  }
  if (!io.isAlive(pid,))
    return false;
  /**
   Start time read from the live process now.
   */
  const start = await io.processStartOf(pid,);
  if (!start.found)
    return !start.gone;
  if (processStart === '')
    return true;
  return start.start === processStart;
}

//endregion Owner liveness
