/**
 The desktop half of a session-watch alert: one `notify-send`, one attempt, bounded, started and never awaited.

 It is the shape `package/pi-shared/subagent-driver/src/notification-of-a-named-call.ts` uses for the line that tells the
 owner a Pi tool call stayed open too long, with this package's own values: the executable with its arguments kept outside
 shell syntax, one attempt bounded by {@link NOTIFICATION_ATTEMPT_MILLISECONDS} and killed with `SIGKILL`, standard error
 captured up to {@link NOTIFICATION_CAPTURE_LIMIT_BYTES}, and a delivery that did not go out leaving one line for the
 watcher's journal instead of failing the pass.

 With no desktop session the executable exits nonzero or is killed at its bound; the alert line is already in the journal, and
 the one line that says the notification did not go out names why.

 @module
 */

import { spawn, } from 'node:child_process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  CHANNEL_HINT,
  NOTIFICATION_APP_NAME,
  NOTIFICATION_ATTEMPT_MILLISECONDS,
  NOTIFICATION_CAPTURE_LIMIT_BYTES,
  NOTIFICATION_COMMAND,
  STDERR_TRUNCATION_MARKER,
} from './constants.ts';
import type { NotifyDesktop, } from './types.ts';

//region Types

/**
 One execution of the notification executable: what to run, and the bound it is given.
 */
export type NotificationAttempt = Readonly<{
  /**
   Executable resolved through `PATH`.
   */
  command: string;
  /**
   Fixed arguments kept outside shell syntax.
   */
  args: readonly string[];
  /**
   Milliseconds after which the executable is killed.
   */
  timeoutMilliseconds: number;
}>;

/**
 How one run of the notification executable ended, and what it wrote while it ran.
 */
export type NotificationAttemptOutcome = Readonly<{
  /**
   The executable chose its own exit status.
   */
  kind: 'exited';
  /**
   The status it exited with, where zero is the desktop having accepted the notification.
   */
  exitCode: number;
  /**
   What it wrote on standard error, trimmed, with the truncation marker when it wrote more than the capture keeps.
   */
  stderr: string;
}> | Readonly<{
  /**
   A signal ended the executable.
   */
  kind: 'ended-by-signal';
  /**
   Signal that ended it.
   */
  signalName: string;
  /**
   What it wrote on standard error, trimmed.
   */
  stderr: string;
}> | Readonly<{
  /**
   This module's bound killed the executable.
   */
  kind: 'killed-at-its-bound';
  /**
   What it wrote on standard error, trimmed.
   */
  stderr: string;
}>;

/**
 Injectable process boundary, so a test verifies a delivery without a desktop.
 */
export type NotificationProcessRunner = (attempt: NotificationAttempt) => Promise<NotificationAttemptOutcome>;

//endregion Types

//region Payload

/**
 Builds the argument list that carries one alert to the desktop.

 Every value stays a separate argument, so no part of the body is ever read as shell syntax.

 @param title - what the notification is about, one line

 @param body - the alert lines the journal holds, one per line

 @param channel - kind of notification the person can switch apart from the others, when it has one

 @returns application name, the channel's hint when there is one, title and body, in the order the executable expects

 @example
 ```ts
 notificationArgumentsOf({ title: 'Host memory running short', body: 'ALERT memory-taken-percent=93.2', },);
 ```
 */
export function notificationArgumentsOf({
  title,
  body,
  channel,
}: Readonly<{
  title: string;
  body: string;
  channel?: string;
}>,): readonly string[] {
  return [
    `--app-name=${NOTIFICATION_APP_NAME}`,
    ...(channel === undefined ? [] : [`--hint=string:${CHANNEL_HINT}:${channel}`,]),
    title,
    body,
  ];
}

//endregion Payload

//region Process boundary

/**
 Runs the notification executable once, bounded in time and in captured output.

 The child gets no terminal input, its standard output is discarded, and its standard error is captured up to
 {@link NOTIFICATION_CAPTURE_LIMIT_BYTES}. The deadline kills it with `SIGKILL` rather than `SIGTERM`, because a bound a child
 can ignore is not a bound.

 @param command - executable resolved through `PATH`

 @param args - fixed arguments kept outside shell syntax

 @param timeoutMilliseconds - milliseconds after which the executable is killed

 @returns how the executable ended plus the standard error it wrote

 @example
 ```ts
 await runNotificationProcess({ command: 'notify-send', args: ['--app-name=Claude Code watch', 'Host memory running short', '...'], timeoutMilliseconds: 6_000, },);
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
     Settles this attempt with the ending it reached and the output it captured.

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
        const room = NOTIFICATION_CAPTURE_LIMIT_BYTES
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
        // A missing executable is the same answer as a desktop that refused: the notification did not go out.
        finish({
          kind: 'exited',
          exitCode: 127,
          stderr: caughtValueText(error,)
            .slice(
            0,
            NOTIFICATION_CAPTURE_LIMIT_BYTES,
            ),
        },);
      },
    );
    child.on(
      'close',
      function reportEnding(
        exitCode,
        signalName,
      ): void {
        if (collected.reported) return;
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
        finish({
          kind: 'exited',
          exitCode: exitCode ?? 0,
          stderr: capturedStandardError(),
        },);
      },
    );
  },);
  /* oxlint-enable promise/avoid-new */
}

//endregion Process boundary

//region Sending one

