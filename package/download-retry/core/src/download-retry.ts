/**
 The retry policy every CI download and existence request of this repository uses when a connection fails.

 One place states how often and how long a retry waits. `curl` downloads of files whose bytes are checked afterwards
 get `--retry-all-errors`, so a failed connection, a timeout or a broken transfer is tried again. A `curl` request
 that asks a question whose answer can change what a job does gets `--retry-connrefused` instead: curl's plain
 `--retry` does not retry a refused connection, `--retry-all-errors` would also retry an HTTP error such as a 404
 under `--fail`, and a 404 must still fail at once. A `fetch` download retries only a rejected fetch (a failed
 connection or an aborted transfer), never a resolved HTTP error such as a 404.

 `curl`'s own manual defines the retry conditions: plain `--retry` retries a timeout and HTTP 408, 429, 500, 502,
 503, 504, 522 and 524; `--retry-connrefused` adds ECONNREFUSED; `--retry-all-errors` retries any error.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

//region How often and how long

/**
 How many times a download tries a failed transfer again instead of stopping at the first failure.

 The Playwright registry workflow steps used three retries two seconds apart since commit f0769417625, and every CI
 download now shares that value.
 */
export const DOWNLOAD_RETRY_COUNT = 3;

/**
 Seconds a `curl` download waits between two attempts.

 The Playwright registry workflow steps used three retries two seconds apart since commit f0769417625, and every CI
 download now shares that value.
 */
export const DOWNLOAD_RETRY_DELAY_SECONDS = 2;

/**
 Milliseconds in one second, for a `fetch` download's wait.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Values a test may replace to make a retried wait short.
 */
export type CurlRetryOptions = {
  /**
   How many retries to pass, {@link DOWNLOAD_RETRY_COUNT} by default.
   */
  readonly retryCount?: number;
  /**
   Seconds between retries to pass, {@link DOWNLOAD_RETRY_DELAY_SECONDS} by default.
   */
  readonly retryDelaySeconds?: number;
};

/**
 The flags that set only the retry count and delay.

 @param retryCount - How many retries to pass

 @param retryDelaySeconds - Seconds between retries to pass

 @returns `--retry`, its count, `--retry-delay` and its seconds

 @example
 ```ts
 const flags = curlRetryFlags({});
 ```
 */
function curlRetryFlags({
  retryCount = DOWNLOAD_RETRY_COUNT,
  retryDelaySeconds = DOWNLOAD_RETRY_DELAY_SECONDS,
}: CurlRetryOptions,): readonly string[] {
  return [
    '--retry',
    String(retryCount,),
    '--retry-delay',
    String(retryDelaySeconds,),
  ];
}

//endregion How often and how long

//region The two retry modes

/**
 Options for a download whose bytes are checked afterwards, so any failed attempt is worth trying again.

 @param options - Test overrides for the count and delay

 @returns The shared retry count and delay, with `--retry-all-errors`

 @example
 ```ts
 const flags = curlDownloadRetryFlags();
 ```
 */
export function curlDownloadRetryFlags(options: CurlRetryOptions = {},): readonly string[] {
  return [
    ...curlRetryFlags(options,),
    '--retry-all-errors',
  ];
}

/**
 Options for a request that asks whether something exists, where an HTTP error such as 404 must fail at once.

 @param options - Test overrides for the count and delay

 @returns The shared retry count and delay, with `--retry-connrefused`

 @example
 ```ts
 const flags = curlExistenceRetryFlags();
 ```
 */
export function curlExistenceRetryFlags(options: CurlRetryOptions = {},): readonly string[] {
  return [
    ...curlRetryFlags(options,),
    '--retry-connrefused',
  ];
}

//endregion The two retry modes

//region A fetch download

/**
 Options for a `fetch` download: what to request, how many attempts, how long between them, and the fetch to call.
 */
export type FetchDownloadOptions = {
  /**
   Address to request.
   */
  readonly url: string;
  /**
   Request options for every attempt, or a factory that builds them fresh for each attempt.
   */
  readonly init?: RequestInit | (() => RequestInit);
  /**
   How many retries to attempt, {@link DOWNLOAD_RETRY_COUNT} by default.
   */
  readonly retryCount?: number;
  /**
   Milliseconds to wait between attempts, {@link DOWNLOAD_RETRY_DELAY_SECONDS} seconds by default.
   */
  readonly retryDelayMilliseconds?: number;
  /**
   The fetch to call, `globalThis.fetch` by default.
   */
  readonly fetchImpl?: (
    url: string,
    init?: RequestInit,
  ) => Promise<Response>;
};

/**
 Requests one address, trying again when `fetch` rejects with a failed connection.

 An HTTP answer such as a 404 resolves and is returned at once; only a rejected request is tried again.

 @param url - Address to request

 @param init - Request options for every attempt, or a factory that builds them fresh for each attempt

 @param retryCount - How many retries to attempt

 @param retryDelayMilliseconds - Milliseconds to wait between attempts

 @param fetchImpl - The fetch to call

 @returns The last fetch's response

 @throws The last fetch's rejection when every attempt fails

 @example
 ```ts
 const response = await fetchDownloadWithRetries({ url: 'https://example.invalid/archive.tar.gz', },);
 ```
 */
