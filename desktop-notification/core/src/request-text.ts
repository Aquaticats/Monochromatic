/**
 The request the Rust library reads.

 @module
 */

import type { DesktopNotification, } from './types.ts';

/**
 Writes one notification as the JSON text `package/desktop-notification/c-library/src/request.rs` reads.

 @param appName - name of the program

 @param title - the bold line

 @param body - text under the title

 @param urgency - how much it asks for attention

 @param channel - kind of notification this is

 @param stays - whether it stays until it is dismissed or withdrawn

 @param sound - whether it may make a sound

 @param appIcon - icon name or picture path of the program

 @param withdrawable - whether the library is to keep it for a withdrawal; left out of the text otherwise, so that
 a library built before withdrawing existed reads an ordinary request as before

 @returns the text

 @throws when a value plain JavaScript gave cannot be written as JSON

 @example
 ```ts
 requestText({ appName: 'Disk watcher', title: 'The disk reports errors', },);
 ```
 */
export function requestText({
  appName,
  title,
  body = '',
  urgency = 'normal',
  channel,
  stays = false,
  sound = 'allowed',
  appIcon = '',
  withdrawable,
}: DesktopNotification & { readonly withdrawable?: true; },): string {
  // `JSON.stringify` leaves out a field without a value.
  return JSON.stringify(
    {
      appName,
      appIcon,
      title,
      body,
      urgency,
      channel,
      stays,
      sound,
      withdrawable,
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
}
