/**
 Posting one desktop notification.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { throwUnlessShown, } from './answer.ts';
import { DesktopNotificationError, } from './errors.ts';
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

 Buttons, replacing, withdrawing and progress are left out.

 A program installed outside the checkout also gives `libraryFile`, the library file beside it.

 @param appName - name of the program, shown in the notification's header

 @param title - the bold line

 @param body - text under the title

 @param urgency - how much it asks for attention

 @param channel - kind of notification this is, created where it is missing

 @param stays - whether it stays until the person dismisses it

 @param sound - whether it may make a sound

 @param appIcon - icon name or picture path of the program

 @throws DesktopNotificationError when the notification was not shown

 @example
 ```ts
 await postNotification({ appName: 'Disk watcher', title: 'The disk reports errors', urgency: 'critical', },);
 ```
 */
export async function postNotification({
  appName,
  title,
  body = '',
  urgency = 'normal',
  channel,
  stays = false,
  sound = 'allowed',
  appIcon = '',
  ...location
}: PostNotificationOptions,): Promise<void> {
  try {
    // The title and the body are the person's own and stay out of the log.
    l.debug(`posting a ${urgency} notification of ${appName} on the channel ${channel?.name ?? '(none)'}`,);
    /**
     What the library reads. `JSON.stringify` leaves out a channel that is not there.
     */
    const request = JSON.stringify(
      {
        appName,
        appIcon,
        title,
        body,
        urgency,
        channel,
        stays,
        sound,
      },
      // Half of a surrogate pair, which a text cut at a fixed length can end with, is not a character the
      // library can read, so it becomes U+FFFD.
      function wellFormed(
        _key: string,
        value: unknown,
      ): unknown {
        return (typeof value) === 'string' ? value.toWellFormed() : value;
      },
    );
    throwUnlessShown(await libraryAnswer({
      request,
      ...location,
    },),);
  }
  catch (error: unknown) {
    l.debug(`the notification was not shown: ${caughtValueText(error,)}`,);
    if (error instanceof DesktopNotificationError)
      throw error;
    // What is thrown before the library is asked, as for a value plain JavaScript gave that no JSON can hold.
    throw new DesktopNotificationError({
      reason: 'other',
      words: caughtValueText(error,),
      cause: error,
    },);
  }
  l.debug('the notification server has the notification',);
}
