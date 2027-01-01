/**
 The waits a request may take for a provider-reported retry window, and the budget Pi owns that bounds
 them.
 @module
 */

import { DEFAULT_MAX_AGENT_RETRY_DELAY_MS, } from '@earendil-works/pi-ai';
import { sleep, } from '@earendil-works/pi-ai/utils/sleep';
import { SettingsManager, } from '@earendil-works/pi-coding-agent';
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

/**
 What one request has spent waiting so far, replaced whole as each wait ends.
 */
export type RequestWaitsTaken = Readonly<{
  /**
   How many waits this request has taken.
   */
  count: number;
  /**
   Time those waits took together, in milliseconds.
   */
  totalMs: number;
}>;

/**
 A request that has waited for nothing yet.
 */
export const NO_WAITS_TAKEN: RequestWaitsTaken = {
  count: 0,
  totalMs: 0,
};

//endregion The windows one request found

//region The budget Pi owns

/**
 Pi's retry settings, as far as the pool reads them.

 A retry policy is optional in Pi's effective settings, and Pi's own `getRetrySettings` fills each field
 from its defaults (`@earendil-works/pi-coding-agent` dist/core/settings-manager.js), where the count of
 tries is `SETTINGS_DEFAULTS.retry.maxRetries` and the cap on one delay is
 `DEFAULT_MAX_AGENT_RETRY_DELAY_MS` (`dist/core/settings-defaults.js`). Reading the same fields keeps
 the pool's budget the one Pi's own retry obeys, with no number of this package in it.
 */
export type RetryWaitSettings = Readonly<{
  retry?: Readonly<{
    maxAgentDelayMs?: number;
    maxRetries?: number;
  }>;
}>;

/**
 What one request may spend waiting out provider windows: a total time and a count of waits.

 Both numbers are the ones Pi's own retry gives a failed request, so a host that turns retry down
 shortens the pool's waits with it, and a host that names no policy waits as Pi's defaults do.
 */
export type RequestWaitBudget = Readonly<{
  /**
   Longest a request may wait in all, in milliseconds: every try Pi's retry makes, each at its cap.
   */
  totalMs: number;
  /**
   How many waits a request may take: one for each try Pi's retry makes.
   */
  waits: number;
}>;

/**
 How many times Pi's own retry asks a failed request again when the settings Pi reports name no count
 of tries.

 The count is never a number of this package: `SettingsManager.inMemory().getRetrySettings()`, which
 `@earendil-works/pi-coding-agent` exports at run time, fills every field from Pi's defaults, so asking
 it answers what Pi's own retry would do. A policy Pi reports always wins over it, and a policy that
 names `maxRetries: 0`, which is a host asking Pi never to retry, leaves a request no wait at all.

 The settings manager is built in memory and reads no file, and one is built per request that reaches
 this point, which is only a request whose host's settings name no count of tries.

 @returns Pi's own count of tries, as the installed release resolves it

 @example
 ```ts
defaultRetryTries(); // Pi's own count of tries
 ```
 */
function defaultRetryTries(): number {
  return SettingsManager.inMemory()
    .getRetrySettings()
    .maxRetries;
}

//endregion The budget Pi owns

//region Reading Pi's retry timing

/**
 A source of Pi's retry timing, so a setting changed mid-session is obeyed by the next wait.
 */
export type RetryWaitsOwner = {
  /**
   Longest a single wait between two tries of one request may last, in milliseconds.
   */
  readonly longestRetryWaitMs: () => number;
  /**
   What one request may spend waiting out provider windows, read when a wait is decided.
   */
  readonly requestWaitBudget: () => RequestWaitBudget;
};

/**
 Read Pi's retry timing through the settings the host hands over.

 @param getSettings - Pi's own reader, which returns a copy of the effective settings

 @returns owner that reports the ceiling and the budget when a wait is decided

 @example
 ```ts
 retryWaitsOf(() => ({ retry: { maxAgentDelayMs: 60_000, maxRetries: 3 } }));
 ```
 */
export function retryWaitsOf(getSettings: () => RetryWaitSettings,): RetryWaitsOwner {
  return {
    longestRetryWaitMs(): number {
      return longestRetryWaitMs(getSettings(),);
    },
    requestWaitBudget(): RequestWaitBudget {
      return requestWaitBudget(getSettings(),);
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

/**
 What one request may spend waiting out provider windows, from the settings Pi hands an extension.

 The total is every try Pi's retry makes, each at the longest delay it may take, which is the time Pi
 would have spent on one request before it gave up on it. A policy that names no count of tries leaves
 Pi's own default, and a count of zero is a host that turned retry off, so the request waits for no
 window at all.

 @param settings - Pi's effective settings, as `getSettings()` reports them

 @returns the total time and the count of waits one request may take

 @example
 ```ts
 requestWaitBudget({ retry: { maxAgentDelayMs: 60_000, maxRetries: 3 } }); // { totalMs: 180000, waits: 3 }
 ```
 */
export function requestWaitBudget(settings: RetryWaitSettings,): RequestWaitBudget {
  /**
   How many tries Pi's own retry makes for one request.
   */
  const tries = retryTries(settings,);
  return {
    totalMs: tries * longestRetryWaitMs(settings,),
    waits: tries,
  };
}

/**
 How many tries Pi's own retry makes for one request, from the policy the host reports.

 @param settings - Pi's effective settings, as `getSettings()` reports them

 @returns a whole count of tries, or zero when the policy names none Pi can use

 @example
 ```ts
 retryTries({ retry: { maxRetries: 8 } }); // 8
 ```
 */
function retryTries(settings: RetryWaitSettings,): number {
  /**
   Retry policy Pi's effective settings carry, absent when the files name none.
   */
  const { retry, } = settings;
  /**
   Count the policy states, or the one Pi's own defaults state when it states none.
   */
  const stated = retry?.maxRetries ?? defaultRetryTries();
  if (!Number.isSafeInteger(stated,))
    return 0;
  if (stated < 1)
    return 0;
  return stated;
}

//endregion Reading Pi's retry timing

//region The window that ends first

/**
 The window that ends first among the members one request could not ask, as a list of one or none.

 Only this window is waited for, and every member whose window ends later is named in the failure
 rather than waited for beside it: a request takes one window at a time, and the one that ends first is
 the one that can be waited out earliest.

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
 Whether a request may still wait out the window that ends first.

 Three things end the waiting: nothing is left to wait for because the window has ended, the request
 has taken as many waits as Pi's retry makes tries, or the window ends beyond the time the budget has
 left. A request that meets any of them stops instead of holding its turn open, which is what keeps a
 hold of hours or days from becoming a wait.

 @param remainingMs - time until the window that ends first has ended

 @param budget - what this request may spend waiting in all

 @param waited - what it has spent so far

 @returns whether the pool waits for that window

 @example
 ```ts
 canWaitForWindow({ remainingMs: 120_000, budget: { totalMs: 180_000, waits: 3 }, waited: { count: 0, totalMs: 0 } }); // true
 ```
 */
export function canWaitForWindow({
  remainingMs,
  budget,
  waited,
}: {
  readonly remainingMs: number;
  readonly budget: RequestWaitBudget;
  readonly waited: RequestWaitsTaken;
},): boolean {
  if (remainingMs <= 0)
    return false;
  if (waited.count >= budget.waits)
    return false;
  return remainingMs <= (budget.totalMs - waited.totalMs);
}

//endregion The window that ends first

//region Waiting and writing an amount of time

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

//endregion Waiting and writing an amount of time
