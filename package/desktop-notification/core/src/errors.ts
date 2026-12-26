/**
 The one error this package throws.

 @module
 */

/**
 Every reason a notification was not shown or not withdrawn. All but the last two are the words the Rust library answers with.
 */
export const DESKTOP_NOTIFICATION_FAILURES = [
  'no-service',
  'refused',
  'not-asked-yet',
  'no-answer',
  'not-built',
  'other',
  'bad-request',
  'panic',
  'library-unavailable',
  'unreadable-answer',
] as const;

/**
 Why a notification was not shown or not withdrawn.

 @example
 ```ts
 const reason: DesktopNotificationFailure = 'no-answer';
 ```
 */
export type DesktopNotificationFailure = typeof DESKTOP_NOTIFICATION_FAILURES[number];

/**
 A notification was not shown, or not withdrawn.

 @example
 ```ts
 throw new DesktopNotificationError({ reason: 'no-service', words: 'no notification service', });
 ```
 */
export class DesktopNotificationError extends Error {
  /**
   Which kind of failure it was.
   */
  public readonly reason: DesktopNotificationFailure;

  /**
   Creates the error of a notification that was not shown, or not withdrawn.

   @param reason - which kind of failure, for a caller that treats kinds differently

   @param words - what the library, the bus or Node said, so a person can act on it

   @param cause - underlying thrown value, when there is one

   @param undone - what did not happen to the notification

   @example
   ```ts
   new DesktopNotificationError({ reason: 'no-answer', words: 'no answer in time', });
   ```
   */
  public constructor({
    reason,
    words,
    cause,
    undone = 'shown',
  }: {
    readonly reason: DesktopNotificationFailure;
    readonly words: string;
    readonly cause?: unknown;
    readonly undone?: 'shown' | 'withdrawn';
  },) {
    super(
      `the desktop notification was not ${undone}: ${words}`,
      { cause, },
    );
    this.name = 'DesktopNotificationError';
    this.reason = reason;
  }
}
