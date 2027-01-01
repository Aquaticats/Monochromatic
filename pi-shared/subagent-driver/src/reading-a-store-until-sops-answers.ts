/**
 Reading one checkout's sops store, trying once more after the start's own pause when sops gives no answer inside its window.

 A disk table busy for a moment is a state a real run meets, and the reader's `SOPS_TIMEOUT_MS` is the reader's bound rather than
 the store's own refusal. The first timeout is said on the driver's standard error with the wait that follows it, and the store is
 read again before the caller decides whether the run may start: a store that still cannot be read throws the caller's error and
 starts no Pi.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import { START_PAUSE_MILLISECONDS, } from './driver-constants.ts';
import type { SecretValue, } from './secret-value-masking.ts';
import { driverLogger, } from './the-logger-a-driver-reports-through.ts';

//region Constants

/**
 How many times one read of a checkout's store is made when sops gives no answer inside `SOPS_TIMEOUT_MS`.

 Issue 6556's four starts of 2026-11-26 and the driver's suite failure of 2026-12-17 each met one sops timeout: a disk table busy
 for a moment is what `doc/troubleshooting/pi-neuralwatt-encrypted-store-timeout.md` walks. One more try after the pause a start
 already gives a condition that passes lets that moment pass, and a store that times out twice still stops the run before Pi is
 started, so no run begins without its values masked.
 */
export const STORE_READ_ATTEMPTS = 2;

//endregion Constants

//region Types

/**
 The outcome of one read of a store's values, with the failure kept for telling a timeout from a refusal.
 */
export type StoreValuesRead =
  | { readonly values: readonly SecretValue[] }
    | {
      readonly cause: string;
      readonly failure: unknown;
    };

//endregion Types

//region Reading with one retry

/**
 Reads a store's values, trying once more after the start's own pause when the failure was a sops timeout.

 A failure that is no timeout is the reader's refusal and is answered at once, with no wait and no second read.

 @param where - the store named for a reader, such as `the .env.local.json of <checkout>`

 @param readOnce - one read through the reader that owns the store

 @param waitForRetry - how the pause before the second read is taken, which a test replaces to record it

 @returns the values, or why the last read could not read them

 @example
 ```ts
 const read = await readingTheStoreUntilItAnswers({ where: 'the .env.local.json of /repo', readOnce, },);
 ```
 */
export async function readingTheStoreUntilItAnswers({
  where,
  readOnce,
  waitForRetry = waitForTheStoreToAnswerAgain,
}: {
  readonly where: string;
  readonly readOnce: () => Promise<StoreValuesRead>;
  readonly waitForRetry?: (milliseconds: number) => Promise<void>;
},): Promise<StoreValuesRead> {
  return await readingAtAnAttempt({
    attempt: 1,
    where,
    readOnce,
    waitForRetry,
  },);
}

/**
 Reads a store once, trying the next attempt when this one was a sops timeout and attempts remain.

 @param attempt - the attempt this read is

 @param where - the store named for a reader

 @param readOnce - one read through the reader that owns the store

 @param waitForRetry - how the pause before the next read is taken

 @returns the values, or why the last read could not read them
 */
async function readingAtAnAttempt({
  attempt,
  where,
  readOnce,
  waitForRetry,
}: {
  readonly attempt: number;
  readonly where: string;
  readonly readOnce: () => Promise<StoreValuesRead>;
  readonly waitForRetry: (milliseconds: number) => Promise<void>;
},): Promise<StoreValuesRead> {
  /**
   What this attempt's read answered.
   */
  const read = await readOnce();
  /**
   Whether this attempt's read failed because sops timed out, which a later attempt may answer.
   */
  const timedOut = ('cause' in read)
    && isATimeoutOfTheStore({ failure: read.failure, });
  if (timedOut && (attempt < STORE_READ_ATTEMPTS)) {
    /**
     The logger of this module's own lines, tagged with the name of the function that writes them.
     */
    const l = tagged({
      l: driverLogger,
      tag: readingTheStoreUntilItAnswers.name,
    },);
    l.error(
      `${where} could not be read at attempt ${String(attempt,)} of ${String(
        STORE_READ_ATTEMPTS,
      )}: ${read.cause}. No Pi starts unless this store is read, so it is tried again in ${String(
        START_PAUSE_MILLISECONDS,
      )} ms`,
    );
    // The line is on standard error before the wait begins, so a reader of the unit journal meets it as it happens.
    await l.flush();
    await waitForRetry(START_PAUSE_MILLISECONDS,);
    return await readingAtAnAttempt({
      attempt: attempt + 1,
      where,
      readOnce,
      waitForRetry,
    },);
  }
  return read;
}

/**
 Waits before one more read of a store that timed out.

 @param milliseconds - how long the pause is
 */
async function waitForTheStoreToAnswerAgain(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 Says whether a store read failed because sops timed out, which is a failure a moment later may answer.

 The reader's error is bundled into this package's build, so an error built through the dependency's source entry is a copy of
 the same class: its name and kind are what the reader builds and what this check reads across that boundary.

 @param failure - the failure the reader threw

 @returns whether it was a sops timeout
 */
function isATimeoutOfTheStore({ failure, }: { readonly failure: unknown },): boolean {
  return Error.isError(failure,)
    && (failure.name === 'EnvLocalJsonDecryptError')
    && ('kind' in failure)
    && (failure.kind === 'timeout');
}

//endregion Reading with one retry
