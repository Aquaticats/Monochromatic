/**
 Turn provider quota facts into bounded retry windows, not estimates of free slots.
 @module
 */

//region Provider error and timestamp formats

/**
 The size below which a member answered, learned from a refusal for size.

 A member that refuses a request of one size is not asked for a request that size or larger for the
 rest of the Pi session. The bound is a request size, not a window: the record shows a member that
 refused a request well below the window it publishes
 (`doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`,
 "The member refuses below the window it is registered with"), so the published window cannot be the
 bound. It is also not a number this package sets: it is the estimate of the request the member
 refused, or a count the refusal itself names.

The knowledge is kept for the session and never widens: a provider that raises its limit costs that
 member the requests at or above the bound until a new session reads its window again, while every
 request below the bound is still asked of it. Nothing here demotes the member: the bound is size
 evidence, and a request it does not cover is admitted as before.
 */
export type SizeBound = {
  /**
   Estimated input tokens of the request the member refused, which it is not asked at or above.
   */
  readonly refusedAtTokens: number;
};

/**
 Whether a member's learned bound covers this request.

 @param bound - learned bound, which the caller reads only after the member refused for size

 @param requestTokens - input tokens this request is estimated to carry

 @returns whether the member should be passed over for this request

 @example
 ```ts
 exceedsLearnedBound({ bound: { refusedAtTokens: 519_384 }, requestTokens: 519_384 }); // true
 ```
 */
export function exceedsLearnedBound({
  bound,
  requestTokens,
}: {
  readonly bound: SizeBound;
  readonly requestTokens: number;
},): boolean {
  return requestTokens >= bound.refusedAtTokens;
}

//endregion Provider error and timestamp formats

//region Re-exported readings

export {
  isTransientRefusal,
  unreachableCode,
  isSizeRefusal,
  isCompletionFailure,
  isBackendFailure,
  isNoResponseInTimeFailure,
  blockedByLabelOf,
  hasBlockedByLabelOpening,
  hasOpenAiPolicyOpening,
  hasOpenAiPolicyOpeningAnywhere,
  isPolicyStop,
  isRateLimit,
} from './provider-failure-readings.ts';

export {
  field,
  finiteNumber,
  resetTime,
  syntheticReset,
} from './quota-value-reading.ts';

export {
  DAY_MS,
  FAILED_REQUEST_HOLD_MS,
  headerReset,
  HOUR_MS,
  MINUTE_MS,
  refusalReset,
  type ResponseEvidence,
  SECOND_MS,
} from './response-header-evidence.ts';

//endregion Re-exported readings
