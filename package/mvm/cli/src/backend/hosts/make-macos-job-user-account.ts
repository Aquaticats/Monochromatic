/**
 Makes the macOS job user and its group: a group of its own above the lowest
 free identifier, a hidden user outside `staff` with a random password made here
 and handed to `sysadminctl` only on standard input, and membership of
 `com.apple.access_ssh` when that group limits remote login.

 @module
 */

import { randomBytes, } from 'node:crypto';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  freeGroupId,
  listedNumbers,
  waitForDirectoryNumber,
  type DirectoryRecordWait,
} from './macos-job-user-directory-record.ts';
import {
  deleteJobUserGroup,
  deleteJobUserRecord,
} from './delete-macos-job-user-account.ts';
import {
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 How many times a fresh user's group membership is checked before it is given
 up.
 */
const STAFF_SETTLE_TRIES = 10;

/**
 Time between two checks of a fresh user's group membership, in milliseconds.
 */
const STAFF_SETTLE_PAUSE_MS = 1_000;

/**
 Random bytes of the password handed to `sysadminctl` on standard input.
 */
const PASSWORD_RANDOM_BYTES = 32;

//endregion Constants

//region Types

/**
 What making the job user's account made.
 */
export type MadeJobUserAccount = {
  /**
   Group identifier of the new group.
   */
  readonly gid: number;
  /**
   User identifier the new account answers.
   */
  readonly uid: number;
};

//endregion Types

//region Settling the fresh account

/**
 Checks whether a fresh user is still in `staff`, waits for the directory cache
 to settle and checks again until it left or the tries run out.

 @param attempt - check number this call makes, starting at one

 @param name - user name

 @param run - stand-in for running a program

 @throws Error when the user is still in `staff` after the last try

 @example
 ```ts
 await settleOutOfStaff({ attempt: 1, name: 'jobuser', run });
 ```
 */
async function settleOutOfStaff({
  attempt,
  name,
  run,
}: {
  readonly attempt: number;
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
      'staff',
    ],
    command: 'dseditgroup',
  },);
  /**
   Answer of the membership check.
   */
  const staffMember = await run({
    args: [
      '-o',
      'checkmember',
      '-m',
      name,
      'staff',
    ],
    command: 'dseditgroup',
  },);
  if (staffMember.code !== 0)
    return;
  if (attempt >= STAFF_SETTLE_TRIES) {
    throw new Error(`user ${name} is still in the staff group`,);
  }
  await delay(STAFF_SETTLE_PAUSE_MS,);
  await settleOutOfStaff({
    attempt: attempt + 1,
    name,
    run,
  },);
}

/**
 Allows the job user to sign in over SSH through `com.apple.access_ssh` when
 that group limits remote login.

 @param log - receives progress lines

 @param name - user name

 @param run - stand-in for running a program

 @returns whether this call added the user to the group

 @throws Error when adding the user to the group fails

 @example
 ```ts
 await addSshSignInGroup({ log, name: 'jobuser', run });
 ```
 */
export async function addSshSignInGroup({
  log,
  name,
  run,
}: {
  readonly log: (line: string,) => void;
  readonly name: string;
  readonly run: CommandRunner;
},): Promise<boolean> {
  /**
   Answer of the group read.
   */
  const accessSsh = await run({
    args: [
      '/Local/Default',
      '-read',
      '/Groups/com.apple.access_ssh',
    ],
    command: 'dscl',
  },);
  if (accessSsh.code !== 0) {
    log('step: com.apple.access_ssh is absent, so remote login is not limited by it',);
    return false;
  }
  /**
   Answer of the membership check.
   */
  const member = await run({
    args: [
      '-o',
      'checkmember',
      '-m',
      name,
      'com.apple.access_ssh',
    ],
    command: 'dseditgroup',
  },);
  if (member.code === 0) {
    log(`step: allow SSH sign-in through com.apple.access_ssh for ${name}`,);
    return false;
  }
  requireOk({
    answer: await run({
      args: [
        '-o',
        'edit',
        '-a',
        name,
        '-t',
        'user',
        'com.apple.access_ssh',
      ],
      command: 'dseditgroup',
    },),
    what: 'add to com.apple.access_ssh',
  },);
  log(`step: allow SSH sign-in through com.apple.access_ssh for ${name}`,);
  return true;
}

