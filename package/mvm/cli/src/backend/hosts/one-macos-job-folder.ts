/**
 Ends one macOS job and removes its folder, leaving a sibling job of the same
 user running alone.

 @module
 */

import { rm, } from 'node:fs/promises';

import {
  endMacosJobUserProcesses,
  PROCESS_END_POLL_MS,
  PROCESS_END_TIMEOUT_MS,
  waitForProcessesGone,
} from './end-macos-job-user-processes.ts';
import { readJobProcesses, } from './one-macos-jobs-processes.ts';
import {
  commandFailure,
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Ending one job

/**
 Ends a job's processes and removes the job's folder, leaving sibling folders
 and another job of the same user running alone.

 @param folder - the job's folder

 @param pollMs - time between two process-table reads, absent for the default

 @param run - stand-in for running a program, absent for the real runner

 @param timeoutMs - longest wait after each signal, absent for the default

 @param uid - the job user's numeric id

 @throws Error when ending the job's processes fails or a process of the job
 still stands after the forced kill

 @example
 ```ts
 await endMacosJobAndRemoveFolder({ folder: '/Volumes/MacData/job-users/ghjob/work/runner-one', uid: 502 });
 ```
 */
export async function endMacosJobAndRemoveFolder({
  folder,
  pollMs = PROCESS_END_POLL_MS,
  run = defaultRunner,
  timeoutMs = PROCESS_END_TIMEOUT_MS,
  uid,
}: {
  readonly folder: string;
  readonly pollMs?: number;
  readonly run?: CommandRunner;
  readonly timeoutMs?: number;
  readonly uid: number;
},): Promise<void> {
  /**
   The job's process numbers and whether another job of the user stands.
   */
  const {
    otherJobStands,
    pids,
  } = await readJobProcesses({
    folder,
    run,
    uid,
  },);
  if (!otherJobStands) {
    await endMacosJobUserProcesses({
      pollMs,
      run,
      timeoutMs,
      uid,
    },);
  }
  else if (pids.size > 0) {
    /**
     The job's process numbers as text, sorted.
     */
    const numbers = [...pids,]
      .toSorted(function byNumber(
        left: number,
        right: number,
      ): number {
        return left - right;
      },)
      .map(String,);
    /**
     Answer of `kill`.
     */
    const answer = await run({
      args: [
        '-TERM',
        ...numbers,
      ],
      command: 'kill',
    },);
    if ((answer.code !== 0) && (answer.code !== 1)) {
      throw commandFailure({
        answer,
        what: `kill -TERM ${numbers.join(' ',)}`,
      },);
    }
    /**
     Processes of the job still standing after the ask.
     */
    const afterAsk = await waitForProcessesGone({
      deadline: Date.now() + timeoutMs,
      only: pids,
      pollMs,
      run,
      uid,
    },);
    if (afterAsk.length > 0) {
      /**
       Process numbers still standing after the ask, as text.
       */
      const remaining = afterAsk.map(String,);
      /**
       Answer of the forced `kill`.
       */
      const forced = await run({
        args: [
          '-KILL',
          ...remaining,
        ],
        command: 'kill',
      },);
      if ((forced.code !== 0) && (forced.code !== 1)) {
        throw commandFailure({
          answer: forced,
          what: `kill -KILL ${remaining.join(' ',)}`,
        },);
      }
      /**
       Processes of the job still standing after the forced kill.
       */
      const afterKill = await waitForProcessesGone({
        deadline: Date.now() + timeoutMs,
        only: new Set(afterAsk,),
        pollMs,
        run,
        uid,
      },);
      if (afterKill.length > 0) {
        throw new Error(`processes of job ${folder} still stand after kill -KILL ${remaining.join(' ',)}: ${afterKill.join(' ',)}`,);
      }
    }
  }
  await rm(
    folder,
    {
      force: true,
      recursive: true,
    },
  );
}

//endregion Ending one job
