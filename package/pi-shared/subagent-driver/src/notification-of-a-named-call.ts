/**
 The desktop notification for a tool call named as open past what finished calls take.

 The owner's answer of 2026-12-01 asks that the line a run's driver already writes into `overdue-call.txt` also reach the desktop,
 as the kind of notification `package/pi-plugin/agent-settled-notification` sends
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, section "Four answers of
 the morning of 2026-12-01", the entry on a Pi run that holds one tool call open too long): one `notify-send` carrying the line,
 sent once for that naming, and nothing else. Nothing here ends, signals, steers or records anything about the run.

 A delivery is started and never awaited, so a desktop that is slow, refusing or absent cannot hold the look that named the call:
 the attempt is bounded the way the plugin bounds its own, and a delivery that did not go out leaves one line on this process's
 standard error, which is the run's unit journal.

 @module
 */

import { spawn, } from 'node:child_process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 Executable implementing the local Freedesktop desktop-notification boundary, which is the plugin's own executable.
 */
const NAMED_CALL_NOTIFICATION_COMMAND = 'notify-send';

/**
 Application name the desktop attributes the notification to, which is the name the plugin's settlements carry.
 */
const NAMED_CALL_NOTIFICATION_APP_NAME = 'Pi';

/**
 Title every notification of a named call shares, worded as the plugin's settlements are, so a popup is recognizable before it is
 read.
 */
const NAMED_CALL_NOTIFICATION_TITLE = 'Pi agent stuck?';

/**
 Milliseconds after which one attempt is killed.

 The plugin's own bound for one `notify-send`, which it sized from twenty real notifications taking 20 ms to 3 060 ms on this host
 at load average 81 to 96: about twice the worst of them, and far below the 25 s GLib method-call default such a call would
 otherwise wait (`package/pi-plugin/agent-settled-notification/README.md`, section "Bounds and retries"). One attempt is made here,
 so this is also the whole of what a naming can spend on its notification.
 */
const NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS = 6_000;

/**
 Bytes of the executable's standard error kept for a diagnostic.

 Plasma's refusal is about 200 bytes, so a 4 KiB capture holds any refusal whole and bounds a notifier that floods its error
 stream, exactly as the plugin's own capture does.
 */
const NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES = 4_096;

/**
 Text appended to a capture that reached its limit, so a reader knows the executable said more than is quoted.
 */
const STDERR_TRUNCATION_MARKER = ' [stderr truncated]';

//endregion Constants

//region Types

/**
 What the desktop is told about one named call: which run named it, and the line that run's folder holds for it.
 */
export type NamedCallNotification = {
  /**
   The run, as the runs folder names it.
   */
  readonly runName: string;

  /**
   The line the run folder's own file holds for this call, without the run's name in front of it.
   */
  readonly line: string;
};

/**
 The channel that tells the desktop about a named call, which every caller of the naming hands in.

 It is a request and not a report: it returns as soon as the delivery is under way, and nothing it meets may end, delay or steer
 the run that named the call.
 */
export type NotifyOfNamedCall = (notification: NamedCallNotification) => void;

/**
 One execution of the notification executable: what to run, and the bound it is given.
 */
export type NotificationAttempt = {
  /**
   Executable resolved through `PATH`.
   */
  readonly command: string;

  /**
   Fixed arguments kept outside shell syntax.
   */
  readonly args: readonly string[];

  /**
   Milliseconds after which the executable is killed.
   */
  readonly timeoutMilliseconds: number;
};

/**
 How one run of the notification executable ended, and what it wrote while it ran.
 */
export type NotificationAttemptOutcome =
  | {
    /**
     The executable chose its own exit status.
     */
    readonly kind: 'exited';

    /**
     The status it exited with, where zero is the desktop having accepted the notification.
     */
    readonly exitCode: number;

    /**
     What it wrote on standard error, trimmed.
     */
    readonly stderr: string;
  }
    | {
    /**
     A signal ended the executable.
     */
      readonly kind: 'ended-by-signal';

    /**
     Signal that ended it.
     */
      readonly signalName: string;

    /**
     What it wrote on standard error, trimmed.
     */
      readonly stderr: string;
    }
    | {
    /**
     This module's bound killed the executable.
     */
      readonly kind: 'killed-at-its-bound';

    /**
     What it wrote on standard error, trimmed.
     */
      readonly stderr: string;
    };

