/**
 Tests for posting the settled-agent notification and posting it again when the desktop refuses it, through a
 stand-in for `postNotification`.

 The stand-in and the delay are injected, so no case reaches a desktop, and only the case about the wait itself
 waits.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DesktopNotificationError,
  NOTIFICATION_DELAYS_BEFORE_RETRY_MS,
  deliverSettledNotification,
  settledNotification,
  type DesktopNotification,
  type DesktopNotificationFailure,
  type NotificationPoster,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Notification the delivery cases post.
 */
const NOTIFICATION = settledNotification({ folder: '/work/agent-7', },);

/**
 Words of Plasma's refusal of a repeated notification as `postNotification` carries them, built the way the
 producers write them: zbus 6.8.0 writes a method error as `{name}: {detail}` (`src/error.rs:259-264`), and the
 name and the detail are those of `libnotificationmanager/server_p.cpp` in plasma-workspace v6.8.4.
 */
const PLASMA_REFUSAL_WORDS = 'org.freedesktop.Notifications.Error.ExcessNotificationGeneration: '
  + 'Created too many similar notifications in quick succession';

/**
 Reasons after which the same notification is not posted again: the desktop may still show an unanswered one, and
 the others do not end by waiting.
 */
const REASONS_NOT_REPEATED: readonly DesktopNotificationFailure[] = [
  'no-answer',
  'no-service',
  'refused',
  'library-unavailable',
  'bad-request',
  'panic',
  'unreadable-answer',
];

/**
 Share of a wait a measured wait may fall short of, since Node's timers count whole milliseconds.
 */
const TIMER_TOLERANCE_MS = 5;

/**
 Longest the case that waits the first delay for real may take.
 */
const REAL_WAIT_TIMEOUT_MS = 30_000;

/**
 Makes the failure the crate's `other` reason gives for Plasma's refusal.

 @returns the error `postNotification` throws then
 */
function plasmaRefusal(): DesktopNotificationError {
  return new DesktopNotificationError({
    reason: 'other',
    words: PLASMA_REFUSAL_WORDS,
  },);
}

/**
 A stand-in for `postNotification` and what it was asked.
 */
type StandInPoster = {
  /**
   The stand-in.
   */
  readonly post: NotificationPoster;

  /**
   Notifications it was asked to post, in order.
   */
  readonly posted: readonly DesktopNotification[];
};

/**
 Builds a stand-in that fails with each given failure in turn and takes every later notification.

 @param failures - what the first posts throw

 @returns the stand-in and what it was asked
 */
function standInPoster(failures: readonly Error[],): StandInPoster {
  /**
   Notifications asked for so far.
   */
  const posted: DesktopNotification[] = [];
  return {
    posted,
    post: async function post(notification: DesktopNotification,): Promise<void> {
      posted.push(notification,);
      /**
       What this post fails with, when it does.
       */
      const failure = failures[posted.length - 1];
      if (failure !== undefined) throw failure;
    },
  };
}

/**
 A delay that records what it was asked to wait and returns at once.

 @returns the delay and the waits asked of it
 */
function recordedDelay(): {
  readonly delays: readonly number[];
  readonly delay: (milliseconds: number,) => Promise<void>;
} {
  /**
   Waits asked for so far.
   */
  const delays: number[] = [];
  return {
    delays,
    delay: async function delay(milliseconds: number,): Promise<void> {
      delays.push(milliseconds,);
    },
  };
}

/**
 Reads the failure a delivery reported.

 @param delivery - delivery expected to fail

 @returns value the delivery threw, or `undefined` when it resolved
 */
