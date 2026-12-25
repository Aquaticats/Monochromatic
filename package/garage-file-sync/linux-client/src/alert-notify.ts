/**
 Shows one desktop notification through the repository's notification package.

 Each of the two kinds of notice has a channel of its own, so System Settings lists "File sync failed" and
 "File sync recovered" and the person can set them apart. A notice sent while logged out, or to a desktop that
 refuses it or does not answer, is not shown. The alert entry does not treat that as success: the state file is
 written only after the desktop took the notice, so the next failed run tries again.

 The package ends each of its waits on the session bus by itself, so no timeout is set here.

 @module
 */

import {
  DesktopNotificationError,
  postNotification,
  type PostNotificationOptions,
} from '@monochromatic-dev/desktop-notification-core/ts';
import type { Notification, } from './alert-message.ts';

/**
 Name of the program, shown in the notification's header.
 */
const APP_NAME = 'Garage sync';

/**
 What sets one kind of notice apart from the other.
 */
type NoticeSettings = Pick<PostNotificationOptions, 'appIcon' | 'channel' | 'stays' | 'urgency'>;

/**
 How each kind of notice asks for attention, and the channel it belongs to.

 A failure is critical, with the error icon, so it stays on screen until dismissed; a recovery is normal, with
 the information icon, so it does not read as the failure it reports the end of. Both channels pop up until the
 person switches one off.
 */
const NOTICE_SETTINGS = {
  failure: {
    urgency: 'critical',
    appIcon: 'dialog-error',
    stays: true,
    channel: {
      name: 'monochromatic-file-sync-failed',
      title: 'File sync failed',
      description: 'The sync of ~/Plain with Garage, or the watcher that starts it, failed',
      icon: 'dialog-error',
      startsWithoutPopUp: false,
    },
  },
  recovery: {
    urgency: 'normal',
    appIcon: 'dialog-information',
    stays: false,
    channel: {
      name: 'monochromatic-file-sync-recovered',
      title: 'File sync recovered',
      description: 'The sync of ~/Plain, or the watcher that starts it, works again after a failure',
      icon: 'dialog-information',
      startsWithoutPopUp: false,
    },
  },
} as const satisfies Readonly<Record<Notification['kind'], NoticeSettings>>;

/**
 What one attempt to show a notice produced.

 `sent` is true only when the desktop took the notice.
 */
export type NotifyOutcome = {
  readonly sent: boolean;
  readonly problem?: string;
};

/**
 Shows one notification and reports whether the desktop took it.
 */
export type NotificationSender = (notification: Readonly<Notification>,) => Promise<NotifyOutcome>;

/**
 Posts one notification and fails when it was not shown: the shape of the notification package's
 `postNotification`.
 */
export type NotificationPoster = (options: PostNotificationOptions,) => Promise<void>;

/**
 Builds the notification sender over one way of posting.

 The poster is a parameter so a test can read what each notice asks for, and drive every failure, without a
 notification server on the machine that runs the tests.

 @param post - posts one notification, and throws when it was not shown

 @returns a sender that shows one notice on its kind's channel and reports why when it was not shown

 @example
 ```ts
 const sendThroughPackage = notificationSender(postNotification,);
 const { sent } = await sendThroughPackage({ kind: 'failure', summary: 'Garage sync failed', body: 'disk full', },);
 ```
 */
export function notificationSender(post: NotificationPoster,): NotificationSender {
  return async function sendNotification(notification,) {
    try {
      await post({
        appName: APP_NAME,
        title: notification.summary,
        body: notification.body,
        ...NOTICE_SETTINGS[notification.kind],
      },);
    } catch (error) {
      // Nothing is thrown on: the caller logs the reason and leaves the streak as it was.
      return {
        sent: false,
        problem: Error.isError(error,) && (error instanceof DesktopNotificationError)
          ? `${error.reason}: ${error.message}`
          : String(error,),
      };
    }
    return { sent: true, };
  };
}

/**
 Shows one desktop notification on the person's session bus.

 @param notification - kind, summary and body to show

 @returns whether the desktop took it, or the reason it did not

 @example
 ```ts
 const { sent } = await sendNotification({ kind: 'failure', summary: 'Garage sync failed', body: 'disk full', },);
 ```
 */
export const sendNotification: NotificationSender = notificationSender(postNotification,);