/**
 Injectable process boundary, so a test verifies the delivery without a desktop.
 */
export type NotificationProcessRunner = (attempt: NotificationAttempt) => Promise<NotificationAttemptOutcome>;

/**
 Where one line about a delivery that did not go out goes, which is this process's standard error.
 */
export type NotificationFailureReport = (line: string) => void;

//endregion Types

//region Delivery failures

/**
 Reports that the desktop did not take the notification the executable was handed.
 */
class NotificationNotSentError extends Error {
  /**
   Stable error classification independent of minification.
   */
  override readonly name = 'NotificationNotSentError';

  /**
   Creates a delivery failure naming the executable and the reason it reported.

   @param command - executable whose attempt did not deliver the notification

   @param reason - what the executable reported, or why no report came
   */
  constructor({
    command,
    reason,
  }: {
    readonly command: string;
    readonly reason: string;
  },) {
    super(`desktop notification through ${command} did not go out: ${reason}`,);
  }
}

/**
 Reports that the notification executable could not be started at all.

 A missing executable cannot be fixed by waiting, so it is a failure of its own: the reason the owner's machine gives, kept whole
 for the one line the run's standard error carries.
 */
class NotificationStartError extends Error {
  /**
   Stable error classification independent of minification.
   */
  override readonly name = 'NotificationStartError';

  /**
   Creates a start failure naming the executable the process boundary could not start.

   @param command - executable the boundary could not start

   @param cause - value the operating system reported for the failed start
   */
  constructor({
    command,
    cause,
  }: {
    readonly command: string;
    readonly cause: unknown;
  },) {
    super(
      `could not start ${command}`,
      { cause, },
    );
  }
}

/**
 Reads how one attempt ended, in the terms the executable itself reported.

 @param outcome - what the attempt reported

 @param timeoutMilliseconds - deadline that bounded the attempt

 @returns the ending alone, without anything the executable wrote

 @example
 ```ts
 const ending = endingTextOf({ outcome: { kind: 'killed-at-its-bound', stderr: '', }, timeoutMilliseconds: 6_000, },);
 ```
 */
function endingTextOf({
  outcome,
  timeoutMilliseconds,
}: {
  readonly outcome: NotificationAttemptOutcome;
  readonly timeoutMilliseconds: number;
},): string {
  if (outcome.kind === 'exited') {
    return `exited with code ${String(outcome.exitCode,)}`;
  }
  if (outcome.kind === 'ended-by-signal') {
    return `killed by ${outcome.signalName}`;
  }
  return `no answer within ${String(timeoutMilliseconds,)} ms, so it was killed`;
}

/**
 Describes one attempt that did not deliver the notification in the executable's own terms.

 @param outcome - what the attempt reported

 @param timeoutMilliseconds - deadline that bounded the attempt

 @returns one clause naming how the attempt ended, plus its standard error when it wrote one

 @example
 ```ts
 const reason = notificationNotSentReasonOf({ outcome: { kind: 'exited', exitCode: 1, stderr: 'Failed to show notification: ...' }, timeoutMilliseconds: 6_000, },);
 ```
 */
function notificationNotSentReasonOf({
  outcome,
  timeoutMilliseconds,
}: {
  readonly outcome: NotificationAttemptOutcome;
  readonly timeoutMilliseconds: number;
},): string {
  /**
   How the executable ended, in the terms it reported.
   */
  const ending = endingTextOf({
    outcome,
    timeoutMilliseconds,
  },);
  if (outcome.stderr === '') {
    return ending;
  }
  return `${ending}; stderr: ${outcome.stderr}`;
}

/**
 Says whether the desktop took the notification the executable carried.

 @param outcome - what the attempt reported

 @returns whether the executable exited zero

 @example
 ```ts
 const taken = notificationWasTaken({ kind: 'exited', exitCode: 0, stderr: '', },);
 ```
 */
function notificationWasTaken(outcome: NotificationAttemptOutcome,): boolean {
  return ((outcome.kind === 'exited') && (outcome.exitCode === 0));
}

//endregion Delivery failures

//region Payload

