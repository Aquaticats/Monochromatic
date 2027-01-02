/**
 Ends one macOS job and removes its folder, leaving a sibling job of the same
 user running alone.

 @module
 */

import { rm, } from 'node:fs/promises';

import { endMacosJobUserProcesses, } from './end-macos-job-user-processes.ts';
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

 @param run - stand-in for running a program, absent for the real runner

 @param uid - the job user's numeric id

 @throws Error when ending the job's processes fails

 @example
 ```ts
 await endMacosJobAndRemoveFolder({ folder: '/Volumes/MacData/job-users/ghjob/work/runner-one', uid: 502 });
 ```
 */
export async function endMacosJobAndRemoveFolder({
  folder,
  run = defaultRunner,
  uid,
}: {
  readonly folder: string;
  readonly run?: CommandRunner;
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
      run,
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
