/**
 The one wait a request takes for a provider-reported retry window, and the ceiling Pi owns that bounds
 it.
 @module
 */

import { DEFAULT_MAX_AGENT_RETRY_DELAY_MS, } from '@earendil-works/pi-ai';
import { sleep, } from '@earendil-works/pi-ai/utils/sleep';
import type { Member, } from './model-pools.ts';
import {
  DAY_MS,
  HOUR_MS,
  MINUTE_MS,
  SECOND_MS,
} from './rate-limit-evidence.ts';

//region The windows one request found

/**
 One member a request could not ask because its provider named a time to come back, with that time.

 The pool records one of these per member it passes over for a provider's own timing, and nothing for a
 member it passes over for the request's size, for a local concurrency ceiling or for a reading that
 found no capacity: only a provider's statement about its own window can end while a request waits.
 */
export type ProviderRetryWindow = {
  /**
   Member the provider named a time for, which the pool asks once that time has come.
   */
  readonly member: Member;
  /**
   Exact provider and model the window belongs to, as the pool names it.
   */
  readonly label: string;
  /**
   Time the provider named, in epoch milliseconds, after which the member may be asked again.
   */
  readonly until: number;
};

//endregion The windows one request found

//region The ceiling Pi owns

/**
 Pi's retry settings, as far as the pool reads them.

 A retry policy is optional in Pi's effective settings, and Pi's own `getRetrySettings` fills each field
 from its defaults (`@earendil-works/pi-coding-agent` dist/core/settings-manager.js), where the cap on
 one delay is `DEFAULT_MAX_AGENT_RETRY_DELAY_MS` (`dist/core/settings-defaults.js`). Reading the same
 field from the same default Pi exports keeps the pool's ceiling the one Pi's own retry obeys, with no
 number of this package in it.
 */
export type RetryWaitSettings = Readonly<{
  retry?: Readonly<{
    maxAgentDelayMs?: number;
  }>;
}>;

/**
 A source of Pi's retry timing, so a setting changed mid-session is obeyed by the next wait.
 */
export type RetryWaitsOwner = {
  /**
   Longest a single wait between two tries of one request may last, in milliseconds.
   */
  readonly longestRetryWaitMs: () => number;
};

/**
 Read Pi's retry timing through the settings the host hands over.

 @param getSettings - Pi's own reader, which returns a copy of the effective settings

 @returns owner that reports the ceiling when a wait is decided

 @example
 ```ts
 retryWaitsOf(() => ({ retry: { maxAgentDelayMs: 60_000 } }));
 ```
 */
export function retryWaitsOf(getSettings: () => RetryWaitSettings,): RetryWaitsOwner {
  return {
    longestRetryWaitMs(): number {
      return longestRetryWaitMs(getSettings(),);
    },
  };
}

/**
 Pi's longest wait between two tries of one request, from the settings Pi hands an extension.

 @param settings - Pi's effective settings, as `getSettings()` reports them

 @returns the policy's cap on one retry delay, or Pi's own default when the policy names none

 @example
 ```ts
 longestRetryWaitMs({ retry: { maxAgentDelayMs: 60_000 } }); // 60000
 ```
 */
export function longestRetryWaitMs(settings: RetryWaitSettings,): number {
  /**
   Retry policy Pi's effective settings carry, absent when the files name none.
   */
  const { retry, } = settings;
  return retry?.maxAgentDelayMs ?? DEFAULT_MAX_AGENT_RETRY_DELAY_MS;
}

//endregion The ceiling Pi owns

//region The window that ends first

/**
 The window that ends first among the members one request could not ask, as a list of one or none.

 Only this window is waited for. A member whose own window ends later is not asked either, because
 waiting again would hold the turn for a time no provider asked the pool to wait.

 A list rather than an optional value, so the caller reads the absence as emptiness: `AGENTS.md` rule
 `no-nullish-union` keeps absence out of this package's types.

 @param windows - provider-reported windows one request recorded

 @returns one window when the request recorded any, and an empty list when it recorded none

 @example
 ```ts
 const [earliest] = earliestRetryWindow([{ member, label: 'neuralwatt/model', until: 2 }, { member, label: 'opencode-go/model', until: 1 }]);
 ```
 */
export function earliestRetryWindow(windows: readonly ProviderRetryWindow[],): readonly ProviderRetryWindow[] {
  /**
   Window that ends first so far, as a list of one or none.
   */
  let earliest: readonly ProviderRetryWindow[] = [];
  for (const window of windows) {
    /**
     Earliest window found before this one.
     */
    const [found,] = earliest;
    if ((found === undefined) || (window.until < found.until))
      earliest = [window,];
  }
  return earliest;
}

/**
 Cancellation that never fires, for a request Pi handed no signal for.
 */
const NEVER_ABORTED = new AbortController().signal;

/**
 Wait until the window a provider named has ended.

 The wait ends early only through the request's own cancellation, which reaches here as Pi's own
 `sleep` rejecting with the abort reason: no wait of this package's shortens it, and only the window
 that ends first is ever waited for.

 @param window - window that ends first, whose member the pool asks once it has ended

 @param signal - cancellation of the request this wait belongs to

 @example
 ```ts
 await waitForRetryWindow({ window: { member, label: 'neuralwatt/model', until: Date.now() + 2_000 } });
 ```
 */
export async function waitForRetryWindow({
  window,
  signal,
}: {
  readonly window: ProviderRetryWindow;
  readonly signal?: AbortSignal;
},): Promise<void> {
  await sleep(
    Math.max(
      0,
      window.until - Date.now(),
    ),
    signal ?? NEVER_ABORTED,
  );
}

/**
 How far off a window is, in the largest unit that still tells a person what to do about it.

 A reader of the pool's failure decides whether to ask for the work again by the size of this wait,
 which is why it is written as time a person reads rather than as an epoch millisecond count: a window
 of two seconds is worth waiting for and one of eighteen days is not.

 @param durationMs - time until the window ends

 @returns the wait, in seconds below a minute, then minutes, hours or days with one decimal

 @example
 ```ts
 waitDuration(2_000); // '2.0 seconds'
 ```
 */
export function waitDuration(durationMs: number,): string {
  if (durationMs < MINUTE_MS)
    return `${(durationMs / SECOND_MS).toFixed(1,)} seconds`;
  if (durationMs < HOUR_MS)
    return `${(durationMs / MINUTE_MS).toFixed(1,)} minutes`;
  if (durationMs < DAY_MS)
    return `${(durationMs / HOUR_MS).toFixed(1,)} hours`;
  return `${(durationMs / DAY_MS).toFixed(1,)} days`;
}

//endregion The window that ends first
