/**
 Posting one desktop notification.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { throwUnlessShown, } from './answer.ts';
import { packageError, } from './package-error.ts';
import { requestText, } from './request-text.ts';
import { libraryAnswer, } from './rust-library.ts';
import type { PostNotificationOptions, } from './types.ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'desktop-notification', },);

/**
 Posts one notification on the session bus and waits until the notification server has it.

 Await it: a program that ends first loses the notification. The wait ends within the time the Rust crate
 gives each step on the bus, also when the server never answers.

 One to take away again is posted with `postWithdrawableNotification`. Buttons, replacing and progress are left
 out.

 A program installed outside the checkout also gives `libraryFile`, the library file beside it.

 @param libraryFile - library to open, when not the one this package's build made

 @throws DesktopNotificationError when the notification was not shown

 @example
 ```ts
 await postNotification({ appName: 'Disk watcher', title: 'The disk reports errors', urgency: 'critical', },);
 ```
 */
export async function postNotification({
  libraryFile,
  ...notification
}: PostNotificationOptions,): Promise<void> {
  /**
   What the log may name: the title and the body are the person's own and stay out of it.
   */
  const {
    appName,
    channel,
  } = notification;
  try {
    l.debug(`posting a notification of ${appName} on the channel ${channel?.name ?? '(none)'}`,);
    throwUnlessShown(await libraryAnswer({
      request: requestText(notification,),
      ...(libraryFile === undefined ? {} : { libraryFile, }),
    },),);
  }
  catch (error: unknown) {
    l.debug(`the notification was not shown: ${caughtValueText(error,)}`,);
    throw packageError({
      error,
      undone: 'shown',
    },);
  }
  l.debug('the notification server has the notification',);
}
