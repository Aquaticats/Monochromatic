/**
 Turns whatever is thrown on the way to the library into this package's one error.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { DesktopNotificationError, } from './errors.ts';

/**
 Gives the error a caller gets for a thrown value.

 @param error - what was thrown, also before the library was asked, as for a value plain JavaScript gave that no
 JSON can hold

 @param undone - what did not happen to the notification

 @returns the value itself when it is this package's error, and otherwise one with its words

 @example
 ```ts
 throw packageError({ error, undone: 'shown', },);
 ```
 */
export function packageError({
  error,
  undone,
}: {
  readonly error: unknown;
  readonly undone: 'shown' | 'withdrawn';
},): DesktopNotificationError {
  if (error instanceof DesktopNotificationError)
    return error;
  return new DesktopNotificationError({
    reason: 'other',
    words: caughtValueText(error,),
    cause: error,
    undone,
  },);
}
