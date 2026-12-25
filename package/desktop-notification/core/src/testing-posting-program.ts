#!/usr/bin/env node
/**
 A program that posts through the built package, so that a test sees what the process does and ends with, and
 gives it a bus of the test's own through its environment. It prints one JSON line.

 @module
 */

import { execFile, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { promisify, } from 'node:util';
import {
  isMainThread,
  parentPort,
  Worker,
  workerData,
} from 'node:worker_threads';

import type { PostNotificationOptions, } from '../dist/final/node/index.mjs';

/**
 One notification of a job. A long body is given by its length, because it does not fit on a command line.
 */
export type JobNotification = PostNotificationOptions & { readonly bodyLength?: number; };

/**
 What the program is asked to do.
 */
export type PostingJob =
  | {
    readonly step: 'post';
    readonly notifications: readonly JobNotification[];
    /**
     Processor name the program claims, so that the package's own library file is one that was never built.
     */
    readonly pretendArchitecture?: string;
  }
  | {
    readonly step: 'exit-while-posting';
    readonly notification: JobNotification;
  }
  | {
    readonly step: 'end-a-worker-while-posting';
    readonly notification: JobNotification;
    readonly waitMilliseconds: number;
  }
  | {
    readonly step: 'take-turns-with-a-program';
    readonly program: string;
    readonly rounds: number;
  }
  | {
    readonly step: 'post-while-timers-run';
    readonly notification: JobNotification;
  };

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
  readonly libraryMappedAfterImport?: boolean;
  readonly libraryMappedAfterPosting?: boolean;
  readonly libraryTimes?: readonly number[];
  readonly programTimes?: readonly number[];
  readonly longestHoldUpMilliseconds?: number;
  readonly postMilliseconds?: number;
  readonly aliveAfterwards?: boolean;
};

/**
 What a worker tells the thread that started it: the post has been handed to the library.
 */
const HANDED_OVER = 'handed over';

/**
 Time a worker gives its post to reach the waiting Rust thread before it says so.
 */
const HAND_OVER_MILLISECONDS = 100;

/**
 Job from the command line, or from the thread that started this one.
 */
const job = isMainThread
  ? JSON.parse(process.argv[2] ?? '',) as PostingJob
  : workerData as PostingJob;

if ((job.step === 'post') && (job.pretendArchitecture !== undefined))
  Object.defineProperty(
    process,
    'arch',
    { value: job.pretendArchitecture, },
  );

/**
 The package, imported after the processor name is settled.
 */
const {
  DesktopNotificationError,
  postNotification,
} = await import('../dist/final/node/index.mjs');

/**
 Whether a library of this package is mapped into this process.

 @returns whether the list of mapped files names one
 */
async function libraryMapped(): Promise<boolean> {
  /**
   Every file mapped into this process.
   */
  const maps = await readFile(
    '/proc/self/maps',
    'utf8',
  );
  return maps.includes('desktop-notification-linux',) || maps.includes('libmonochromatic_desktop_notification',);
}

/**
 Posts one notification of the job and says what became of it.

 @param notification - what to post

 @returns the outcome
 */
async function outcomeOf({
  bodyLength,
  ...notification
}: JobNotification,): Promise<PostOutcome> {
  /**
   When the post began.
   */
  const began = performance.now();
  try {
    await postNotification(bodyLength === undefined
      ? notification
      : {
        ...notification,
        body: 'x'.repeat(bodyLength,),
      },);
    return {
      shown: true,
      isPackageError: false,
      reason: '',
      message: '',
      milliseconds: performance.now() - began,
    };
  }
  catch (error: unknown) {
    return {
      shown: false,
      isPackageError: error instanceof DesktopNotificationError,
      reason: error instanceof DesktopNotificationError ? error.reason : '',
      message: error instanceof Error ? error.message : String(error,),
      milliseconds: performance.now() - began,
    };
  }
}

/**
 Prints the report as the last line.

 @param report - what the step found
 */
function print(report: PostingReport,): void {
  console.log(JSON.stringify(report,),);
}

/**
 Waits for a length of time.

 @param milliseconds - how long
 */
