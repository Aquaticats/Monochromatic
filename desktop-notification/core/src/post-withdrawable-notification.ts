/**
 Posting a desktop notification that the program takes away again.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  numberOfShown,
  throwUnlessWithdrawn,
} from './answer.ts';
import { packageError, } from './package-error.ts';
import { requestText, } from './request-text.ts';
import {
  libraryAnswer,
  libraryWithdrawalAnswer,
} from './rust-library.ts';
import type {
  PostNotificationOptions,
  WithdrawableNotification,
} from './types.ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'desktop-notification', },);

/**
 Posts one notification as `postNotification` does, and gives what takes it away again: for a notification about
 something that ends, such as a question that was answered.

 The library keeps the notification and a connection to the bus until it is withdrawn, so withdraw each one.
 Only the process that posted a notification can withdraw it, and one that ends leaves it to the desktop.

 With `stays` it is up until it is withdrawn or dismissed.

 @param libraryFile - library to open, when not the one this package's build made

 @returns the notification that is up

 @throws DesktopNotificationError when the notification was not shown

 @example
 ```ts
 await using waiting = await postWithdrawableNotification({
   appName: 'Disk watcher',
   title: 'Waiting for the disk',
   stays: true,
 },);
 await disk.ready();
 ```
 */
export async function postWithdrawableNotification({
  libraryFile,
  ...notification
}: PostNotificationOptions,): Promise<WithdrawableNotification> {
  /**
   Which library file is asked, for the post and for the withdrawal.
   */
  const location = libraryFile === undefined ? {} : { libraryFile, };

  /**
   Posts the notification.

   @returns the number the library withdraws it by

   @throws DesktopNotificationError when the notification was not shown
   */
  async function post(): Promise<number> {
    try {
      // The title and the body are the person's own and stay out of the log.
      l.debug(`posting a withdrawable notification of ${notification.appName}`,);
      return numberOfShown(await libraryAnswer({
        request: requestText({
          ...notification,
          withdrawable: true,
        },),
        ...location,
      },),);
    }
    catch (error: unknown) {
      l.debug(`the notification was not shown: ${caughtValueText(error,)}`,);
      throw packageError({
        error,
        undone: 'shown',
      },);
    }
  }

  /**
   What the library knows the notification by.
   */
  const number = await post();

  /**
   Asks the library to take the notification away.

   @throws DesktopNotificationError when the notification was not withdrawn
   */
  async function askToWithdraw(): Promise<void> {
    try {
      throwUnlessWithdrawn(await libraryWithdrawalAnswer({
        number,
        ...location,
      },),);
    }
    catch (error: unknown) {
      l.debug(`the notification was not withdrawn: ${caughtValueText(error,)}`,);
      throw packageError({
        error,
        undone: 'withdrawn',
      },);
    }
    l.debug('the notification was withdrawn',);
  }

  /**
   The one withdrawal, once it was asked for: the library uses the number up.
   */
  const asked: { withdrawal?: Promise<void>; } = {};

  /**
   Withdraws the notification, once however often it is called.

   @throws DesktopNotificationError when the notification was not withdrawn
   */
  async function withdraw(): Promise<void> {
    asked.withdrawal ??= askToWithdraw();
    await asked.withdrawal;
  }
  return {
    withdraw,
    [Symbol.asyncDispose]: withdraw,
  };
}
