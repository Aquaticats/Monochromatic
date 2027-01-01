/**
 The types of one named-call desktop notification: what the desktop is told, how it is posted, and where a delivery that did not
 go out is reported.

 `notification-of-a-named-call.ts` re-exports these at the path callers knew.

 @module
 */

import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';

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
 The sender that tells the desktop about a named call, which every caller of the naming hands in.

 It is a request and not a report: it returns as soon as the delivery is under way, and nothing it meets may end, delay or steer
 the run that named the call.
 */
export type NotifyOfNamedCall = (notification: NamedCallNotification) => void;

/**
 Injectable poster of one notification, so a test verifies the delivery without a desktop. It settles when the notification
 server has the notification, and rejects when the notification was not shown.
 */
export type NotificationPoster = (notification: DesktopNotification) => Promise<void>;

/**
 Where one line about a delivery that did not go out goes, which is this process's standard error.
 */
export type NotificationFailureReport = (line: string) => void;

//endregion Types
