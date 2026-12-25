// Posts the watcher's notifications beside the recording and never in its way: handing one over returns at
// once, one post runs at a time, and what waits for it is bounded, so a burst of findings neither holds up the
// matches log nor starts work without end.
//
// Hard evidence and symptoms wait in lines of their own, and evidence is taken first, so a burst of symptoms
// neither delays it nor fills its place. A notification that could not be posted, one that found its line
// full, and one still waiting when the watch ends is said on the watcher's log with the reason; its finding is
// in the matches log either way.

import {
  type DesktopNotification,
  DesktopNotificationError,
} from '@monochromatic-dev/desktop-notification-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  MAX_WAITING_NOTIFICATIONS,
  URGENCY_CRITICAL,
} from './constants.ts';

/**
 Posts one notification and resolves once the desktop has it, as `postNotification` of the notification
 package does.
 */
export type Post = (notification: DesktopNotification) => Promise<void>;

/**
 What the recorder hands notifications to.
 */
export type NotificationQueue = AsyncDisposable & Readonly<{
  /**
   Takes one notification and returns at once.
   */
  add: (notification: DesktopNotification) => void;
}>;

/**
 Builds the queue one run of the watcher posts through. Disposing it posts nothing further, and waits for the
 post that is running, so the process does not end before the desktop has it.
 
 @param post - posts one notification
 
 @param l - the watcher's logger
 
 @param limit - notifications of one urgency that may wait
 
 @returns the queue

 @example
 ```ts
 await using notifications = notificationQueueFor({ post: postNotification, l, },);
 notifications.add(notificationFor({ finding, screen: 'critical', },),);
 ```
 */
export function notificationQueueFor({
  post,
  l,
  limit = MAX_WAITING_NOTIFICATIONS,
}: Readonly<{
  post: Post;
  l: Logger;
  limit?: number;
}>): NotificationQueue {
  /**
   Hard evidence waiting to be posted, oldest first.
   */
  const evidence: DesktopNotification[] = [];
  /**
   Symptoms waiting to be posted, oldest first.
   */
  const symptoms: DesktopNotification[] = [];
  /**
   The posting that is under way, and whether the watch has ended, in properties so no root `let` is needed.
   */
  const worker = {
    posting: false,
    ended: false,
    done: Promise.resolve(),
  };

  /**
   Says that one notification was not shown, and why.
   
   @param why - the reason, its one word first
   
   @param notification - what was not shown
   
   @example
   ```ts
   sayNotShown({ why: 'no-service: no bus', notification, },);
   ```
   */
  function sayNotShown({
    why,
    notification,
  }: Readonly<{
    why: string;
    notification: DesktopNotification;
  }>,): void {
    l.error(`NOTIFY-FAILED ${why}; not shown: ${notification.title}: ${notification.body ?? ''}`,);
  }

  /**
   Posts what waits, one after another, hard evidence first, until both lines are empty.
   */
  async function postWaiting(): Promise<void> {
    for (;;) {
      /**
       The notification whose turn it is.
       */
      const next = evidence.shift() ?? symptoms.shift();
      if (next === undefined) break;
      try {
        /* oxlint-disable-next-line eslint/no-await-in-loop -- one post at a time is the bound on the work a burst starts. */
        await post(next,);
      } catch (error) {
        sayNotShown({
          why: error instanceof DesktopNotificationError ? `${error.reason}: ${error.message}` : String(error,),
          notification: next,
        },);
      }
    }
    // No await lies between the empty lines and this, so nothing can be added unseen.
    worker.posting = false;
  }

  return {
    add(notification: DesktopNotification,): void {
      /**
       The line this notification waits in.
       */
      const line = notification.urgency === URGENCY_CRITICAL ? evidence : symptoms;
      if (worker.ended) {
        sayNotShown({
          why: 'watch-ending: the watcher is stopping',
          notification,
        },);
        return;
      }
      if (line.length >= limit) {
        sayNotShown({
          why: `queue-full: ${String(limit,)} notifications already wait`,
          notification,
        },);
        return;
      }
      line.push(notification,);
      if (!worker.posting) {
        worker.posting = true;
        worker.done = postWaiting();
      }
    },
    async [Symbol.asyncDispose](): Promise<void> {
      worker.ended = true;
      /**
       What still waits, hard evidence first.
       */
      const waiting = [
        ...evidence.splice(0,),
        ...symptoms.splice(0,),
      ];
      for (const notification of waiting) {
        sayNotShown({
          why: 'watch-ending: the watcher is stopping',
          notification,
        },);
      }
      await worker.done;
    },
  };
}
