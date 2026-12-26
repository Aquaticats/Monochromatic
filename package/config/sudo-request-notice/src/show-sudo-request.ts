/**
 The notice from the moment sudo asks until it has its answer.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { postWithdrawableNotification, } from '@monochromatic-dev/desktop-notification-core/ts';

import { noticeText, } from './notice-text.ts';
import { readSudoRequest, } from './read-sudo-request.ts';
import {
  sudoProcess,
  sudoWaits,
} from './sudo-process.ts';
import {
  endTurn,
  hasTurn,
  takeTurn,
} from './turn.ts';

/**
 Pause between two looks at sudo: short enough that the notice goes as the person takes the finger off the key.
 */
const LOOK_AGAIN_MILLISECONDS = 100;

/**
 Shows what a sudo process was asked to run, and takes the notice away when sudo stops waiting or starts a newer
 notice, as it does after a wrong password.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the sudo process

 @param starter - its child that started this program

 @param sessionFolder - folder of the person's session, where the notices of one sudo process find each other

 @param libraryFile - the notification library, when it lies beside the installed program

 @throws DesktopNotificationError when the notice was not shown or not withdrawn

 @example
 ```ts
 await showSudoRequest({ process: 4321, starter: 4322, sessionFolder: '/run/user/1000', },);
 ```
 */
export async function showSudoRequest({
  procFolder = '/proc',
  process,
  starter,
  sessionFolder,
  libraryFile,
}: {
  readonly procFolder?: string;
  readonly process: number;
  readonly starter: number;
  readonly sessionFolder: string;
  readonly libraryFile?: string;
},): Promise<void> {
  /**
   The process, recognized before anything else is read about it.
   */
  const sudo = await sudoProcess({
    procFolder,
    process,
    starter,
  },);
  /**
   What it was asked.
   */
  const request = await readSudoRequest({
    procFolder,
    process,
  },);
  if ((!sudo.found) || (!request.found))
    return;
  /**
   The process alone.
   */
  const { value: recognized, } = sudo;
  /**
   Place of this notice among those of the process.
   */
  const turn = await takeTurn({
    folder: sessionFolder,
    process,
    starter,
  },);
  /**
   Gives the place up when this function ends, after the notice is gone.
   */
  await using _place = {
    [Symbol.asyncDispose]: async function giveUp(): Promise<void> {
      await endTurn(turn,);
    },
  };

  /**
   Looks at sudo and for a newer notice.

   @returns whether sudo still waits for the answer this notice is about
   */
  async function stillWaits(): Promise<boolean> {
    return (await hasTurn(turn,)) && (await sudoWaits({
      procFolder,
      sudo: recognized,
    },));
  }
  // Answered before it could be shown, as by a password from a pipe.
  if (!(await stillWaits()))
    return;
  /**
   Taken away when this function ends.
   */
  await using _notice = await postWithdrawableNotification({
    appName: 'sudo',
    appIcon: 'dialog-password',
    ...noticeText(request.value,),
    // It says what a person is about to approve, so it also has to show in do not disturb.
    urgency: 'critical',
    stays: true,
    channel: {
      name: 'monochromatic-sudo-request',
      title: 'Sudo requests',
      description: 'Which command is asking for a key touch or the password',
      icon: 'dialog-password',
      startsWithoutPopUp: false,
    },
    ...(libraryFile === undefined ? {} : { libraryFile, }),
  },);
  // oxlint-disable-next-line no-await-in-loop -- each look comes after the pause that follows the one before it
  while (await stillWaits())
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
    await wait(LOOK_AGAIN_MILLISECONDS,);
}
