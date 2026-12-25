/**
 Reads the answer of the Rust library.

 @module
 */

import {
  DESKTOP_NOTIFICATION_FAILURES,
  DesktopNotificationError,
  type DesktopNotificationFailure,
} from './errors.ts';

/**
 The reasons, for checking a word the library gave.
 */
const FAILURES: ReadonlySet<string> = new Set(DESKTOP_NOTIFICATION_FAILURES,);

/**
 Checks that a word names a reason.

 @param word - second line of a failed answer

 @returns whether it is one this package knows
 */
function isFailure(word: string,): word is DesktopNotificationFailure {
  return FAILURES.has(word,);
}

/**
 Returns when the answer says the notification was shown, and throws what it says otherwise.

 @param answer - lines written by `package/desktop-notification/c-library/src/answer_text.rs`

 @throws DesktopNotificationError when the notification was not shown, or when the answer cannot be read

 @example
 ```ts
 throwUnlessShown('shown',);
 ```
 */
export function throwUnlessShown(answer: string,): void {
  if (answer === 'shown')
    return;
  /**
   What happened and why in one word; the rest is free text that may hold line breaks.
   */
  const [kind = '', reason = '', ...words] = answer.split('\n',);
  if ((kind !== 'failed') || (!isFailure(reason,))) {
    throw new DesktopNotificationError({
      reason: 'unreadable-answer',
      words: `the library gave an answer this package cannot read: ${JSON.stringify(answer,)}`,
    },);
  }
  throw new DesktopNotificationError({
    reason,
    words: words.join('\n',),
  },);
}
