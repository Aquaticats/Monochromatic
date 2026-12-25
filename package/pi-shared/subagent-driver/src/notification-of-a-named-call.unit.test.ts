/**
 The desktop notification of a call named as open past what finished calls take: what the notification package is asked to
 post, and the one line a delivery that did not go out leaves.

 No case reaches a desktop: every case but one hands in the poster, a failure is recorded instead of written to this suite's
 own standard error, and this process's session bus address leads nowhere, so the one case that posts through the
 notification package, and any case that forgot its poster, meets no bus. That a driver posts on a bus is read from one in
 `drive-pi-subagent.unit.test.ts`.

 @module
 */

import { setImmediate as nextTurn, } from 'node:timers/promises';
import {
  type DesktopNotification,
  DesktopNotificationError,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { NO_BUS, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type NamedCallNotification,
  type NotificationPoster,
  reportNotificationFailureOnStandardError,
  sendNotificationOfNamedCall,
  startNotificationOfNamedCall,
} from '../dist/final/node/index.mjs';

process.env.DBUS_SESSION_BUS_ADDRESS = NO_BUS;

//region Fixtures

/**
 The run a notification in these tests is about, as a runs folder names it.
 */
const RUN_NAME = 'copy-route-4';

/**
 The line the run folder of that run holds for one call, as the watch words it.
 */
const LINE = 'STUCK? bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; started 4 min into the run';

/**
 What the desktop is told about one call.
 */
const NOTIFICATION: NamedCallNotification = {
  runName: RUN_NAME,
  line: LINE,
};

/**
 What the person is shown for that call: the popup's words, on a channel of its own that pops up.
 */
const POSTED: DesktopNotification = {
  appName: 'Pi',
  title: 'Pi agent stuck?',
  body: `${RUN_NAME}: ${LINE}`,
  urgency: 'normal',
  stays: false,
  channel: {
    name: 'monochromatic-pi-agent-stuck',
    title: 'Pi agent stuck',
    description: 'A tool call stayed open far past what finished calls take',
    icon: '',
    startsWithoutPopUp: false,
  },
};

/**
 The notification package's own error for a notification that was not shown. The words are a stand-in: no bus answered
 them.
 */
const NOT_SHOWN = new DesktopNotificationError({
  reason: 'no-answer',
  words: 'no answer in time',
},);

/**
 A stand-in for the notification package's poster, which keeps what it was asked to post.

 @returns what it was asked to post, in order, and the poster itself

 @example
 ```ts
 const desktop = recordingPoster();
 ```
 */
function recordingPoster(): {
  readonly posted: DesktopNotification[];
  readonly post: NotificationPoster;
} {
  /**
   Every notification this poster was handed.
   */
  const posted: DesktopNotification[] = [];
  return {
    posted,
    post: async function post(notification: DesktopNotification,): Promise<void> {
      posted.push(notification,);
    },
  };
}

/**
 Stands in for a desktop that could not show the notification.

 @throws DesktopNotificationError every time
 */
async function refuseToPost(): Promise<void> {
  throw NOT_SHOWN;
}

/**
 Reads the failure of a delivery that did not go out.

 @param delivery - the delivery under test

 @returns what it threw, or nothing when it resolved

 @example
 ```ts
 const caught = await failureOf(sendNotificationOfNamedCall({ ...NOTIFICATION, post }));
 ```
 */
async function failureOf(delivery: Promise<unknown>,): Promise<unknown> {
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
  name: '',
  children: [
    //region One delivery

    describe({
      name: sendNotificationOfNamedCall.name,
      children: [
        it({
          name: 'posts once on the channel "Pi agent stuck", which pops up, with the run named in front of the line',
          fn: async () => {
            /** The poster this delivery hands its notification to. */
            const desktop = recordingPoster();

            await sendNotificationOfNamedCall({
              ...NOTIFICATION,
              post: desktop.post,
            },);

            expect(desktop.posted,).toStrictEqual([POSTED,],);
          },
        },),
        it({
          name: 'throws the notification package\'s own error when the notification was not shown',
          fn: async () => {
            /** What the delivery threw. */
            const caught = await failureOf(sendNotificationOfNamedCall({
              ...NOTIFICATION,
              post: refuseToPost,
            },),);

            expect(caught,).toBe(NOT_SHOWN,);
          },
        },),
        it({
          name: 'posts through the notification package when no poster is handed in, which says so when there is no bus',
          fn: async () => {
            /** What the delivery through the package threw on a bus address that leads nowhere. */
            const caught = await failureOf(sendNotificationOfNamedCall(NOTIFICATION,),);

            expect((caught as DesktopNotificationError).reason,).toBe('no-service',);
          },
        },),
      ],
    },),

    //endregion One delivery

    //region Starting one

    describe({
      name: startNotificationOfNamedCall.name,
      children: [
        it({
          name: 'returns as soon as the delivery is started, without waiting for the desktop',
          fn: async () => {
            /**
             Releases the delivery this case holds open.
             */
            const release = Promise.withResolvers<void>();
            /** Whether the poster was handed the notification. */
            let started = false;
            /** Whether the delivery had ended when the start returned. */
            let ended = false;

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              post: async function holdTheDelivery(): Promise<void> {
                started = true;
                await release.promise;
                ended = true;
              },
            },);

            expect(started,).toBe(true,);
            expect(ended,).toBe(false,);
            release.resolve();
          },
        },),
        it({
          name: 'leaves one line naming the run and the reason when the notification was not shown, and never throws',
          fn: async () => {
            /**
             The line the shipped reporter would write, which this case records instead of writing it to the suite's output.
             */
            const reported = Promise.withResolvers<string>();

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              post: refuseToPost,
              report: function recordTheLine(line: string,): void {
                reported.resolve(line,);
              },
            },);

            /**
             The one line the failure left.
             */
            const line = await reported.promise;
            expect(line,).toContain(RUN_NAME,);
            expect(line,).toContain(NOT_SHOWN.message,);
            expect(line.includes('\n',),).toBe(false,);
          },
        },),
        it({
          name: 'says nothing when the notification was shown',
          fn: async () => {
            /**
             Every line the delivery would have reported, which must stay empty.
             */
            const reported: string[] = [];

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              post: recordingPoster().post,
              report: function recordTheLine(line: string,): void {
                reported.push(line,);
              },
            },);

            // The delivery ends in the turns after the start returns, so the record is read once those have run.
            await nextTurn();
            expect(reported,).toStrictEqual([],);
          },
        },),
      ],
    },),

    //endregion Starting one

    //region The shipped reporter

    describe({
      name: reportNotificationFailureOnStandardError.name,
      children: [
        it({
          name: 'writes the one line to standard error',
          fn: async ctx => {
            /** The line this case hands the reporter. */
            const line = `${RUN_NAME}: the notification did not go out`;
            /** What the reporter wrote to standard error. */
            const written = ctx.sinon.stub(console, 'error',);

            reportNotificationFailureOnStandardError(line,);

            expect(written,).toHaveBeenCalledExactlyOnceWith(line,);
          },
        },),
      ],
    },),

    //endregion The shipped reporter
  ],
},);
