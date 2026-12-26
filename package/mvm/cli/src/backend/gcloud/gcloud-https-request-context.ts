/**
 What every request of one Compute Engine HTTPS read shares, and its signal.

 @module
 */

import type { GcloudAccessTokenProvider, } from './gcloud-access-token.ts';

/**
 Sentinel returned when a request has no deadline and no caller signal.
 */
export const NO_REQUEST_SIGNAL: unique symbol = Symbol('NO_REQUEST_SIGNAL: request has no bound');

//region Requests

/**
 Context every request of one read shares.
 */
export type ReadContext = {
  readonly baseUrl: string;
  readonly callerSignal?: AbortSignal;
  readonly deadlineAt?: number;
  readonly deadlineMs?: number;
  readonly provider: GcloudAccessTokenProvider;
};

/**
 Builds the request signal from the deadline and the caller's abort signal.
 
 @param context - read context

 @returns signal, or NO_REQUEST_SIGNAL when the request has no bound

 @example
 ```ts
 requestSignal({ baseUrl: '', provider });
 ```
 */
export function requestSignal(context: ReadContext,): AbortSignal | typeof NO_REQUEST_SIGNAL {
  /**
   Bound signals combined for the request.
   */
  const bounds: AbortSignal[] = [];
  if (context.deadlineAt !== undefined) {
    /**
     Time left before the read's deadline.
     */
    const remainingMs = context.deadlineAt - Date.now();
    bounds.push(
      AbortSignal.timeout(Math.max(
        1,
        remainingMs,
      ),),
    );
  }
  if (context.callerSignal !== undefined)
    bounds.push(context.callerSignal,);
  if (bounds.length === 0)
    return NO_REQUEST_SIGNAL;
    /**
   Only signal, when one waits.
   */
  const [only,] = bounds;
  return ((bounds.length === 1) && (only !== undefined)) ? only : (only === undefined ? NO_REQUEST_SIGNAL : AbortSignal.any(bounds,));
}

/**
 Extracts the provider's own message and error reasons from an error body,
 without any token.

 @param provider - token provider whose tokens are masked

 @param inBody - response body

 @returns safe provider words, empty when none
 */
