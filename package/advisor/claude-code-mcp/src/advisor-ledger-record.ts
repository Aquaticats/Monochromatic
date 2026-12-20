/**
 Ledger facts derived from one call's reviewer attempts: total tokens and a
 plain fallback reason.

 @module
 */

import type {
  ReviewerAttempt,
  ReviewerFallback,
} from './reviewer-types.ts';

//region Constants

/**
 Sentinel returned when no attempt or fallback reason exists.
 */
export const NO_FALLBACK_REASON: unique symbol = Symbol(
  'advisor/no-fallback-reason',
);

//endregion Constants

//region Helpers

/**
 Read one attempt's token total, counting input, cache-creation, cache-read and
 output counts once each and not counting thinking again inside output.

 @param attempt - attempt whose usage fields are summed

 @returns token count for this attempt, zero when it reported none

 @example
 ```ts
 attemptTokens(attempt);
 ```
 */
function attemptTokens(attempt: ReviewerAttempt,): number {
  /**
   Usage the attempt reported, when it carried any.
   */
  const { usage, } = attempt;
  if (usage === undefined)
    return 0;
  return (usage.inputTokens ?? 0)
    + (usage.cacheCreationInputTokens ?? 0)
    + (usage.cacheReadInputTokens ?? 0)
    + (usage.outputTokens ?? 0);
}

/**
 Collapse line breaks in a reason so it stays on one ledger line.

 @param text - reason text that may carry line breaks

 @returns one-line text with surrounding whitespace removed

 @example
 ```ts
 oneLine('a\nb');
 ```
 */
function oneLine(text: string,): string {
  return text
    .split('\n',)
    .join(' ',)
    .split('\r',)
    .join(' ',)
    .trim();
}

//endregion Helpers

//region Public API

/**
 Sum tokens across every attempt of one call, attempts counted once each.

 @param attempts - attempts made during the call, retries and fallback included

 @returns total token count written to the ledger

 @example
 ```ts
 tokensUsedByAttempts(attempts);
 ```
 */
export function tokensUsedByAttempts(attempts: readonly ReviewerAttempt[],): number {
  return attempts.reduce(
    function addAttemptTotal(
      total: number,
      attempt: ReviewerAttempt,
    ): number {
      return total + attemptTokens(attempt,);
    },
    0,
  );
}

/**
 Describe why earlier models did not answer in one ledger field.

 @param fallbacks - fallback failures reported by the answering run

 @returns one-line fallback reason, or {@link NO_FALLBACK_REASON} when none failed

 @example
 ```ts
 fallbackReasonOf([{ model: 'fable', outcome: 'error-result', reason: 'unavailable' }]);
 ```
 */
export function fallbackReasonOf(
  fallbacks: readonly ReviewerFallback[],
): string | typeof NO_FALLBACK_REASON {
  if (fallbacks.length === 0)
    return NO_FALLBACK_REASON;
  return fallbacks
    .map(function describeFallback(fallback,): string {
      return `${fallback.model} did not answer (${fallback.outcome}): ${oneLine(fallback.reason,)}`;
    },)
    .join('; ',);
}

/**
 Describe every failed attempt in one ledger field, used when no model
 answered.

 @param attempts - attempts made before the call failed

 @returns one-line description of every attempt that did not answer, or {@link NO_FALLBACK_REASON}

 @example
 ```ts
 failedAttemptsReason(attempts);
 ```
 */
export function failedAttemptsReason(
  attempts: readonly ReviewerAttempt[],
): string | typeof NO_FALLBACK_REASON {
  /**
   Descriptions of attempts that did not answer.
   */
  const parts: string[] = [];
  for (const attempt of attempts) {
    if (attempt.outcome === 'answered')
      continue;
    parts.push(
      `${attempt.model} did not answer (${attempt.outcome}): ${oneLine(attempt.reason ?? attempt.outcome,)}`,
    );
  }
  if (parts.length === 0)
    return NO_FALLBACK_REASON;
  return parts.join('; ',);
}

//endregion Public API