/**
 Builds the argument list that carries one named call to the desktop.

 Every value stays a separate argument, so no part of the line is ever read as shell syntax.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @returns application name, title and body, in the order the executable expects

 @example
 ```ts
 const args = notificationArgumentsOf({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
function notificationArgumentsOf({
  runName,
  line,
}: NamedCallNotification,): readonly string[] {
  return [
    `--app-name=${NAMED_CALL_NOTIFICATION_APP_NAME}`,
    NAMED_CALL_NOTIFICATION_TITLE,
    // The run is named in front of the line because a desktop showing several runs has nothing else to tell them by: the file's
    // line carries the age of the call and the limit, never the run.
    `${runName}: ${line}`,
  ];
}

/**
 Builds the command and arguments that deliver one named call's notification.

 @param notification - the run and the line the desktop is told about

 @returns executable plus the argument list that carries them

 @example
 ```ts
 const invocation = namedCallNotificationInvocation({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
export function namedCallNotificationInvocation(notification: NamedCallNotification,): {
  readonly command: string;
  readonly args: readonly string[];
} {
  return {
    command: NAMED_CALL_NOTIFICATION_COMMAND,
    args: notificationArgumentsOf(notification,),
  };
}

//endregion Payload

//region Process boundary

/**
 Runs the notification executable once, bounded in time and in captured output.

 The child gets no terminal input, its standard output is discarded, and its standard error is captured up to
 {@link NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES}. The deadline kills it with `SIGKILL` rather than `SIGTERM`, because a bound a
 child can ignore is not a bound.

 @param command - executable resolved through `PATH`

 @param args - fixed values passed outside shell syntax

 @param timeoutMilliseconds - milliseconds after which the child is killed

 @returns how the executable ended plus the standard error it wrote

 @throws NotificationStartError when the executable cannot be started

 @example
 ```ts
 const outcome = await runNotificationProcess({ command: 'notify-send', args: ['--app-name=Pi', 'Pi agent stuck?', 'copy-route-4: STUCK? bash open 25 min, ...'], timeoutMilliseconds: 6_000, },);
 ```
 */
export function runNotificationProcess({
  command,
  args,
  timeoutMilliseconds,
}: NotificationAttempt,): Promise<NotificationAttemptOutcome> {
  /* oxlint-disable promise/avoid-new -- A child process reports through events, so a promise that settles exactly once is the only bridge (rule PP1). */
  return new Promise(function startOneBoundedExecutable(
    resolve,
    reject,
  ) {
    /**
     The executable of this attempt.
     */
    const child = spawn(
      command,
      [...args,],
      { stdio: [
        'ignore',
        'ignore',
        'pipe',
      ], },
    );

    /**
     What this attempt has collected so far.
     */
    const collected = {
      stderr: '',
      truncated: false,
      timedOut: false,
      reported: false,
    };

    /**
     Timer that ends the child at the deadline.
     */
    const deadline = setTimeout(
      function killAtItsBound(): void {
        collected.timedOut = true;
        child.kill('SIGKILL',);
      },
      timeoutMilliseconds,
    );

    /**
     The capture this attempt keeps, with the marker that says the executable wrote more than is quoted.

     @returns the standard error text a reader is shown
     */
    function capturedStandardError(): string {
      return `${collected.stderr
        .trim()}${collected.truncated ? STDERR_TRUNCATION_MARKER : ''}`;
    }

    /**
     Settles this attempt with the ending it reached and the output it captured, and marks it reported so no second event settles
     it.

     @param outcome - how the executable ended, with the capture this attempt collected
     */
    function finish(outcome: NotificationAttemptOutcome,): void {
      collected.reported = true;
      clearTimeout(deadline,);
      resolve(outcome,);
    }

    child.stderr
      ?.setEncoding('utf8',);
    child.stderr
      ?.on(
      'data',
      function captureStandardError(chunk: string,): void {
        /**
         Bytes of this chunk that still fit inside the capture limit.
         */
        const room = NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES
          - collected.stderr
            .length;
        if (room <= 0) {
          collected.truncated = true;
          return;
        }
        if (chunk.length > room) {
          collected.stderr += chunk.slice(
            0,
            room,
          );
          collected.truncated = true;
          return;
        }
        collected.stderr += chunk;
      },
      );

    child.on(
      'error',
      function reportStartFailure(error: Error,): void {
        if (collected.reported) {
          return;
        }
        collected.reported = true;
        clearTimeout(deadline,);
        reject(new NotificationStartError({
          command,
          cause: error,
        },),);
      },
    );

    child.on(
      'close',
      function reportEnding(
        exitCode,
        signalName,
      ): void {
        if (collected.reported) {
          return;
        }
        if (collected.timedOut) {
          finish({
            kind: 'killed-at-its-bound',
            stderr: capturedStandardError(),
          },);
          return;
        }
        if (signalName !== null) {
          finish({
            kind: 'ended-by-signal',
            signalName,
            stderr: capturedStandardError(),
          },);
          return;
        }
        if (exitCode !== null) {
          finish({
            kind: 'exited',
            exitCode,
            stderr: capturedStandardError(),
          },);
          return;
        }
        // `close` reports one of the two, so this state means Node changed shape.
        collected.reported = true;
        clearTimeout(deadline,);
        reject(new Error(`child process ${command} closed without an exit code or a signal`,),);
      },
    );
  },);
  /* oxlint-enable promise/avoid-new */
}

