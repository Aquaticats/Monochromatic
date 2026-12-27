/**
 The daily update's notice to the owner: the channel it posts on, the length of body the desktop gets, and the posting
 that logs why when it cannot be shown.

 @module
 */

import { postNotification, } from './post-notification.ts';
import type { NotificationChannel, } from './types.ts';

//region Telling the owner

/**
 The kind of notification the daily update posts: one entry in System Settings, where the person's switches for it are
 kept under its name. The posting library creates it at the first notification.
 */
export const DAILY_UPDATE_CHANNEL: NotificationChannel = {
  name: 'monochromatic-daily-update',
  title: 'Daily update needs a look',
  description: 'The daily toolchain update stopped or found something',
  icon: 'dialog-warning',
  startsWithoutPopUp: false,
};

/**
 Characters of a notification body that are sent to the desktop.
 */
export const NOTIFICATION_BODY_CHARACTERS = 1_000;

/**
 Sends a desktop notification and writes the same text to the journal.

 The notification has normal urgency and goes away by itself. One that cannot be shown is logged with its reason and
 does not fail the caller, also when the notification library is missing or refuses the request, as one older than its
 sources can. The posting library ends its own wait for a server that does not answer.

 @param title - notification title

 @param body - notification text

 @param post - what posts the notification; a test of a missing library gives its own

 @example
 ```ts
 await notifyOwner({ title: 'Daily toolchain update needs a look', body: 'nothing landed', },);
 ```
 */
export async function notifyOwner({
  title,
  body,
  post = postNotification,
}: {
  readonly title: string;
  readonly body: string;
  readonly post?: typeof postNotification;
},): Promise<void> {
  process.stderr
    .write(`${title}\n${body}\n`,);
  try {
    await post({
      appName: 'toolchain-daily-update',
      appIcon: 'dialog-warning',
      title,
      // The desktop gets the opening; the journal has all of it.
      body: body.slice(
        0,
        NOTIFICATION_BODY_CHARACTERS,
      ),
      channel: DAILY_UPDATE_CHANNEL,
    },);
  }
  catch (error) {
    // A missing desktop must not turn a reported problem into a crash; the journal already has the text.
    process.stderr
      .write(`daily-update: no desktop notification was shown: ${String(error,)}\n`,);
  }
}

//endregion Telling the owner
