/**
 One provider-native retry for a transient failure, bounded by the operation's own deadline.

 Pi's provider adapters retry a failed request themselves. They classify the
 failure, honor the delay a server states, and fail every other failure at once
 (`isRetryableProviderError`, `validateServerRetryDelayMs` and `getRetryDelayMs`
 in `@earendil-works/pi-ai` `dist/utils/provider-retry.js`). The retry wraps the
 request that opens the stream, so it cannot repeat a stream that already
 delivered text.

 Advisor allows that retry for one failure of one request, which is what issue
 412 asks for, and gives a server's stated delay no more room than the operation
 has left. A delay longer than the remainder is refused by the adapter instead
 of being slept through, so no retry outlives the shared deadline.

 @module
 */

import type { SimpleStreamOptions, } from '@earendil-works/pi-ai';
import type { ForeignHostCapability, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Constants

/**
 Retries Advisor allows inside one provider request.

 One: issue 412 asks for a single transport, HTTP 408, 409, 429, or 5xx failure
 to be retried, and a second failure of the same request is that request's own
 failure rather than another attempt.
 */
export const ADVISOR_PROVIDER_RETRIES = 1;

//endregion Constants

//region Public API

/**
 Bounds of the provider-native retry one request carries.

 @param remainingMs - time left under the shared deadline when the request is built

 @returns retry count and the delay cap the provider adapter reads

 @example
 ```ts
 const bounds = advisorProviderRetryBounds({ remainingMs });
 ```
 */
export function advisorProviderRetryBounds(
  {
    remainingMs,
  }: ForeignHostCapability<Readonly<{ remainingMs: number }>>,
): Pick<SimpleStreamOptions, 'maxRetries' | 'maxRetryDelayMs'> {
  return {
    maxRetries: ADVISOR_PROVIDER_RETRIES,
    // The request's own window, never a fresh one: a server asking for longer
    // than the operation has left is refused at once instead of slept through.
    maxRetryDelayMs: remainingMs,
  };
}

//endregion Public API
