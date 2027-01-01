/**
 What a test asks the posting program to do, and what that program prints: the types of both sides, apart from the program
 because importing that one would run it.

 @module
 */

import type { PostNotificationOptions, } from '../dist/final/node/index.mjs';

/**
 One notification of a job. A long body is given by its length, because it does not fit on a command line.
 */
export type JobNotification = PostNotificationOptions & {
  readonly bodyLength?: number;
  /**
   Gives the body a value no request can be written with, as plain JavaScript can.
   */
  readonly unwritableBody?: boolean;
};

/**
 Posts notifications one after another.
 */
export type PostJob = {
  readonly step: 'post';
  readonly notifications: readonly JobNotification[];
  /**
   Processor name the program claims, so that the package's own library file is one that was never built.
   */
  readonly pretendArchitecture?: string;
};

/**
 Posts withdrawable notifications: the first is held by a block that ends at once, the last is withdrawn twice,
 and those between stay up.
 */
export type WithdrawJob = {
  readonly step: 'post-and-withdraw';
  readonly notifications: readonly JobNotification[];
  /**
   File that has to be gone before the last is withdrawn, so that a test can take the bus away first.
   */
  readonly withdrawOnceGone?: string;
  /**
   File to write once every post was answered. The service records a notification before the answer to it has reached this
   program, so a test that takes the bus away waits for this file and not for the record.
   */
  readonly tellOnceAnswered?: string;
};

/**
 Ends the process while a post waits.
 */
type ExitJob = {
  readonly step: 'exit-while-posting';
  readonly notification: JobNotification;
};

/**
 Ends a worker while its post waits.
 */
export type EndWorkerJob = {
  readonly step: 'end-a-worker-while-posting';
  readonly notification: JobNotification;
  readonly waitMilliseconds: number;
};

/**
 Times posts through the library beside starts of a program that posts.
 */
export type TakeTurnsJob = {
  readonly step: 'take-turns-with-a-program';
  readonly program: string;
  readonly rounds: number;
};

/**
 Watches the event loop during one post.
 */
export type WatchTimersJob = {
  readonly step: 'post-while-timers-run';
  readonly notification: JobNotification;
};

/**
 What the program is asked to do.
 */
export type PostingJob = PostJob | WithdrawJob | ExitJob | EndWorkerJob | TakeTurnsJob | WatchTimersJob;

/**
 What became of one notification.
 */
export type PostOutcome = {
  readonly shown: boolean;
  readonly isPackageError: boolean;
  readonly reason: string;
  readonly message: string;
  readonly milliseconds: number;
};

/**
 What the program prints: each step fills the fields it is about.
 */
export type PostingReport = {
  readonly outcomes?: readonly PostOutcome[];
  /**
   For each withdrawal the last notification was asked for: nothing, or the message of what was thrown.
   */
  readonly withdrawals?: readonly string[];
  readonly libraryMappedAfterImport?: boolean;
  readonly libraryMappedAfterPosting?: boolean;
  readonly libraryTimes?: readonly number[];
  readonly programTimes?: readonly number[];
  readonly longestHoldUpMilliseconds?: number;
  readonly postMilliseconds?: number;
  readonly aliveAfterwards?: boolean;
};
