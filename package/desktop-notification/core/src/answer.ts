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
 Makes the error an answer describes.

 @param answer - lines that do not say what was hoped for

 @param undone - what did not happen to the notification

 @returns the error, with the reason `unreadable-answer` for lines that describe no failure
 */
function failureIn({
  answer,
  undone,
}: {
  readonly answer: string;
  readonly undone: 'shown' | 'withdrawn';
},): DesktopNotificationError {
  /**
   What happened and why in one word; the rest is free text that may hold line breaks.
   */
  const [kind = '', reason = '', ...words] = answer.split('\n',);
  if ((kind !== 'failed') || (!isFailure(reason,))) {
    return new DesktopNotificationError({
      reason: 'unreadable-answer',
      words: `the library gave an answer this package cannot read: ${JSON.stringify(answer,)}`,
      undone,
    },);
  }
  return new DesktopNotificationError({
    reason,
    words: words.join('\n',),
    undone,
  },);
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
  if (answer !== 'shown') {
    throw failureIn({
      answer,
      undone: 'shown',
    },);
  }
}

/**
 Reads the number a withdrawable notification is withdrawn by.

 @param answer - lines written by `package/desktop-notification/c-library/src/answer_text.rs`

 @returns the number, which means something to the library that gave it alone

 @throws DesktopNotificationError when the notification was not shown, or when the answer cannot be read

 @example
 ```ts
 numberOfShown('shown\n1',); // 1
 ```
 */
export function numberOfShown(answer: string,): number {
  /**
   The word, the number in digits, and nothing more.
   */
  const [kind, digits = '', ...more] = answer.split('\n',);
  /**
   The number, which reads back as the digits only when they are nothing but a whole number.
   */
  const number = Number(digits,);
  /**
   Whether the answer is the word and a whole number and nothing else.
   */
  const readable = (kind === 'shown')
    && (more.length === 0)
    && Number.isSafeInteger(number,)
    && (String(number,) === digits);
  if (!readable) {
    throw failureIn({
      answer,
      undone: 'shown',
    },);
  }
  return number;
}

/**
 Returns when the answer says the notification was withdrawn, and throws what it says otherwise.

 @param answer - lines written by `package/desktop-notification/c-library/src/answer_text.rs`

 @throws DesktopNotificationError when the notification was not withdrawn, or when the answer cannot be read

 @example
 ```ts
 throwUnlessWithdrawn('withdrawn',);
 ```
 */
export function throwUnlessWithdrawn(answer: string,): void {
  if (answer !== 'withdrawn') {
    throw failureIn({
      answer,
      undone: 'withdrawn',
    },);
  }
}
