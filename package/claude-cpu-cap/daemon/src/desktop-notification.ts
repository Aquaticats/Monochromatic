/**
 The desktop half of a session-watch alert: one notification through `@monochromatic-dev/desktop-notification-core`, on
 the channel of its kind, started and never awaited.

 The package gives each step on the bus a time of its own and ends the wait itself, so nothing here times a post. A
 notification that could not be shown leaves one line in the watcher's journal and changes nothing else about the pass:
 the alert lines are already in the journal.

 The package's Rust library is a file of its own beside the running bundle, where the installer places it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  DesktopNotificationError,
  postNotification,
  type PostNotificationOptions,
} from '@monochromatic-dev/desktop-notification-core/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import { NOTIFICATION_APP_NAME, } from './constants.ts';
import type { NotifyDesktop, } from './types.ts';

// The one error the package throws, so a test hands the built bundle a failure of the class the bundle looks for.
export { DesktopNotificationError, } from '@monochromatic-dev/desktop-notification-core/ts';

/**
 Title of the request that only opens the library. Nobody sees it: the library refuses that request.
 */
const LIBRARY_CHECK_TITLE = 'Notification library check';

/**
 An urgency the library does not know, which makes a request it reads and refuses.
 */
const UNREADABLE_URGENCY = 'only-to-open-the-library';

/**
 Posts one notification, which is `postNotification` of the notification package; a test hands in a stand-in instead of
 reaching a desktop.
 */
export type PostDesktopNotification = (options: PostNotificationOptions,) => Promise<void>;

/**
 Opens the library file and keeps it open for the life of the process, and shows nothing.

 The notification package opens its library at its first post and has no call that only opens it, so this asks for a
 notification the library cannot read: the library is opened, reads the request, refuses it and reaches no bus. The package
 keeps an opened library, so a running watcher still posts after an install removed the release it started from.

 @param l - logger of the caller

 @param libraryFile - the library beside the running bundle

 @param post - replacement for the package's call, for tests

 @throws DesktopNotificationError when the file cannot be opened

 @throws Error when the file took the request it cannot read, so it is not the library this watcher was built with

 @example
 ```ts
 await openNotificationLibrary({ l, libraryFile: '/releases/one/desktop-notification-linux-x64.so', },);
 ```
 */
export async function openNotificationLibrary({
  l,
  libraryFile,
  post = postNotification,
}: Readonly<{
  l: Logger;
  libraryFile: string;
  post?: PostDesktopNotification;
}>,): Promise<void> {
  /**
   Logger tagged with this function.
   */
  const ol = tagged({
    tag: openNotificationLibrary.name,
    l,
  },);
  /**
   The request the library is to refuse.
   */
  const request: PostNotificationOptions = {
    appName: NOTIFICATION_APP_NAME,
    title: LIBRARY_CHECK_TITLE,
    libraryFile,
  };
  // The types allow only the urgencies the library knows, so the other one is put here.
  Reflect.set(
    request,
    'urgency',
    UNREADABLE_URGENCY,
  );
  try {
    await post(request,);
  } catch (error) {
    if (!((error instanceof DesktopNotificationError) && (error.reason === 'bad-request'))) throw error;
    ol.debug(`opened ${libraryFile}, which refused the unreadable request: ${caughtValueText(error,)}`,);
    return;
  }
  throw new Error(
    `the notification library ${libraryFile} took a request it cannot read, so it is not the one this watcher was built with`,
  );
}

/**
 Builds the channel a watcher pass tells the owner through: one notification per call, started and never awaited, and a
 notification that could not be shown leaving one line for the journal.

 @param l - logger of the pass the notification belongs to

 @param libraryFile - the library beside the running bundle

 @param post - replacement for the package's call, for tests

 @returns the channel a pass hands its alerts to

 @example
 ```ts
 const notify = desktopNotifier({ l, libraryFile, },);
 notify({ title: 'Host memory running short', body: 'ALERT memory-taken-percent=93.2', channel: HOST_MEMORY_CHANNEL, },);
 ```
 */
export function desktopNotifier({
  l,
  libraryFile,
  post = postNotification,
}: Readonly<{
  l: Logger;
  libraryFile: string;
  post?: PostDesktopNotification;
}>,): NotifyDesktop {
  /**
   Logger tagged with this function.
   */
  const nl = tagged({
    tag: desktopNotifier.name,
    l,
  },);
  /**
   Posts one notification and writes one line when it was not shown, never throwing: nothing here may end the watcher.

   @param notification - title, body and channel of the alert
   */
  async function postAndReport(notification: Parameters<NotifyDesktop>[0],): Promise<void> {
    try {
      await post({
        appName: NOTIFICATION_APP_NAME,
        title: notification.title,
        body: notification.body,
        channel: notification.channel,
        libraryFile,
      },);
    } catch (error) {
      nl.warn(`NOTIFICATION-NOT-SENT ${caughtValueText(error,)}`,);
    }
  }
  return function notify(notification: Parameters<NotifyDesktop>[0],): void {
    // Deliberately not awaited: a desktop that is slow, refusing or absent must neither end nor delay the pass.
    void postAndReport(notification,);
  };
}
