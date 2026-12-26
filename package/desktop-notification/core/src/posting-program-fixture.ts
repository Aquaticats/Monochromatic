#!/usr/bin/env node
/**
 A program that posts through the built package, so that a test sees what the process does and ends with, and
 gives it a bus of the test's own through its environment. It prints one JSON line.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  isMainThread,
  parentPort,
  Worker,
  workerData,
} from 'node:worker_threads';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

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
type PostJob = {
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
type WithdrawJob = {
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
type EndWorkerJob = {
  readonly step: 'end-a-worker-while-posting';
  readonly notification: JobNotification;
  readonly waitMilliseconds: number;
};

/**
 Times posts through the library beside starts of a program that posts.
 */
type TakeTurnsJob = {
  readonly step: 'take-turns-with-a-program';
  readonly program: string;
  readonly rounds: number;
};

/**
 Watches the event loop during one post.
 */
type WatchTimersJob = {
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

/**
 What a worker tells the thread that started it: the post has been handed to the library.
 */
const HANDED_OVER = 'handed over';

/**
 Time a worker gives its post to reach the waiting Rust thread before it says so.
 */
const HAND_OVER_MILLISECONDS = 100;

/**
 Pause between two looks at a file that is to go.
 */
const LOOK_AGAIN_MILLISECONDS = 5;

/**
 The notification the timed posts send.
 */
const TIMED: JobNotification = {
  appName: 'speed test',
  title: 'title',
  body: 'body',
};

/**
 Checks a job handed to this program.

 @param value - the parsed command line, or what the starting thread gave

 @returns whether it names a step
 */
function isJob(value: unknown,): value is PostingJob {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('step' in value);
}

/**
 Job from the command line, or from the thread that started this one.
 */
const job: unknown = isMainThread ? JSON.parse(process.argv[2] ?? '',) : workerData;
if (!isJob(job,))
  throw new Error('no job was given',);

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
  postWithdrawableNotification,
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

 @param asked - what to post

 @returns the outcome
 */
async function outcomeOf(asked: JobNotification,): Promise<PostOutcome> {
  /**
   What the job says about the body, apart from what the package takes.
   */
  const {
    bodyLength,
    unwritableBody = false,
    ...notification
  } = asked;
  // `JSON.stringify` cannot write a bigint. A command line cannot carry one, so it is put here.
  if (unwritableBody)
    Reflect.set(
      notification,
      'body',
      1n,
    );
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
      message: caughtValueText(error,),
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
 Posts each notification in turn and reports the outcomes.

 @param asked - the job
 */
async function postInTurn(asked: PostJob,): Promise<void> {
  /**
   Whether importing alone loaded the library.
   */
  const libraryMappedAfterImport = await libraryMapped();
  /**
   One outcome for each notification.
   */
  const outcomes: PostOutcome[] = [];
  for (const notification of asked.notifications)
    // oxlint-disable-next-line no-await-in-loop -- the notifications are posted one after another on purpose
    outcomes.push(await outcomeOf(notification,),);
  print({
    outcomes,
    libraryMappedAfterImport,
    libraryMappedAfterPosting: await libraryMapped(),
  },);
}

/**
 Says what became of a withdrawal.

 @param withdraw - what withdraws

 @returns nothing for a withdrawal that was done, and otherwise the message of what was thrown
 */
async function outcomeOfWithdrawing(withdraw: () => Promise<void>,): Promise<string> {
  try {
    await withdraw();
    return '';
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
}

/**
 Looks for a file.

 @param path - the file

 @returns whether it is there
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    console.error(`gone: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Waits until a file is gone.

 @param path - the file; nothing to wait for when left out
 */
async function untilGone(path?: string,): Promise<void> {
  if (path === undefined)
    return;
  // oxlint-disable-next-line no-await-in-loop -- each look comes after the pause that follows the one before it
  while (await isThere(path,))
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
    await wait(LOOK_AGAIN_MILLISECONDS,);
}

/**
 Posts withdrawable notifications, and withdraws the first through its block and the last by asking twice.

 @param asked - the job
 */
async function postAndWithdraw(asked: WithdrawJob,): Promise<void> {
  /**
   The one held by a block, and those that stay up after it.
   */
  const [
    inABlock,
    ...others
  ] = asked.notifications;
  if (inABlock !== undefined) {
    /**
     Withdrawn when this block ends.
     */
    await using _held = await postWithdrawableNotification(inABlock,);
  }
  /**
   Withdrawals of the others, in the order they were posted.
   */
  const withdraws: (() => Promise<void>)[] = [];
  for (const notification of others) {
    /**
     One that stays up after this loop.
     */
    // oxlint-disable-next-line no-await-in-loop -- the notifications are posted one after another on purpose
    const { withdraw, } = await postWithdrawableNotification(notification,);
    withdraws.push(withdraw,);
  }
  if (asked.tellOnceAnswered !== undefined)
    await writeFile(
      asked.tellOnceAnswered,
      '',
    );
  await untilGone(asked.withdrawOnceGone,);
  /**
   Withdraws the last.
   */
  const withdrawLast = withdraws.at(-1,);
  if (withdrawLast === undefined)
    throw new Error('the job names no notification to withdraw',);
  print({
    withdrawals: [
      await outcomeOfWithdrawing(withdrawLast,),
      await outcomeOfWithdrawing(withdrawLast,),
    ],
  },);
}

/**
 Starts a post in a worker, ends the worker, and stays alive past the answer it was waiting for. This thread
 never loads the library itself.

 @param asked - the job
 */
async function endWorkerWhilePosting(asked: EndWorkerJob,): Promise<void> {
  if (!isMainThread) {
    void outcomeOf(asked.notification,);
    await wait(HAND_OVER_MILLISECONDS,);
    parentPort?.postMessage(
      HANDED_OVER,
      [],
    );
    return;
  }
  /**
   Thread that loads the library and posts.
   */
  const worker = new Worker(
    new URL(import.meta.url,),
    { workerData: asked, },
  );
  await once(
    worker,
    'message',
  );
  await worker.terminate();
  // The Rust thread of the ended worker goes on until the service answers.
  await wait(asked.waitMilliseconds,);
  print({ aliveAfterwards: true, },);
}

/**
 Takes turns between a post through the loaded library and a start of a program that posts, timing each.

 @param asked - the job
 */
async function takeTurns(asked: TakeTurnsJob,): Promise<void> {
  /**
   Times of posts through the loaded library.
   */
  const libraryTimes: number[] = [];
  /**
   Times of starting a program for a post.
   */
  const programTimes: number[] = [];
  // The first post loads the library, which the later ones do not pay for.
  await postNotification(TIMED,);
  for (let round = 0; round < asked.rounds; round += 1) {
    /**
     When the post through the library began.
     */
    const libraryBegan = performance.now();
    // oxlint-disable-next-line no-await-in-loop -- the two ways take turns, so each waits for the one before it
    await postNotification(TIMED,);
    libraryTimes.push(performance.now() - libraryBegan,);
    /**
     When the program was started.
     */
    const programBegan = performance.now();
    /**
     The program, which posts one notification and ends.
     */
    const program = spawn(
      asked.program,
      [],
      { stdio: 'inherit', },
    );
    // oxlint-disable-next-line no-await-in-loop -- the two ways take turns, so each waits for the one before it
    await once(
      program,
      'close',
    );
    programTimes.push(performance.now() - programBegan,);
  }
  print({
    libraryTimes,
    programTimes,
  },);
}

/**
 Posts once while noting the longest the event loop stood still.

 @param asked - the job
 */
async function watchTimers(asked: WatchTimersJob,): Promise<void> {
  // The library is loaded before the timed post, so that loading is no part of what is measured.
  await postNotification(TIMED,);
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
  const outcome = await outcomeOf(asked.notification,);
  turns.watching = false;
  // The time since the last turn counts too: a post that never lets the loop come round has no turn at all.
  turns.longest = Math.max(
    turns.longest,
    performance.now() - turns.last,
  );
  print({
    outcomes: [outcome,],
    longestHoldUpMilliseconds: turns.longest,
    postMilliseconds: outcome.milliseconds,
  },);
}

if (job.step === 'post')
  await postInTurn(job,);
else if (job.step === 'post-and-withdraw')
  await postAndWithdraw(job,);
else if (job.step === 'exit-while-posting') {
  // The post is left unfinished on purpose.
  void outcomeOf(job.notification,);
  await wait(HAND_OVER_MILLISECONDS,);
  print({ libraryMappedAfterPosting: await libraryMapped(), },);
  process.exit(0,);
}
else if (job.step === 'end-a-worker-while-posting')
  await endWorkerWhilePosting(job,);
else if (job.step === 'take-turns-with-a-program')
  await takeTurns(job,);
else
  await watchTimers(job,);