async function pause(milliseconds: number,): Promise<void> {
  // oxlint-disable-next-line promise/avoid-new -- setTimeout has only a callback form in a worker without node:timers/promises mocks
  await new Promise<void>(function settleLater(resolve,) {
    setTimeout(
      resolve,
      milliseconds,
    );
  },);
}

/**
 Does the job of this thread.
 */
async function run(): Promise<void> {
  if (job.step === 'post') {
    /**
     Whether importing alone loaded the library.
     */
    const libraryMappedAfterImport = await libraryMapped();
    /**
     One outcome for each notification, in turn.
     */
    const outcomes: PostOutcome[] = [];
    for (const notification of job.notifications)
      // oxlint-disable-next-line no-await-in-loop -- the notifications are posted one after another on purpose
      outcomes.push(await outcomeOf(notification,),);
    print({
      outcomes,
      libraryMappedAfterImport,
      libraryMappedAfterPosting: await libraryMapped(),
    },);
    return;
  }
  if (job.step === 'exit-while-posting') {
    // The post is left unfinished on purpose.
    void outcomeOf(job.notification,);
    await pause(HAND_OVER_MILLISECONDS,);
    print({ libraryMappedAfterPosting: await libraryMapped(), },);
    process.exit(0,);
  }
  if (job.step === 'end-a-worker-while-posting') {
    if (!isMainThread) {
      void outcomeOf(job.notification,);
      await pause(HAND_OVER_MILLISECONDS,);
      parentPort?.postMessage(HANDED_OVER,);
      return;
    }
    /**
     Thread that loads the library and posts; this thread never does.
     */
    const worker = new Worker(
      new URL(import.meta.url,),
      { workerData: job, },
    );
    // oxlint-disable-next-line promise/avoid-new -- a worker's message has only an event form here
    await new Promise<void>(function onMessage(resolve,) {
      worker.once(
        'message',
        function handedOver(): void {
          resolve();
        },
      );
    },);
    await worker.terminate();
    // The Rust thread of the ended worker goes on until the service answers.
    await pause(job.waitMilliseconds,);
    print({ aliveAfterwards: true, },);
    return;
  }
  if (job.step === 'take-turns-with-a-program') {
    /**
     Starts the program that posts one notification and waits for its end.
     */
    const runProgram = promisify(execFile,);
    /**
     Times of posts through the loaded library.
     */
    const libraryTimes: number[] = [];
    /**
     Times of starting a program for a post.
     */
    const programTimes: number[] = [];
    // The first post loads the library, which the later ones do not pay for.
    await postNotification({
      appName: 'speed test',
      title: 'title',
      body: 'body',
    },);
    for (let round = 0; round < job.rounds; round += 1) {
      /**
       When the post through the library began.
       */
      const libraryBegan = performance.now();
      // oxlint-disable-next-line no-await-in-loop -- the two ways take turns, so each waits for the one before it
      await postNotification({
        appName: 'speed test',
        title: 'title',
        body: 'body',
      },);
      libraryTimes.push(performance.now() - libraryBegan,);
      /**
       When the program was started.
       */
      const programBegan = performance.now();
      // oxlint-disable-next-line no-await-in-loop -- the two ways take turns, so each waits for the one before it
      await runProgram(
        job.program,
        [],
      );
      programTimes.push(performance.now() - programBegan,);
    }
    print({
      libraryTimes,
      programTimes,
    },);
    return;
  }
  // The library is loaded before the timed post, so that loading is no part of what is measured.
  await postNotification({
    appName: 'speed test',
    title: 'loads the library',
  },);
  /**
   Longest time between two turns of the event loop, and the turn before.
   */
  const turns = {
    longest: 0,
    last: performance.now(),
    watching: true,
  };
  /**
   Notes how long the event loop took to come round, and asks to be run at its next turn.
   */
  function watch(): void {
    /**
     Time of this turn.
     */
    const now = performance.now();
    turns.longest = Math.max(
      turns.longest,
      now - turns.last,
    );
    turns.last = now;
    if (turns.watching)
      setImmediate(watch,);
  }
  setImmediate(watch,);
  /**
   What became of the timed post.
   */
  const outcome = await outcomeOf(job.notification,);
  turns.watching = false;
  print({
    outcomes: [outcome,],
    longestHoldUpMilliseconds: turns.longest,
    postMilliseconds: outcome.milliseconds,
  },);
}

await run();
