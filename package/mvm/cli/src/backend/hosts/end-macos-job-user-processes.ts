/**
 Ends every process of one macOS job user.

 @module
 */

import {
  commandFailure,
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Ending the user's processes

/**
 Ends every process of the job user: `pkill -U <uid>` also reaches daemons
 and processes that left their session, where `launchctl bootout user/<uid>`
 did not.

 @param run - stand-in for running a program

 @param uid - user's numeric id

 @throws Error when `pkill` exits with a status other than 0 or 1

 @example
 ```ts
 await endMacosJobUserProcesses({ run, uid: 502 });
 ```
 */
export async function endMacosJobUserProcesses({
  run = defaultRunner,
  uid,
}: {
  readonly run?: CommandRunner;
  readonly uid: number;
},): Promise<void> {
  /**
   Answer of `pkill`.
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
}

//endregion Ending the user's processes