async function failureOf(delivery: Promise<void>,): Promise<unknown> {
  try {
    await delivery;
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: deliverSettledNotification.name,
  children: [
    it({
      name: 'posts once what it is given when the desktop takes it',
      fn: async () => {
        /** Stand-in that takes the first post. */
        const { post, posted, } = standInPoster([],);
        /** Waits the delivery asked for. */
        const { delay, delays, } = recordedDelay();

        await deliverSettledNotification({ notification: NOTIFICATION, post, delay, },);

        expect(posted,).toEqual([NOTIFICATION,],);
        expect(delays,).toEqual([],);
      },
    },),

    it({
      name: 'posts a notification Plasma refused as a repeat again, unchanged, after the first delay',
      fn: async () => {
        /** Stand-in that refuses once. */
        const { post, posted, } = standInPoster([plasmaRefusal(),],);
        /** Waits the delivery asked for. */
        const { delay, delays, } = recordedDelay();

        await deliverSettledNotification({ notification: NOTIFICATION, post, delay, },);

        expect(posted,).toEqual([NOTIFICATION, NOTIFICATION,],);
        expect(delays,).toEqual(NOTIFICATION_DELAYS_BEFORE_RETRY_MS.slice(0, 1,),);
      },
    },),

    it({
      name: 'gives up with the last refusal once every repeat is used',
      fn: async () => {
        /** Refusal of the last attempt. */
        const lastRefusal = plasmaRefusal();
        /** Stand-in that refuses every attempt. */
        const { post, posted, } = standInPoster([
          ...NOTIFICATION_DELAYS_BEFORE_RETRY_MS.map(function refusal() {
            return plasmaRefusal();
          },),
          lastRefusal,
        ],);
        /** Waits the delivery asked for. */
        const { delay, delays, } = recordedDelay();

        /** What the exhausted delivery threw. */
        const caught = await failureOf(deliverSettledNotification({ notification: NOTIFICATION, post, delay, },),);

        expect(caught,).toBe(lastRefusal,);
        expect(posted,).toHaveLength(NOTIFICATION_DELAYS_BEFORE_RETRY_MS.length + 1,);
        expect(delays,).toEqual([...NOTIFICATION_DELAYS_BEFORE_RETRY_MS,],);
      },
    },),

    it({
      name: 'waits the first delay, longer than the 1000 ms Plasma refuses a repeat for, before it posts again',
      fn: async () => {
        /** Stand-in that refuses once. */
        const { post, } = standInPoster([plasmaRefusal(),],);
        /** When the delivery began. */
        const started = performance.now();

        await deliverSettledNotification({ notification: NOTIFICATION, post, },);

        /** First wait, which this case sits through. */
        const [firstDelay = 0,] = NOTIFICATION_DELAYS_BEFORE_RETRY_MS;
        expect(firstDelay,).toBeGreaterThan(1_000,);
        expect(performance.now() - started,).toBeGreaterThanOrEqual(firstDelay - TIMER_TOLERANCE_MS,);
      },
      timeout: REAL_WAIT_TIMEOUT_MS,
    },),

    ...REASONS_NOT_REPEATED.map(function notRepeated(reason,) {
      return it({
        name: `does not post again when the reason is ${reason}`,
        fn: async () => {
          /** Failure of the only attempt. */
          const failure = new DesktopNotificationError({ reason, words: 'stand-in words', },);
          /** Stand-in that fails once. */
          const { post, posted, } = standInPoster([failure,],);
          /** Waits the delivery asked for. */
          const { delay, delays, } = recordedDelay();

          /** What the delivery threw. */
          const caught = await failureOf(deliverSettledNotification({ notification: NOTIFICATION, post, delay, },),);

          expect(caught,).toBe(failure,);
          expect(posted,).toHaveLength(1,);
          expect(delays,).toEqual([],);
        },
      },);
    },),

    it({
      name: 'passes on a failure that is not the notification package\'s, without posting again',
      fn: async () => {
        /** A defect, not an answer of the desktop. */
        const defect = new TypeError('stand-in defect',);
        /** Stand-in that fails once. */
        const { post, posted, } = standInPoster([defect,],);
        /** Waits the delivery asked for. */
        const { delay, delays, } = recordedDelay();

        /** What the delivery threw. */
        const caught = await failureOf(deliverSettledNotification({ notification: NOTIFICATION, post, delay, },),);

        expect(caught,).toBe(defect,);
        expect(posted,).toHaveLength(1,);
        expect(delays,).toEqual([],);
      },
    },),
  ],
},);