//endregion Process boundary

//region Sending one

/**
 Sends the one notification a named call gets.

 One attempt is made and none repeated: a notification is not a settlement that arrives in bursts, and a desktop that refused this
 one is said on the run's standard error rather than asked again.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @param run - replacement process boundary for tests

 @throws NotificationNotSentError when the desktop did not take the notification, carrying the executable's own reason

 @throws NotificationStartError when the executable could not be started at all

 @example
 ```ts
 await sendNotificationOfNamedCall({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
export async function sendNotificationOfNamedCall({
  runName,
  line,
  run = runNotificationProcess,
}: NamedCallNotification & {
  /**
   How one attempt of the executable is run, which a test replaces so no test reaches a desktop.
   */
  readonly run?: NotificationProcessRunner;
},): Promise<void> {
  /**
   The executable and words this notification is carried by.
   */
  const invocation = namedCallNotificationInvocation({
    runName,
    line,
  },);
  /**
   What the one attempt reported.
   */
  const outcome = await run({
    ...invocation,
    timeoutMilliseconds: NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,
  },);
  if (!notificationWasTaken(outcome,)) {
    throw new NotificationNotSentError({
      command: invocation.command,
      reason: notificationNotSentReasonOf({
        outcome,
        timeoutMilliseconds: NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,
      },),
    },);
  }
}

/**
 Writes one line about a delivery that did not go out to this process's standard error, and so to the run's unit journal.

 @param line - the line, without a line ending of its own

 @example
 ```ts
 reportNotificationFailureOnStandardError('copy-route-4: the notification did not go out',);
 ```
 */
export function reportNotificationFailureOnStandardError(line: string,): void {
  console.error(line,);
}

/**
 Delivers one notification and reports a failure, never throwing: nothing here may end or hold the run that named the call.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @param run - replacement process boundary for tests

 @param report - replacement reporter for tests, which records instead of writing to the suite's own standard error
 */
async function deliverAndReport({
  runName,
  line,
  run,
  report,
}: NamedCallNotification & {
  readonly run: NotificationProcessRunner;
  readonly report: NotificationFailureReport;
},): Promise<void> {
  try {
    await sendNotificationOfNamedCall({
      runName,
      line,
      run,
    },);
  }
  catch (error) {
    report(
      `${runName}: the call named as open too long is in the run's folder, but its desktop notification did not go out: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Starts the one notification a named call gets and returns, leaving the delivery to report its own outcome.

 The promise is deliberately not awaited and never rejects: `deliverAndReport` reports every outcome itself, and a desktop that
 takes a second to answer must not hold the look that named the call.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @param run - replacement process boundary for tests, so no test reaches a desktop

 @param report - replacement reporter for tests

 @example
 ```ts
 startNotificationOfNamedCall({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
export function startNotificationOfNamedCall({
  runName,
  line,
  run = runNotificationProcess,
  report = reportNotificationFailureOnStandardError,
}: NamedCallNotification & {
  /**
   How one attempt of the executable is run, which a test replaces so no test reaches a desktop.
   */
  readonly run?: NotificationProcessRunner;

  /**
   Where a line about a delivery that did not go out goes, which a test replaces so the suite's output stays its own.
   */
  readonly report?: NotificationFailureReport;
},): void {
  void deliverAndReport({
    runName,
    line,
    run,
    report,
  },);
}

//endregion Sending one

export {
  NAMED_CALL_NOTIFICATION_APP_NAME,
  NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS,
  NAMED_CALL_NOTIFICATION_CAPTURE_LIMIT_BYTES,
  NAMED_CALL_NOTIFICATION_COMMAND,
  NAMED_CALL_NOTIFICATION_TITLE,
  NotificationNotSentError,
  NotificationStartError,
};
