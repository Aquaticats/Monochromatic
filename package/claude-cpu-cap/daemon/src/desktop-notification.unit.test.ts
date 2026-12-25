import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CHANNEL_HINT,
  desktopNotifier,
  notificationArgumentsOf,
  notificationNotSentReasonOf,
  runNotificationProcess,
  sendNotification,
  NOTIFICATION_APP_NAME,
  NOTIFICATION_ATTEMPT_MILLISECONDS,
  SESSION_LIMITS_CHANNEL,
} from '../dist/final/node/index.mjs';

import { recordingLogger, } from './test-fixture.ts';

/**
 A program that exits at once with the status it is given, standing in for a notification executable.

 @param status - exit status the stand-in ends with

 @returns the arguments that run it
 */
function exitsWith(status: number,): readonly string[] {
  return ['--eval', `process.exit(${String(status,)})`,];
}

/**
 Waits one turn of the event loop long enough for a started delivery to report, since a pass never awaits one.

 @returns a promise that resolves after 50 ms
 */
async function settle(): Promise<void> {
  // 50 ms is ten times what the stand-in below takes, and the test fails rather than hangs when a report never comes.
  await new Promise(function wait(resolve,) {
    setTimeout(
      resolve,
      50,
    );
  },);
}

await describe({
  name: 'desktop-notification',
  children: [
    it({
      name: 'the arguments carry the app name, the title and the body as separate words, so no part of a body is read as shell syntax',
      fn: async function argumentList(): Promise<void> {
        /**
         A body holding characters a shell would read.
         */
        const body = 'ALERT session 4242; $(rm -rf /) `x` \'y\' "z" \nsecond line';
        expect(notificationArgumentsOf({
          title: 'Host memory running short',
          body,
        },),).toEqual([
          `--app-name=${NOTIFICATION_APP_NAME}`,
          'Host memory running short',
          body,
        ],);
      },
    },),
    it({
      name: 'a notification with a channel carries it as the hint Plasma reads, before the title',
      fn: async function channelHint(): Promise<void> {
        expect(notificationArgumentsOf({
          title: 'Claude Code session over its limits',
          body: 'ALERT session 4242',
          channel: SESSION_LIMITS_CHANNEL,
        },),).toEqual([
          `--app-name=${NOTIFICATION_APP_NAME}`,
          `--hint=string:${CHANNEL_HINT}:${SESSION_LIMITS_CHANNEL}`,
          'Claude Code session over its limits',
          'ALERT session 4242',
        ],);
      },
    },),
    it({
      name: 'a reason names how the executable ended, and quotes its standard error when it wrote one',
      fn: async function reasons(): Promise<void> {
        expect(notificationNotSentReasonOf({
          outcome: { kind: 'exited', exitCode: 1, stderr: '', },
          timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
        },),).toBe('exited with code 1',);
        expect(notificationNotSentReasonOf({
          outcome: { kind: 'exited', exitCode: 1, stderr: 'Failed to show notification: probe', },
          timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
        },),).toBe('exited with code 1; stderr: Failed to show notification: probe',);
        expect(notificationNotSentReasonOf({
          outcome: { kind: 'ended-by-signal', signalName: 'SIGKILL', stderr: '', },
          timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
        },),).toBe('killed by SIGKILL',);
        expect(notificationNotSentReasonOf({
          outcome: { kind: 'killed-at-its-bound', stderr: '', },
          timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
        },),).toBe(`no answer within ${String(NOTIFICATION_ATTEMPT_MILLISECONDS,)} ms, so it was killed`,);
      },
    },),
    it({
      name: 'the process boundary reports the status the executable chose and captures its standard error',
      fn: async function runsOneProgram(): Promise<void> {
        expect(await runNotificationProcess({
          command: process.execPath,
          args: exitsWith(3,),
          timeoutMilliseconds: 5_000,
        },),).toEqual({
          kind: 'exited',
          exitCode: 3,
          stderr: '',
        },);
      },
    },),
    it({
      name: 'the process boundary kills an executable that outlives its bound',
      fn: async function killsAtItsBound(): Promise<void> {
        expect(await runNotificationProcess({
          command: process.execPath,
          args: ['--eval', 'setTimeout(function never() {}, 30000)',],
          timeoutMilliseconds: 100,
        },),).toEqual({
          kind: 'killed-at-its-bound',
          stderr: '',
        },);
      },
    },),
    it({
      name: 'a delivery the desktop did not take throws, naming the executable and its own reason',
      fn: async function refuses(): Promise<void> {
        await expect(sendNotification({
          title: 'x',
          body: 'y',
          run: async function exitOne() {
            return {
              kind: 'exited',
              exitCode: 1,
              stderr: 'Failed to show notification: probe',
            };
          },
        },),).rejects.toThrow('desktop notification through notify-send did not go out: exited with code 1; stderr: Failed to show notification: probe',);
      },
    },),
    it({
      name: 'a delivery the desktop took resolves without saying anything',
      fn: async function takes(): Promise<void> {
        await expect(sendNotification({
          title: 'x',
          body: 'y',
          run: async function exitZero() {
            return {
              kind: 'exited',
              exitCode: 0,
              stderr: '',
            };
          },
        },),).resolves.toBeUndefined();
      },
    },),
    it({
      name: 'the channel a pass hands its alerts to never throws: a delivery that did not go out leaves one line for the journal',
      fn: async function reportsWithoutThrowing(): Promise<void> {
        /**
         Recorder for the lines the channel writes.
         */
        const l = recordingLogger();
        /**
         The channel, whose deliveries always fail.
         */
        const notify = desktopNotifier({
          l,
          run: async function exitOne() {
            return {
              kind: 'exited',
              exitCode: 1,
              stderr: 'Failed to show notification: no session bus',
            };
          },
        },);
        notify({
          title: 'Host memory running short',
          body: 'ALERT x',
        },);
        await settle();
        expect(l.messages.warn,).toHaveLength(1,);
        expect(l.messages.warn[0],).toContain('NOTIFICATION-NOT-SENT',);
        expect(l.messages.warn[0],).toContain('no session bus',);
        /**
         The channel again, whose deliveries are taken.
         */
        const quiet = desktopNotifier({
          l,
          run: async function exitZero() {
            return {
              kind: 'exited',
              exitCode: 0,
              stderr: '',
            };
          },
        },);
        quiet({
          title: 'Host memory running short',
          body: 'ALERT x',
        },);
        await settle();
        expect(l.messages.warn,).toHaveLength(1,);
      },
    },),
  ],
},);
