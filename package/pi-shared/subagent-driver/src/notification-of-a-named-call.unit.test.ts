/**
 The desktop notification of a call named as open past what finished calls take: the one executable it runs, the payload that
 executable is handed, and the one line a delivery that did not go out leaves.

 No case starts `notify-send` and no case reaches a desktop: the process boundary is handed in everywhere, and a failure is
 recorded instead of written to this suite's own standard error.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  NAMED_CALL_NOTIFICATION_APP_NAME,
  NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,
  NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES,
  NAMED_CALL_NOTIFICATION_COMMAND,
  NAMED_CALL_NOTIFICATION_TITLE,
  NotificationNotSentError,
  NotificationStartError,
  type NamedCallNotification,
  type NotificationAttempt,
  type NotificationAttemptOutcome,
  type NotificationProcessRunner,
  namedCallNotificationInvocation,
  reportNotificationFailureOnStandardError,
  runNotificationProcess,
  sendNotificationOfNamedCall,
  startNotificationOfNamedCall,
} from '../dist/final/node/index.mjs';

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
 Plasma's own words when it refuses a notification it met moments before, copied from the capture in
 `package/pi-plugin/agent-settled-notification/README.md`, section "Why the body names the agent".
 */
const PLASMA_REFUSAL = 'Failed to show notification: GDBus.Error:org.freedesktop.Notifications.Error.'
  + 'ExcessNotificationGeneration: Created too many similar notifications in quick succession';

/**
 An attempt the notification server accepted.
 */
const ACCEPTED: NotificationAttemptOutcome = {
  kind: 'exited',
  exitCode: 0,
  stderr: '',
};

/**
 A recording stand-in for the executable, which no case lets near a desktop.
 */
type RecordingProcess = {
  /**
   Every attempt the code under test handed the boundary, in order.
   */
  readonly attempts: NotificationAttempt[];

  /**
   The boundary that records and then answers.
   */
  readonly run: NotificationProcessRunner;
};

/**
 Builds a process boundary that records each attempt and answers with one outcome.

 @param outcome - what every attempt reports

 @returns the attempts it received and the boundary itself

 @example
 ```ts
 const recording = recordingProcess(ACCEPTED);
 ```
 */
function recordingProcess(outcome: NotificationAttemptOutcome,): RecordingProcess {
  /**
   The attempts this boundary received.
   */
  const attempts: NotificationAttempt[] = [];
  return {
    attempts,
    run: function run(attempt: NotificationAttempt,): Promise<NotificationAttemptOutcome> {
      attempts.push(attempt,);
      return Promise.resolve(outcome,);
    },
  };
}

/**
 Milliseconds a real child of this suite is given before the case itself gives up, which is short enough that a bound the
 module never applied shows as a failure rather than as a hung suite.
 */
const NOTIFICATION_PROBE_MILLISECONDS = 2_000;

