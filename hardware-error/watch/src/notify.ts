// Says what one finding's notification holds, and on which channel it goes.
//
// This module renders; it does not decide whether something is worth the screen. The rule for that is one
// place (`screenFor`), because it is the rule the owner asked for and the one a reader has to be able to
// check: what could be a sign of a CPU or memory error is sent, and a process a test aborts on purpose is
// counted and sent to nobody. The urgency that rule gives is what picks the channel: hard evidence goes on the
// channel that pops up, and a symptom on the one that starts without a pop-up.
//
// Posting is `notification-queue.ts`'s, through the function the entry point hands the watcher, so no test
// can put a notification on this machine's screen.

import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  HARDWARE_ERRORS_CHANNEL,
  MAX_NOTIFY_BODY_CHARS,
  NOTIFY_TITLE,
  PROGRAM_CRASHES_CHANNEL,
  URGENCY_CRITICAL,
} from './constants.ts';
import type {
  Finding,
  ShownScreen,
} from './types.ts';

/**
 Builds the notification for one finding the decision shows.
 
 @param finding - the finding, as it was recorded
 
 @param screen - the urgency the screen's rule gave it
 
 @returns the notification: hard evidence stays until it is dismissed, a symptom goes by itself

 @example
 ```ts
 notificationFor({ finding, screen: 'critical', },).channel?.title; // 'Hardware errors' for a machine check
 ```
 */
export function notificationFor({
  finding,
  screen,
}: Readonly<{
  finding: Finding;
  screen: ShownScreen;
}>): DesktopNotification {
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
  /**
   Whether this is what the desktop must keep on screen: the screen's rule gives only hard evidence the
   critical urgency.
   */
  const evidence = screen === URGENCY_CRITICAL;
  return {
    appName: NOTIFY_TITLE,
    title: finding.verdict === 'attested' ? `Hardware error: ${finding.kind}` : `Symptom: ${finding.kind}`,
    body: body.length <= MAX_NOTIFY_BODY_CHARS ? body : `${body.slice(
      0,
      MAX_NOTIFY_BODY_CHARS,
    )}...`,
    urgency: screen,
    channel: evidence ? HARDWARE_ERRORS_CHANNEL : PROGRAM_CRASHES_CHANNEL,
    stays: evidence,
  };
}
