/**
 Posting one desktop notification.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { throwUnlessShown, } from './answer.ts';
import { libraryAnswer, } from './rust-library.ts';
import type { PostNotificationOptions, } from './types.ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'desktop-notification', },);

/**
 Makes every text of a request one the library can read: half of a surrogate pair, which a text cut at a
 fixed length can end with, becomes U+FFFD.

 @param _key - name of the field, not needed

 @param value - value of the field

 @returns the value, with a well formed text where it was a text
 */
function wellFormed(
  _key: string,
  value: unknown,
): unknown {
  return (typeof value) === 'string' ? value.toWellFormed() : value;
}

/**
 Posts one notification on the session bus and waits until the notification server has it.

 Await it: a program that ends first loses the notification. The wait ends within the time the Rust crate
 gives each step on the bus, also when the server never answers.

 Buttons, replacing, withdrawing and progress are left out.

 @param appName - name of the program, shown in the notification's header

 @param title - the bold line

 @param body - text under the title

 @param urgency - how much it asks for attention

 @param channel - name of the kind of notification

 @param stays - whether it stays until the person dismisses it

 @param sound - whether it may make a sound

 @param appIcon - icon name or picture path of the program

 @param libraryFile - library file of a program installed outside the checkout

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
  libraryFile,
}: PostNotificationOptions,): Promise<void> {
  // The title and the body are the person's own and stay out of the log.
  l.debug(`posting a ${urgency} notification of ${appName} on the channel ${channel ?? '(none)'}`,);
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
    wellFormed,
  );
  throwUnlessShown(await libraryAnswer({
    request,
    libraryFile,
  },),);
  l.debug('the notification server has the notification',);
}
