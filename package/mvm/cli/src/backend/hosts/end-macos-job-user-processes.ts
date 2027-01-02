/**
 Ends every process of one macOS job user: asks each process to end with
 `pkill -U <uid>`, reads the process table until none of the user's processes
 stands or a bounded wait runs out, forces the rest with `pkill -KILL -U <uid>`,
 reads again, and fails naming any process still standing.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  commandFailure,
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 Longest wait for processes of a user to end after a signal, in milliseconds.
 */
export const PROCESS_END_TIMEOUT_MS: number = 10_000;

/**
 Time between two reads of the process table while processes end, in
 milliseconds.
 */
export const PROCESS_END_POLL_MS: number = 200;

//endregion Constants

//region Reading the process table

/**
 Reads the process table and lists the user's processes still standing,
 restricted to the given process numbers when one is given.

 @param only - process numbers to keep, absent for every process of the user

 @param run - stand-in for running a program

 @param uid - user's numeric id

 @returns sorted process numbers still standing

 @throws Error when `ps` exits with a status other than 0

 @example
 ```ts
 await standingProcesses({ run, uid: 502 });
 ```
 */
async function standingProcesses({
  only,
  run,
  uid,
}: {
  readonly only?: ReadonlySet<number>;
  readonly run: CommandRunner;
  readonly uid: number;
},): Promise<number[]> {
  /**
   Answer of the process table read.
   */
  const answer = await run({
    args: [
      '-axo',
      'pid=,ppid=,uid=',
    ],
    command: 'ps',
  },);
  if (answer.code !== 0) {
    throw commandFailure({
      answer,
      what: 'ps',
    },);
  }
  /**
   Process numbers of the user that still stand.
   */
  const pids: number[] = [];
  /**
   Lines of the `ps` answer.
   */
  const lines = answer.stdout
    .split('\n',);
  for (const line of lines) {
    /**
     Non-empty fields of one `ps` row.
     */
    const fields = line.trim()
      .split(' ',)
      .filter(function nonEmpty(field: string,): boolean {
        return field !== '';
      },);
    /**
     Process number and user id of the row.
     */
    const [
      pidField,
      ,
      uidField,
    ] = fields;
    if ((uidField === undefined) || (Number(uidField,) !== uid))
      continue;
    /**
     Process number of the row.
     */
    const pid = Number(pidField,);
    if ((!Number.isInteger(pid,)) || ((only !== undefined) && (!only.has(pid,))))
      continue;
    pids.push(pid,);
  }
  return pids.toSorted(function byNumber(
    left: number,
    right: number,
  ): number {
    return left - right;
  },);
}

/**
 Reads the process table until no wanted process of the user stands or the
 deadline passes.

 @param deadline - moment after which no more reads are made

 @param only - process numbers to wait for, absent for every process of the user

 @param pollMs - time between two reads

 @param run - stand-in for running a program

 @param uid - user's numeric id

 @returns process numbers still standing at the last read

 @throws Error when `ps` exits with a status other than 0

 @example
 ```ts
 await waitForProcessesGone({ deadline: Date.now() + 500, pollMs: 100, run, uid: 502 });
 ```
 */
export async function waitForProcessesGone({
  deadline,
  only,
  pollMs,
  run,
  uid,
}: {
  readonly deadline: number;
  readonly only?: ReadonlySet<number>;
  readonly pollMs: number;
  readonly run: CommandRunner;
  readonly uid: number;
},): Promise<number[]> {
  /**
   Process numbers still standing at this look.
   */
  const standing = await standingProcesses({
    ...(only === undefined ? {} : { only, }),
    run,
    uid,
  },);
  if ((standing.length === 0) || (Date.now() >= deadline))
    return standing;
  await delay(pollMs,);
  return await waitForProcessesGone({
    ...(only === undefined ? {} : { only, }),
    deadline,
    pollMs,
    run,
    uid,
  },);
}

//endregion Reading the process table

//region Ending the user's processes

/**
 Ends every process of the job user: `pkill -U <uid>` also reaches daemons
 and processes that left their session, where `launchctl bootout user/<uid>`
 did not. After the ask it reads the process table until none of the user's
 processes stands, then forces the rest with `pkill -KILL -U <uid>` and reads
 again until none stands or the wait runs out.

 @param pollMs - time between two process-table reads, absent for the default

 @param run - stand-in for running a program, absent for the real runner

 @param timeoutMs - longest wait after each signal, absent for the default

 @param uid - user's numeric id

 @throws Error when `pkill` exits with a status other than 0 or 1, when `ps`
 exits with a status other than 0, or when a process still stands after the
 forced kill

 @example
 ```ts
 await endMacosJobUserProcesses({ run, uid: 502 });
 ```
 */
export async function endMacosJobUserProcesses({
  pollMs = PROCESS_END_POLL_MS,
  run = defaultRunner,
  timeoutMs = PROCESS_END_TIMEOUT_MS,
  uid,
}: {
  readonly pollMs?: number;
  readonly run?: CommandRunner;
  readonly timeoutMs?: number;
  readonly uid: number;
},): Promise<void> {
  /**
   Answer of the asking `pkill`.
   */
  const answer = await run({
    args: [
      '-U',
      String(uid,),
    ],
    command: 'pkill',
  },);
  if ((answer.code !== 0) && (answer.code !== 1)) {
    throw commandFailure({
      answer,
      what: `pkill -U ${String(uid,)}`,
    },);
  }
  /**
   Processes still standing after the ask.
   */
  const afterAsk = await waitForProcessesGone({
    deadline: Date.now() + timeoutMs,
    pollMs,
    run,
    uid,
  },);
  if (afterAsk.length === 0)
    return;
  /**
   Answer of the forced `pkill`.
   */
  const forced = await run({
    args: [
      '-KILL',
      '-U',
      String(uid,),
    ],
    command: 'pkill',
  },);
  if ((forced.code !== 0) && (forced.code !== 1)) {
    throw commandFailure({
      answer: forced,
      what: `pkill -KILL -U ${String(uid,)}`,
    },);
  }
  /**
   Processes still standing after the forced kill.
   */
  const afterKill = await waitForProcessesGone({
    deadline: Date.now() + timeoutMs,
    pollMs,
    run,
    uid,
  },);
  if (afterKill.length > 0) {
    throw new Error(`processes of user ${String(uid,)} still stand after pkill -KILL -U ${String(uid,)}: ${afterKill.join(' ',)}`,);
  }
}

//endregion Ending the user's processes