//endregion Settling the fresh account

//region Making the account

/**
 Makes the job user's group and user record, hides the user and takes it out of
 `staff`.

 @param home - the account's home folder

 @param log - receives progress lines

 @param name - user name

 @param recordWait - wait settings of a fresh directory record, absent for the defaults

 @param run - stand-in for running a program

 @param work - the account's work folder

 @returns the group and user identifiers

 @throws Error when a step fails

 @example
 ```ts
 await makeMacosJobUserAccount({ home, log, name: 'jobuser', run, work });
 ```
 */
export async function makeMacosJobUserAccount({
  home,
  log,
  name,
  recordWait,
  run,
  work,
}: {
  readonly home: string;
  readonly log: (line: string,) => void;
  readonly name: string;
  readonly recordWait?: DirectoryRecordWait;
  readonly run: CommandRunner;
  readonly work: string;
},): Promise<MadeJobUserAccount> {
  /**
   Answer of the group list.
   */
  const groups = await run({
    args: [
      '/Local/Default',
      '-list',
      '/Groups',
      'PrimaryGroupID',
    ],
    command: 'dscl',
  },);
  /**
   Group identifier the new group takes.
   */
  const gid = freeGroupId(listedNumbers(groups.stdout,),);
  /**
   Random password handed to `sysadminctl` only on standard input.
   */
  const password = randomBytes(PASSWORD_RANDOM_BYTES,)
    .toString('base64url',);
  /**
   What this call has made so far, so a failed step takes it back.
   */
  const made = {
    /**
     Whether the group record stands.
     */
    group: false,
    /**
     Whether the user record stands.
     */
    user: false,
  };
  try {
    log(`step: create group ${name} with GID ${String(gid,)}`,);
    requireOk({
      answer: await run({
        args: [
          '-o',
          'create',
          '-i',
          String(gid,),
          name,
        ],
        command: 'dseditgroup',
      },),
      what: 'create group',
    },);
    made.group = true;
    await waitForDirectoryNumber({
      kind: 'group',
      name,
      ...(recordWait === undefined ? {} : { recordWait, }),
      run,
    },);
    log(`step: create user ${name} with home ${home} and work folder ${work}`,);
    requireOk({
      answer: await run({
        args: [
          '-addUser',
          name,
          '-fullName',
          'GitHub job user',
          '-shell',
          '/bin/zsh',
          '-home',
          home,
          '-GID',
          String(gid,),
          '-password',
          '-',
        ],
        command: 'sysadminctl',
        input: `${password}\n`,
      },),
      what: 'create user',
    },);
    made.user = true;
    /**
     User identifier the new account answers.
     */
    const uid = await waitForDirectoryNumber({
      kind: 'user',
      name,
      ...(recordWait === undefined ? {} : { recordWait, }),
      run,
    },);
    requireOk({
      answer: await run({
        args: [
          '/Local/Default',
          '-create',
          `/Users/${name}`,
          'IsHidden',
          '1',
        ],
        command: 'dscl',
      },),
      what: 'hide user',
    },);
    await run({
      args: [name,],
      command: 'id',
    },);
    await settleOutOfStaff({
      attempt: 1,
      name,
      run,
    },);
    log(`step: ensure ${name} is not in staff`,);
    return {
      gid,
      uid,
    };
  }
  catch (error: unknown) {
    if (made.user) {
      await deleteJobUserRecord({
        name,
        run,
      },);
      log(`take back: user ${name}`,);
    }
    if (made.group) {
      await deleteJobUserGroup({
        name,
        run,
      },);
      log(`take back: group ${name}`,);
    }
    throw error;
  }
}

//endregion Making the account
