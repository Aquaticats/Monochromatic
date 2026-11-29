// Puts a finding on the owner's screen, and decides how loudly.
//
// The screen is for evidence. A machine check, a firmware record, a filesystem checksum failure or a reset
// without a clean shutdown takes a critical notification, which the desktop keeps on screen until it is
// dismissed. A symptom (a process's fatal signal, a kernel oops, a drive's I/O error) takes a normal
// notification, which fades. That split is the answer to "one process's fault among many test runs that
// crash on purpose": the test container's abort still lands in the log and in the since-boot count, but it
// never takes the screen the way a machine check does.
//
// The program this starts is named by one constant, and a test passes its own program, so no test can put
// a notification on this machine's screen.

import { spawn, } from 'node:child_process';
import {
  MAX_NOTIFY_BODY_CHARS,
  NOTIFY_SEND,
  NOTIFY_TITLE,
  URGENCY_CRITICAL,
  URGENCY_NORMAL,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { Finding, } from './types.ts';

/**
 The notification one finding deserves.
 */
export type Notification = {
  /**
   What the notification is about: the kind, in words.
   */
  readonly summary: string;
  /**
   The evidence: the line, where it came from, and when.
   */
  readonly body: string;
  /**
   `critical` for evidence the desktop keeps on screen, `normal` for a symptom that fades.
   */
  readonly urgency: string;
};

/**
 Builds the notification for one finding.
 
 @param finding - the finding, as it was recorded
 
 @returns the summary, the body and the urgency

 @example
 ```ts
 notificationFor(finding,).urgency; // 'critical' for a machine check
 ```
 */
export function notificationFor(finding: Finding,): Notification {
  /**
   The unit and container the line came from, when journald named them.
   */
  const where = [
    finding.unit,
    finding.container,
  ]
    .filter(function known(part,) {
      return (part !== undefined) && (part !== '');
    },)
    .join(', ',);
  /**
   The whole body, before it is cut to what a notification holds.
   */
  const body = `${finding.message}\n\n${finding.at}${where === '' ? '' : ` (${where})`}\n${finding.reason}`;
  return {
    summary: finding.verdict === 'attested' ? `Hardware error: ${finding.kind}` : `Symptom: ${finding.kind}`,
    body: body.length <= MAX_NOTIFY_BODY_CHARS ? body : `${body.slice(
      0,
      MAX_NOTIFY_BODY_CHARS,
    )}...`,
    urgency: finding.verdict === 'attested' ? URGENCY_CRITICAL : URGENCY_NORMAL,
  };
}

/**
 Runs notify-send, or the stand-in a test passes.
 
 @param notification - what to show
 
 @param program - the notify-send to run
 
 @returns the program's exit status, or the absence when it could not be run

 @example
 ```ts
 await sendNotification({ notification: notificationFor(finding,), },);
 ```
 */
export async function sendNotification({
  notification,
  program = NOTIFY_SEND,
}: Readonly<{
  notification: Notification;
  program?: string;
}>): Promise<Found<number>> {
  /**
   The program's process.
   */
  const child = spawn(
    program,
    [
      `--app-name=${NOTIFY_TITLE}`,
      `--urgency=${notification.urgency}`,
      notification.summary,
      notification.body,
    ],
    { stdio: 'ignore', },
  );
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which AGENTS.md PP1 allows at a callback-API boundary.
  return await new Promise<Found<number>>(
    function settle(resolve,) {
      child.once(
        'error',
        function unrun() {
          resolve(NOT_FOUND,);
        },
      );
      child.once(
        'close',
        function closed(code,) {
          resolve(code === null ? NOT_FOUND : found(code,),);
        },
      );
    },
  );
}
