/**
 The fetch download waits only as long as its retry policy says between
 attempts.

 A retry waits on purpose, so the test makes every attempt fail and times the
 whole refused call with its own wall clock, against a control that waits the
 same declared total in one plain timer. Each side takes turns, on the
 fastest turn of each, and the bound allows the small jitter of two real
 timers. A wait longer than declared, such as one more delay or a doubled
 delay, takes more than the allowed multiple of the control.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectWithinTimesOfControl,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  fetchDownloadWithRetries,
  retryWithGrowingWaits,
} from './index.ts';

//region Bound

/**
 Most the subject's fastest turn may take of the control's fastest turn. Two
 Google Cloud runs on 2026-12-25 measured 1.00 and 1.01 on unchanged code
 (151.2 ms against 150.3 ms); the control waits the same declared total in
 one plain timer.
 */
const MOST_TIMES_CONTROL = 1.5;

/**
 Share of the declared total the subject must wait at least, so a call that
 skipped its waits cannot pass by finishing at once.
 */
const MIN_SHARE_OF_DECLARED_WAIT = 0.9;

/**
 Retries the subject asks for, so one extra wait is a visible share of the
 declared total.
 */
const RETRY_COUNT = 3;

/**
 Milliseconds the subject and control each wait after one attempt.
 */
const RETRY_DELAY_MILLISECONDS = 50;

/**
 Milliseconds the declared policy waits over all attempts.
 */
const DECLARED_WAIT_MILLISECONDS = RETRY_COUNT * RETRY_DELAY_MILLISECONDS;

/**
 Longest a test may run, leaving room for the retry comparison's extra turns.
 */
const TEST_TIMEOUT_MS = 30_000;

//endregion Bound

/**
 A fetch that always rejects, as a failed connection does.

 @returns Rejection of the refused request
 */
function refusingFetch(): Promise<Response> {
  return Promise.reject(new Error('fixture connection refused',),);
}

/**
 First pause of the growing-wait schedule, in milliseconds.
 */
const GROWING_FIRST_WAIT_MILLISECONDS = 20;

/**
 Factor the growing-wait pauses multiply by.
 */
const GROWING_FACTOR = 2;

/**
 Pause bound of the growing-wait schedule, in milliseconds.
 */
const GROWING_WAIT_BOUND_MILLISECONDS = 200;

/**
 Total the growing-wait schedule pauses within that bound: 20 + 40 + 80.
 */
const GROWING_DECLARED_WAIT_MILLISECONDS = 140;

/**
 One subject turn: run the growing-wait retry until its last attempt fails,
 and answer the wall-clock milliseconds it took.

 @returns Milliseconds of the refused call
 */
async function growingRefusedCallMilliseconds(): Promise<number> {
  /**
   Time the call starts.
   */
  const started = performance.now();
  try {
    await retryWithGrowingWaits({
      operation: function refusingAttempt() {
        return Promise.reject(new Error('fixture connection refused',),);
      },
      firstWaitMilliseconds: GROWING_FIRST_WAIT_MILLISECONDS,
      maximumTotalWaitMilliseconds: GROWING_WAIT_BOUND_MILLISECONDS,
      growthFactor: GROWING_FACTOR,
    },);
  }
  catch (error) {
    expect(error,).toBeInstanceOf(Error,);
  }
  return performance.now() - started;
}

/**
 One control turn: wait the growing-wait schedule's declared total in one
 plain timer.

 @returns Milliseconds the plain wait took
 */
async function growingDeclaredWaitMilliseconds(): Promise<number> {
  /**
   Time the wait starts.
   */
  const started = performance.now();
  await wait(GROWING_DECLARED_WAIT_MILLISECONDS,);
  return performance.now() - started;
}

/**
 One subject turn: run the retrying fetch until its last attempt fails, and
 answer the wall-clock milliseconds it took.

 @returns Milliseconds of the refused call
 */
async function refusedCallMilliseconds(): Promise<number> {
  /**
   Time the call starts.
   */
  const started = performance.now();
  try {
    await fetchDownloadWithRetries({
      fetchImpl: refusingFetch,
      retryCount: RETRY_COUNT,
      retryDelayMilliseconds: RETRY_DELAY_MILLISECONDS,
      url: 'http://127.0.0.1:1/unused',
    },);
  }
  catch (error) {
    expect(error,).toBeInstanceOf(Error,);
  }
  return performance.now() - started;
}

/**
 One control turn: wait the declared total in one plain timer.

 @returns Milliseconds the plain wait took
 */
async function declaredWaitMilliseconds(): Promise<number> {
  /**
   Time the wait starts.
   */
  const started = performance.now();
  await wait(DECLARED_WAIT_MILLISECONDS,);
  return performance.now() - started;
}

await describe({
  name: fetchDownloadWithRetries.name,
  concurrency: 1,
  children: [
    it({
      name: 'waits no longer than the retry count and delay it was given',
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        /**
         Timings of the refused call and the declared wait.
         */
        const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
          what: 'fetchDownloadWithRetries waiting between attempts',
          subject: refusedCallMilliseconds,
          control: declaredWaitMilliseconds,
          mostTimes: MOST_TIMES_CONTROL,
        },);
        expect(
          measurement.subjectMs,
        ).toBeGreaterThanOrEqual(DECLARED_WAIT_MILLISECONDS * MIN_SHARE_OF_DECLARED_WAIT,);
        console.log(
          `fetch retry wait: subject ${measurement.subjectMs.toFixed(1,)} ms, control ${
            measurement.controlMs.toFixed(1,)
          } ms, ratio ${measurement.ratio.toFixed(2,)}`,
        );
      },
    },),
    it({
      name: 'waits no longer than the growing schedule within its bound',
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        /**
         Timings of the growing-wait call and the declared wait.
         */
        const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
          what: 'retryWithGrowingWaits waiting between attempts',
          subject: growingRefusedCallMilliseconds,
          control: growingDeclaredWaitMilliseconds,
          mostTimes: MOST_TIMES_CONTROL,
        },);
        expect(
          measurement.subjectMs,
        ).toBeGreaterThanOrEqual(GROWING_DECLARED_WAIT_MILLISECONDS * MIN_SHARE_OF_DECLARED_WAIT,);
      },
    },),
  ],
},);
