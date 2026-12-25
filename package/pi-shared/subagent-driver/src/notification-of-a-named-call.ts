/**
 The desktop notification for a tool call named as open past what finished calls take.

 The owner's answer of 2026-12-01 asks that the line a run's driver already writes into `overdue-call.txt` also reach the desktop,
 as the kind of notification `package/pi-plugin/agent-settled-notification` sends
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, section "Four answers of
 the morning of 2026-12-01", the entry on a Pi run that holds one tool call open too long): one notification carrying the line,
 sent once for that naming, and nothing else. Nothing here ends, signals, steers or records anything about the run.

 It is posted through `@monochromatic-dev/desktop-notification-core` on a channel of its own, "Pi agent stuck" in System Settings,
 and it pops up (`doc/decision/plain-notify-send-is-deprecated-everywhere.md`).

 A delivery is started and never awaited, so a desktop that is slow, refusing or absent cannot hold the look that named the call:
 the notification package gives up on a bus that does not answer, and a delivery that did not go out leaves one line on this
 process's standard error, which is the run's unit journal.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type NotificationChannel,
  postNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';
import type {
  NamedCallNotification,
  NotificationFailureReport,
  NotificationPoster,
  NotifyOfNamedCall,
} from './the-types-of-a-named-call-notification.ts';

//region Constants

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
 The kind of notification this is, by which the person sets it apart from the others in System Settings. It starts with its
 pop-up on, because a call that is stuck is one somebody has to look at.
 */
const NAMED_CALL_NOTIFICATION_CHANNEL: NotificationChannel = {
  name: 'monochromatic-pi-agent-stuck',
  title: 'Pi agent stuck',
  description: 'A tool call stayed open far past what finished calls take',
  icon: '',
  startsWithoutPopUp: false,
};

//endregion Constants

export type {
  NamedCallNotification,
  NotificationFailureReport,
  NotificationPoster,
  NotifyOfNamedCall,
} from './the-types-of-a-named-call-notification.ts';

//region Sending one

/**
 Sends the one notification a named call gets, and waits until the notification server has it.

 One attempt is made and none repeated: a notification is not a settlement that arrives in bursts, and a desktop that refused this
 one is said on the run's standard error rather than asked again.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @param post - replacement poster for tests

 @throws DesktopNotificationError of `@monochromatic-dev/desktop-notification-core` when the notification was not shown, naming
 why

 @example
 ```ts
 await sendNotificationOfNamedCall({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
export async function sendNotificationOfNamedCall({
  runName,
  line,
  post = postNotification,
}: NamedCallNotification & {
  /**
   How the notification is posted, which a test replaces so no test reaches a desktop.
   */
  readonly post?: NotificationPoster;
},): Promise<void> {
  await post({
    appName: NAMED_CALL_NOTIFICATION_APP_NAME,
    title: NAMED_CALL_NOTIFICATION_TITLE,
    // The run is named in front of the line because a desktop showing several runs has nothing else to tell them by: the file's
    // line carries the age of the call and the limit, never the run.
    body: `${runName}: ${line}`,
    urgency: 'normal',
    channel: NAMED_CALL_NOTIFICATION_CHANNEL,
    // It goes away as the notification server's own rule says, and the channel's history keeps it.
    stays: false,
  },);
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

 @param post - replacement poster for tests

 @param report - replacement reporter for tests, which records instead of writing to the suite's own standard error
 */
async function deliverAndReport({
  runName,
  line,
  post,
  report,
}: NamedCallNotification & {
  readonly post: NotificationPoster;
  readonly report: NotificationFailureReport;
},): Promise<void> {
  try {
    await sendNotificationOfNamedCall({
      runName,
      line,
      post,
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
 takes a second to answer must not hold the look that named the call. A process about to end waits for a delivery under way,
 because the notification package keeps Node running until the server answered or was given up on.

 @param runName - the run, as the runs folder names it

 @param line - the line the run folder's own file holds for this call

 @param post - replacement poster for tests, so no test reaches a desktop

 @param report - replacement reporter for tests

 @example
 ```ts
 startNotificationOfNamedCall({ runName: 'copy-route-4', line: 'STUCK? bash open 25 min, ...', },);
 ```
 */
export function startNotificationOfNamedCall({
  runName,
  line,
  post = postNotification,
  report = reportNotificationFailureOnStandardError,
}: NamedCallNotification & {
  /**
   How the notification is posted, which a test replaces so no test reaches a desktop.
   */
  readonly post?: NotificationPoster;

  /**
   Where a line about a delivery that did not go out goes, which a test replaces so the suite's output stays its own.
   */
  readonly report?: NotificationFailureReport;
},): void {
  void deliverAndReport({
    runName,
    line,
    post,
    report,
  },);
}

//endregion Sending one

export {
  NAMED_CALL_NOTIFICATION_APP_NAME,
  NAMED_CALL_NOTIFICATION_CHANNEL,
  NAMED_CALL_NOTIFICATION_TITLE,
};