/**
 Reads how one attempt ended, in the executable's own terms.

 @param outcome - what the attempt reported

 @param timeoutMilliseconds - deadline that bounded the attempt

 @returns the ending alone, without anything the executable wrote

 @example
 ```ts
 endingTextOf({ outcome: { kind: 'killed-at-its-bound', stderr: '', }, timeoutMilliseconds: 6_000, },);
 ```
 */
export function endingTextOf({
  outcome,
  timeoutMilliseconds,
}: Readonly<{
  outcome: NotificationAttemptOutcome;
  timeoutMilliseconds: number;
}>,): string {
  if (outcome.kind === 'exited') return `exited with code ${String(outcome.exitCode,)}`;
  if (outcome.kind === 'ended-by-signal') return `killed by ${outcome.signalName}`;
  return `no answer within ${String(timeoutMilliseconds,)} ms, so it was killed`;
}

/**
 Describes one attempt that did not deliver the notification, in the executable's own terms.

 @param outcome - what the attempt reported

 @param timeoutMilliseconds - deadline that bounded the attempt

 @returns one clause naming how the attempt ended, plus its standard error when it wrote one

 @example
 ```ts
 notificationNotSentReasonOf({ outcome: { kind: 'exited', exitCode: 1, stderr: 'Failed to show notification', }, timeoutMilliseconds: 6_000, },);
 ```
 */
export function notificationNotSentReasonOf({
  outcome,
  timeoutMilliseconds,
}: Readonly<{
  outcome: NotificationAttemptOutcome;
  timeoutMilliseconds: number;
}>,): string {
  /**
   How the executable ended, in the terms it reported.
   */
  const ending = endingTextOf({
    outcome,
    timeoutMilliseconds,
  },);
  return outcome.stderr === '' ? ending : `${ending}; stderr: ${outcome.stderr}`;
}

/**
 Sends one notification, one attempt and none repeated.

 @param title - what the notification is about, one line

 @param body - the alert lines the journal holds, one per line

 @param channel - kind of notification the person can switch apart from the others, when it has one

 @param run - replacement process boundary for tests

 @throws Error when the desktop did not take the notification

 @example
 ```ts
 await sendNotification({ title: 'Host memory running short', body: 'ALERT ...', },);
 ```
 */
export async function sendNotification({
  title,
  body,
  channel,
  run = runNotificationProcess,
}: Readonly<{
  title: string;
  body: string;
  channel?: string;
}> & Readonly<{ run?: NotificationProcessRunner }>,): Promise<void> {
  /**
   What the one attempt reported.
   */
  const outcome = await run({
    command: NOTIFICATION_COMMAND,
    args: notificationArgumentsOf({
      title,
      body,
      ...(channel === undefined ? {} : { channel, }),
    },),
    timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
  },);
  if (!((outcome.kind === 'exited') && (outcome.exitCode === 0))) {
    throw new Error(`desktop notification through ${NOTIFICATION_COMMAND} did not go out: ${
      notificationNotSentReasonOf({
        outcome,
        timeoutMilliseconds: NOTIFICATION_ATTEMPT_MILLISECONDS,
      },)
    }`,);
  }
}

/**
 Where one line about a delivery that did not go out goes, which is the pass's logger.

 @param line - the line, without a level prefix
 */
export type NotificationFailureReport = (line: string,) => void;

/**
 Delivers one notification and reports a failure, never throwing: nothing here may end or hold the pass that alerts.

 @param title - what the notification is about, one line

 @param body - the alert lines the journal holds, one per line

 @param channel - kind of notification the person can switch apart from the others, when it has one

 @param run - replacement process boundary for tests

 @param report - where a line about a delivery that did not go out goes

 @example
 ```ts
 await deliverAndReport({ title: 'x', body: 'y', run, report, },);
 ```
 */
export async function deliverAndReport({
  title,
  body,
  channel,
  run,
  report,
}: Readonly<{
  title: string;
  body: string;
  channel?: string;
  run: NotificationProcessRunner;
  report: NotificationFailureReport;
}>,): Promise<void> {
  try {
    await sendNotification({
      title,
      body,
      ...(channel === undefined ? {} : { channel, }),
      run,
    },);
  } catch (error) {
    report(`NOTIFICATION-NOT-SENT ${caughtValueText(error,)}`,);
  }
}

/**
 Builds the channel a watcher pass tells the owner through: one notification per call, started and never awaited, and a
 delivery that did not go out leaving one line for the journal.

 @param l - logger of the pass the notification belongs to

 @param run - replacement process boundary for tests

 @returns the channel a pass hands its alerts to

 @example
 ```ts
 const notify = desktopNotifier({ l, },);
 notify({ title: 'Host memory running short', body: 'ALERT memory-taken-percent=93.2', },);
 ```
 */
export function desktopNotifier({
  l,
  run = runNotificationProcess,
}: Readonly<{
  l: Logger;
  run?: NotificationProcessRunner;
}>,): NotifyDesktop {
  /**
   Logger tagged with this function.
   */
  const nl = tagged({
    tag: desktopNotifier.name,
    l,
  },);
  /**
   Writes one line about a delivery that did not go out for this channel's logger.

   @param line - the line, without a level prefix
   */
  function reportDeliveryFailure(line: string,): void {
    nl.warn(line,);
  }
  return function notify(notification: Readonly<{
    title: string;
    body: string;
    channel?: string;
  }>,): void {
    // Deliberately not awaited: a desktop that is slow, refusing or absent must neither end nor delay the pass.
    void deliverAndReport({
      title: notification.title,
      body: notification.body,
      ...(notification.channel === undefined ? {} : { channel: notification.channel, }),
      run,
      report: reportDeliveryFailure,
    },);
  };
}

//endregion Sending one
