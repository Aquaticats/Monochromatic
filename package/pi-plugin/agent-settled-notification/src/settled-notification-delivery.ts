/**
 Posts the settled-agent notification, and posts it again when the desktop answers with a refusal.

 Plasma refuses a notification that repeats the one it accepted less than 1000 ms before (see
 `./notification-payload.ts`), and settlements arrive in bursts: two agents in one folder settling together post
 the same words. Waiting past that window clears the refusal, so those posts are repeated. `postNotification`
 reports the refusal with the reason `other`, which holds every error the notification server answers with.

 No other failure is repeated: an unanswered notification may still be shown, so a second one could show it twice,
 and a missing desktop, a policy or a defect does not end by waiting.

 Every step on the bus is bounded by the notification crate, so this module adds no deadline of its own.

 Nothing here runs on Pi's settlement path: the registration starts a delivery and returns, and this work
 finishes in the background whichever way it ends.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  DesktopNotificationError,
  postNotification,
  type DesktopNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Wait before the first repeat.

 Longer than the 1000 ms Plasma refuses a repeat for, and than the 1 183 ms one repeated notification was
 measured to stay refused on this host at load average 81 to 96.
 */
const RETRY_DELAY_AFTER_MEASURED_WINDOW_MS = 1_500;

/**
 Wait before the second repeat.

 Covers a further agent settling from the same working folder inside the first window, whose repeat lands
 together with this one.
 */
const RETRY_DELAY_AFTER_REPEAT_COLLISION_MS = 3_000;

/**
 Waits tried after a refused post, in order.
 */
const NOTIFICATION_DELAYS_BEFORE_RETRY_MS: readonly number[] = [
  RETRY_DELAY_AFTER_MEASURED_WINDOW_MS,
  RETRY_DELAY_AFTER_REPEAT_COLLISION_MS,
];

/**
 Root logger for posting the notification.
 */
const l = tagged({ tag: 'pi-agent-settled-notification', },);

//endregion Constants

//region Types

/**
 Posts one notification, as `postNotification` does; replaceable for tests.
 */
type NotificationPoster = (notification: DesktopNotification,) => Promise<void>;

/**
 Injectable delay, so a repeat can be verified without waiting it out.
 */
type NotificationDelay = (milliseconds: number,) => Promise<unknown>;

/**
 Everything one delivery needs, with each boundary replaceable for tests.
 */
type SettledNotificationDelivery = {
  /**
   What is posted.
   */
  readonly notification: DesktopNotification;

  /**
   Replacement for `postNotification` for tests.
   */
  readonly post?: NotificationPoster;

  /**
   Replacement repeat delay for tests.
   */
  readonly delay?: NotificationDelay;
};

//endregion Types

//region Delivery

/**
 Posts one settled-agent notification, repeating a refused one after the delays in
 {@link NOTIFICATION_DELAYS_BEFORE_RETRY_MS}.

 @param notification - what is posted

 @param post - replacement for `postNotification` for tests

 @param delay - replacement repeat delay for tests

 @throws DesktopNotificationError when the notification was not shown, carrying the last attempt's words

 @example
 ```ts
 await deliverSettledNotification({ notification: settledNotification({ folder: '/work/agent-7', }), });
 ```
 */
async function deliverSettledNotification(
  {
    notification,
    post = postNotification,
    delay = wait,
  }: SettledNotificationDelivery,
): Promise<void> {
  /* oxlint-disable no-await-in-loop -- Repeats run one after another: the server refuses a notification that repeats the one before, so a concurrent repeat would race the attempt it replaces. */
  for (const waitMs of NOTIFICATION_DELAYS_BEFORE_RETRY_MS) {
    try {
      await post(notification,);
      return;
    }
    catch (error) {
      if ((!(error instanceof DesktopNotificationError)) || (error.reason !== 'other'))
        throw error;
      l.debug(`posting again in ${String(waitMs,)} ms: ${caughtValueText(error,)}`,);
      await delay(waitMs,);
    }
  }
  /* oxlint-enable no-await-in-loop */
  // The last attempt's failure is the delivery's.
  await post(notification,);
}

//endregion Delivery

export {
  NOTIFICATION_DELAYS_BEFORE_RETRY_MS,
  deliverSettledNotification,
};

export type {
  NotificationDelay,
  NotificationPoster,
  SettledNotificationDelivery,
};
