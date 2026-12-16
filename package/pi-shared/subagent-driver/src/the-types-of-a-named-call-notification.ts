/**
 The types of one named-call desktop notification: what the desktop is told, what one execution of the notifier is given, and how it
 ended.

 `notification-of-a-named-call.ts` re-exports these at the path callers knew.

 @module
 */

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
