/**
 Deletes the parts a take-back removes after a failed create: the job user's
 account record, its group record and its membership of `com.apple.access_ssh`.

 @module
 */

import type {
  CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Take-back helpers

/**
 Removes the job user from `com.apple.access_ssh`.

 @param name - user name

 @param run - stand-in for running a program

 @example
 ```ts
 await removeSshSignInGroup({ name: 'jobuser', run });
 ```
 */
export async function removeSshSignInGroup({
  name,
  run,
}: {
  readonly name: string;
  readonly run: CommandRunner;
},): Promise<void> {
  await run({
    args: [
      '-o',
      'edit',
      '-d',
      name,
      '-t',
      'user',
      'com.apple.access_ssh',
    ],
    command: 'dseditgroup',
  },);
}

/**
 Deletes a job user's account record.

 @param name - user name

 @param run - stand-in for running a program

 @example
 ```ts
 await deleteJobUserRecord({ name: 'jobuser', run });
 ```
 */
export async function deleteJobUserRecord({
  name,
  run,
}: {
  readonly name: string;
  readonly run: CommandRunner;
},): Promise<void> {
  await run({
    args: [
      '-deleteUser',
      name,
    ],
    command: 'sysadminctl',
  },);
}

/**
 Deletes a job user's group record.

 @param name - user name

 @param run - stand-in for running a program

 @example
 ```ts
 await deleteJobUserGroup({ name: 'jobuser', run });
 ```
 */
export async function deleteJobUserGroup({
  name,
  run,
}: {
  readonly name: string;
  readonly run: CommandRunner;
},): Promise<void> {
  await run({
    args: [
      '-o',
      'delete',
      name,
    ],
    command: 'dseditgroup',
  },);
}

//endregion Take-back helpers