export async function fetchDownloadWithRetries(
  {
    url,
    init,
    retryCount = DOWNLOAD_RETRY_COUNT,
    retryDelayMilliseconds = DOWNLOAD_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND,
    fetchImpl = fetch,
  }: FetchDownloadOptions,
): Promise<Response> {
  for (let attempt = 0; attempt <= retryCount; attempt += 1) {
    try {
      // A retry starts a fresh request, and callers may pass a factory to renew an abort timeout.
      // oxlint-disable-next-line eslint/no-await-in-loop -- attempts run one after another by definition.
      return await fetchImpl(
        url,
        (typeof init) === 'function' ? init() : init,
      );
    }
    catch (error) {
      if (attempt === retryCount)
        throw error;
      // A failed attempt waits before the next one, timed by a test with a short wait handed in.
      // oxlint-disable-next-line eslint/no-await-in-loop -- attempts run one after another by definition.
      await wait(retryDelayMilliseconds,);
    }
  }
  throw new Error('fetchDownloadWithRetries ran past its attempts',);
}

//endregion A fetch download

//region Retrying a question with growing pauses

/**
 Options for {@link retryWithGrowingWaits}: how long the first pause is, the bound on all pauses together, how fast each
 pause grows, and the wait a test may replace.
 */
export type GrowingWaitRetryOptions<T> = {
  /**
   The question; its rejection is a failed attempt and its zero-based attempt number is passed in.
   */
  readonly operation: (attempt: number) => Promise<T>;
  /**
   Milliseconds the first pause lasts.
   */
  readonly firstWaitMilliseconds: number;
  /**
   Longest total of all pauses together, in milliseconds. The retry stops when the next pause would pass it.
   */
  readonly maximumTotalWaitMilliseconds: number;
  /**
   Factor each pause grows by, `2` by default.
   */
  readonly growthFactor?: number;
  /**
   The wait to call, `node:timers/promises.setTimeout` by default; a test hands in one that records or shortens it.
   */
  readonly waitImpl?: (milliseconds: number) => Promise<void>;
};

/**
 Runs a question that can fail transiently, asking again after pauses that double until the total pause bound is reached.

 The operation receives the zero-based attempt number. The first wait after a failed attempt is
 `firstWaitMilliseconds`, and each later wait is multiplied by `growthFactor`. A pause that would carry the total past
 `maximumTotalWaitMilliseconds` is not taken, and the last failure is thrown instead.

 @param operation - The question; its rejection is a failed attempt

 @param firstWaitMilliseconds - Milliseconds the first pause lasts

 @param maximumTotalWaitMilliseconds - Longest total of all pauses together

 @param growthFactor - Factor each pause grows by, 2 by default

 @param waitImpl - The wait to call, `node:timers/promises.setTimeout` by default

 @returns What the first successful attempt returned

 @throws {@link RangeError} When the first wait is not positive, the total bound is negative, or the growth factor is not above one

 @throws The last failure when the pause bound is reached

 @example
 ```ts
 const answer = await retryWithGrowingWaits({
   operation: () => askServer(),
   firstWaitMilliseconds: 2_000,
   maximumTotalWaitMilliseconds: 120_000,
 });
 ```
 */
export async function retryWithGrowingWaits<T>({
  operation,
  firstWaitMilliseconds,
  maximumTotalWaitMilliseconds,
  growthFactor = 2,
  waitImpl = wait,
}: GrowingWaitRetryOptions<T>,): Promise<T> {
  if (!(firstWaitMilliseconds > 0)) throw new RangeError('firstWaitMilliseconds must be positive',);
  if (maximumTotalWaitMilliseconds < 0)
    throw new RangeError('maximumTotalWaitMilliseconds must not be negative',);
  if (!(growthFactor > 1)) throw new RangeError('growthFactor must be greater than one',);
  for (
    let attempt = 0, pauseMilliseconds = firstWaitMilliseconds, waitedMilliseconds = 0;
    ;
    attempt += 1
  ) {
    try {
      // Attempts run one after another by definition, so each waits for the previous one's answer.
      // oxlint-disable-next-line eslint/no-await-in-loop -- attempts run one after another by definition.
      return await operation(attempt,);
    }
    catch (error) {
      if ((waitedMilliseconds + pauseMilliseconds) > maximumTotalWaitMilliseconds) throw error;
      // A failed attempt waits before the next one, timed by a test with a short wait handed in.
      // oxlint-disable-next-line eslint/no-await-in-loop -- attempts run one after another by definition.
      await waitImpl(pauseMilliseconds,);
      waitedMilliseconds += pauseMilliseconds;
      pauseMilliseconds *= growthFactor;
    }
  }
}

//endregion Retrying a question with growing pauses