/**
 Reads the failure of a delivery that did not go out.

 @param delivery - the delivery under test

 @returns what it threw, or nothing when it resolved

 @example
 ```ts
 const caught = await failureOf(sendNotificationOfNamedCall({ ...NOTIFICATION, run }));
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
    //region The executable's own boundary

    describe({
      name: runNotificationProcess.name,
      children: [
        it({
          name: 'reports the exit status and no standard error of an executable that exited zero',
          fn: async () => {
            /** How one real child that exits zero ended. */
            const outcome = await runNotificationProcess({
              command: process.execPath,
              args: [
                '-e',
                'process.exit(0)',
              ],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },);

            expect(outcome,).toEqual({
              kind: 'exited',
              exitCode: 0,
              stderr: '',
            },);
          },
        },),
        it({
          name: 'keeps the standard error of an executable that refused, and its status',
          fn: async () => {
            /** How one real child that refused ended. */
            const outcome = await runNotificationProcess({
              command: process.execPath,
              args: [
                '-e',
                `process.stderr.write(${JSON.stringify(PLASMA_REFUSAL,)}); process.exit(1)`,
              ],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },);

            expect(outcome.kind,).toBe('exited',);
            expect((outcome as { readonly exitCode: number }).exitCode,).toBe(1,);
            expect(outcome.stderr,).toBe(PLASMA_REFUSAL,);
          },
        },),
        it({
          name: 'cuts a standard error past its capture limit and says it did',
          fn: async () => {
            /** How one real child that flooded its standard error ended. */
            const outcome = await runNotificationProcess({
              command: process.execPath,
              args: [
                '-e',
                `process.stderr.write('x'.repeat(${String(
                  (NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES * 2),
                )})); process.exit(1)`,
              ],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },);

            expect(outcome.stderr.length,).toBeLessThanOrEqual(
              NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES + ' [stderr truncated]'.length,
            );
            expect(outcome.stderr,).toContain('[stderr truncated]',);
          },
        },),
        it({
          name: 'kills an executable that outlives its bound and reports no answer',
          fn: async () => {
            /** How one real child that never answers ended. */
            const outcome = await runNotificationProcess({
              command: process.execPath,
              args: [
                '-e',
                'setTimeout(() => {}, 60_000)',
              ],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },);

            expect(outcome,).toEqual({
              kind: 'killed-at-its-bound',
              stderr: '',
            },);
          },
          timeout: NOTIFICATION_PROBE_MILLISECONDS * 40,
        },),
        it({
          name: 'reports a signal that ended the executable before its bound',
          fn: async () => {
            /** How one real child that ended on a signal responded. */
            const outcome = await runNotificationProcess({
              command: process.execPath,
              args: [
                '-e',
                'process.kill(process.pid, "SIGTERM")',
              ],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },);

            expect(outcome.kind,).toBe('ended-by-signal',);
            expect((outcome as { readonly signalName: string }).signalName,).toBe('SIGTERM',);
          },
        },),
        it({
          name: 'rejects with the operating system\'s own words when the executable is not there',
          fn: async () => {
            /** What the boundary threw for a name nothing answers to. */
            const caught = await failureOf(runNotificationProcess({
              command: 'notify-send-this-machine-does-not-have',
              args: [],
              timeoutMilliseconds: NOTIFICATION_PROBE_MILLISECONDS,
            },),);

            expect(caught,).toBeInstanceOf(NotificationStartError,);
            expect(caught,).toHaveProperty('cause',);
            expect(String((caught as Error).cause,),).toContain('ENOENT',);
          },
        },),
      ],
    },),

    //endregion The executable's own boundary
    //region Payload

    describe({
      name: namedCallNotificationInvocation.name,
      children: [
        it({
          name: 'runs the executable the plugin of this repository notifies through, with the app name it uses',
          fn: async () => {
            /** What the delivery would run for this call. */
            const invocation = namedCallNotificationInvocation(NOTIFICATION,);

            expect(invocation.command,).toBe(NAMED_CALL_NOTIFICATION_COMMAND,);
            expect(NAMED_CALL_NOTIFICATION_COMMAND,).toBe('notify-send',);
            expect(invocation.args[0],).toBe(`--app-name=${NAMED_CALL_NOTIFICATION_APP_NAME}`,);
            expect(NAMED_CALL_NOTIFICATION_APP_NAME,).toBe('Pi',);
          },
        },),
        it({
          name: 'carries the line the run folder holds, with the run named in front of it',
          fn: async () => {
            /** What the delivery would run for this call. */
            const invocation = namedCallNotificationInvocation(NOTIFICATION,);

            // The title says what the notification is before its body is read, as the plugin's own title does for a settlement.
            expect(invocation.args[1],).toBe(NAMED_CALL_NOTIFICATION_TITLE,);
            // A desktop showing several runs needs the run, and the file's line alone does not name it.
            expect(invocation.args[2],).toBe(`${RUN_NAME}: ${LINE}`,);
          },
        },),
      ],
    },),

    //endregion Payload

    //region One delivery

    describe({
      name: sendNotificationOfNamedCall.name,
      children: [
        it({
          name: 'sends one notification, bounded the way the plugin bounds its own',
          fn: async () => {
            /** The boundary this delivery hands its one attempt to. */
            const recording = recordingProcess(ACCEPTED,);

            await sendNotificationOfNamedCall({
              ...NOTIFICATION,
              run: recording.run,
            },);

            expect(recording.attempts,).toHaveLength(1,);
            expect(recording.attempts[0]?.command,).toBe(NAMED_CALL_NOTIFICATION_COMMAND,);
            expect(recording.attempts[0]?.args,).toEqual(namedCallNotificationInvocation(NOTIFICATION,).args,);
            // The bound is the one the plugin measured, so a desktop that never answers holds nothing here for longer.
            expect(recording.attempts[0]?.timeoutMilliseconds,).toBe(NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,);
          },
        },),
        it({
          name: 'throws the executable\'s own words when the desktop refused the notification',
          fn: async () => {
            /** The boundary whose attempt the notification server refused. */
            const recording = recordingProcess({
              kind: 'exited',
              exitCode: 1,
              stderr: PLASMA_REFUSAL,
            },);
            /** What the refused delivery threw. */
            const caught = await failureOf(sendNotificationOfNamedCall({
              ...NOTIFICATION,
              run: recording.run,
            },),);

            expect(caught,).toBeInstanceOf(NotificationNotSentError,);
            expect((caught as Error).message,).toContain('exited with code 1',);
            expect((caught as Error).message,).toContain(PLASMA_REFUSAL,);
            // One attempt: a notification is not repeated because a desktop refused the one it was handed.
            expect(recording.attempts,).toHaveLength(1,);
          },
        },),
        it({
          name: 'reports an attempt its own bound killed as no answer rather than as an exit code',
          fn: async () => {
            /** What the delivery threw when nothing answered. */
            const caught = await failureOf(sendNotificationOfNamedCall({
              ...NOTIFICATION,
              run: recordingProcess({
                kind: 'killed-at-its-bound',
                stderr: '',
              },).run,
            },),);

            expect((caught as Error).message,).toContain(
              `no answer within ${String(NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,)} ms`,
            );
          },
        },),
        it({
          name: 'reports a signal that ended an attempt before its bound',
          fn: async () => {
            /** What the delivery threw when a signal ended the executable. */
            const caught = await failureOf(sendNotificationOfNamedCall({
              ...NOTIFICATION,
              run: recordingProcess({
                kind: 'ended-by-signal',
                signalName: 'SIGTERM',
                stderr: '',
              },).run,
            },),);

            expect((caught as Error).message,).toContain('killed by SIGTERM',);
          },
        },),
        it({
          name: 'reports an executable that could not be started at all, as the operating system named it',
          fn: async () => {
            /**
             The start failure standing in for a `notify-send` this machine does not have.
             */
            const startFailure = new NotificationStartError({
              command: NAMED_CALL_NOTIFICATION_COMMAND,
              cause: new Error('spawn notify-send ENOENT',),
            },);
            /** What the delivery threw. */
            const caught = await failureOf(sendNotificationOfNamedCall({
              ...NOTIFICATION,
              run: async function failToStart(): Promise<NotificationAttemptOutcome> {
                throw startFailure;
              },
            },),);

            expect(caught,).toBe(startFailure,);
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
             Releases the delivery this case holds open, which no desktop in the world can answer meanwhile.
             */
            const release = Promise.withResolvers<NotificationAttemptOutcome>();
            /** Whether the attempt the delivery started was handed to the boundary. */
            let started = false;
            /** Whether the delivery had ended when the start returned. */
            let ended = false;

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              run: async function holdTheAttempt(): Promise<NotificationAttemptOutcome> {
                started = true;
                /**
                 What the attempt answers once this case releases it.
                 */
                const answer = await release.promise;
                ended = true;
                return answer;
              },
            },);

            expect(started,).toBe(true,);
            expect(ended,).toBe(false,);
            release.resolve(ACCEPTED,);
          },
        },),
        it({
          name: 'leaves one line on standard error when the notification did not go out, and never throws',
          fn: async () => {
            /**
             The line the shipped reporter would write, which this case records instead of writing it to the suite's output.
             */
            const reported = Promise.withResolvers<string>();

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              run: async function refuseTheAttempt(): Promise<NotificationAttemptOutcome> {
                return {
                  kind: 'exited',
                  exitCode: 1,
                  stderr: PLASMA_REFUSAL,
                };
              },
              report: function recordTheLine(line: string,): void {
                reported.resolve(line,);
              },
            },);

            /**
             The one line the failure left.
             */
            const line = await reported.promise;
            expect(line,).toContain(RUN_NAME,);
            expect(line,).toContain(NAMED_CALL_NOTIFICATION_COMMAND,);
            expect(line,).toContain(PLASMA_REFUSAL,);
            // One line: a failure is said once, and the line it would be said on carries no newline of its own.
            expect(line.includes('\n',),).toBe(false,);
          },
        },),
        it({
          name: 'says nothing when the desktop accepted the notification',
          fn: async () => {
            /**
             Every line the delivery would have reported, which must stay empty.
             */
            const reported: string[] = [];

            startNotificationOfNamedCall({
              ...NOTIFICATION,
              run: recordingProcess(ACCEPTED,).run,
              report: function recordTheLine(line: string,): void {
                reported.push(line,);
              },
            },);

            // The delivery answers on its own turn, so a case that ended here would read the record before the attempt.
            await new Promise(function waitForTheAttempt(resolve,) {
              setTimeout(resolve, 50,);
            },);
            expect(reported,).toEqual([],);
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
