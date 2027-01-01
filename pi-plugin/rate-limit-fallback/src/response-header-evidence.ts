/**
 Response header and refusal body timing: how long one attempt's response told the pool to wait,
 and the retry time a refusal gives. @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { describeCaught, } from './error-class-name.ts';
import {
  digitsEnd,
  foldProviderText,
} from './provider-wire-text.ts';
import {
  type FailureEvidence,
  HTTP_REFUSAL_START,
} from './provider-failure-readings.ts';
import {
  field,
  finiteNumber,
  resetTime,
} from './quota-value-reading.ts';

/**
 Logger for refusal-body parsing, which never logs refusal text or credentials.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Milliseconds per second, for HTTP and header timestamps and for the wait a person reads.
 */
export const SECOND_MS = 1_000;

/**
 Alibaba Cloud's suggested pause for a request-rate error, not a quota cap.

 The Token Plan FAQ's section "Rate limiting and concurrency" holds an error table whose row for
 `429 Requests rate limit exceeded` gives "Requests are too concentrated in a short period" as
 the cause and, read 2026-11-30,
 "Wait about 1 minute before retrying and reduce the request frequency" as the handling.
 https://www.alibabacloud.com/help/en/model-studio/token-plan-faq#:~:text=Wait%20about%201%20minute%20before%20retrying%20and%20reduce%20the%20request%20frequency
 */
const QWEN_REQUEST_RATE_WAIT_MS = 60_000;

//region Response header evidence

/**
 What one attempt's response told the pool.

 A failed request that never reached the member leaves both fields as they started: no status was
 exposed and no timing arrived.
 */
export type ResponseEvidence = {
  /**
   Provider-supplied deadline, or zero if unavailable.
   */
  resetAt: number;
  /**
   HTTP status exposed by the physical adapter, absent when it exposed none.
   */
  status?: number;
};

/**
 Milliseconds per minute in a reset duration and in the wait a person reads.
 */
export const MINUTE_MS = 60_000;

/**
 Milliseconds per hour in a reset duration and in the wait a person reads.
 */
export const HOUR_MS = 3_600_000;

/**
 Milliseconds per day in a reset duration and in the wait a person reads.
 */
export const DAY_MS = 86_400_000;

/**
 Per-unit multipliers for durations such as OpenAI's `6m0s`.
 */
const RESET_UNITS = {
  ms: 1,
  s: SECOND_MS,
  m: MINUTE_MS,
  h: HOUR_MS,
  d: DAY_MS,
} as const;

/**
 Parse an OpenAI duration without accepting a partially parsed value.

 @param value - documented reset duration

 @returns duration in milliseconds, or zero if malformed
 */
function resetDuration(value: string,): number {
  /**
   Position of the next component and total milliseconds of all accepted components.
   */
  const scan = {
    offset: 0,
    total: 0,
  };
  while (scan.offset < value.length) {
    /**
     End of the mandatory integer part.
     */
    const wholeEnd = digitsEnd({
      value,
      offset: scan.offset,
    },);
    if (wholeEnd === scan.offset)
      return 0;
    /**
     End of the number, including any fractional digits.
     */
    const amountEnd = value[wholeEnd] === '.'
      ? digitsEnd({
        value,
        offset: wholeEnd + 1,
      },)
      : wholeEnd;
    if ((value[wholeEnd] === '.') && (amountEnd === (wholeEnd
      + 1)))
      return 0;
    /**
     Unit suffix, with milliseconds taking precedence over minutes.
     */
    const unit = value.startsWith(
      'ms',
      amountEnd,
    ) ? 'ms' : value[amountEnd];
    if ((unit !== 'ms') && (unit !== 's')
      && (unit !== 'm')
      && (unit !== 'h')
      && (unit !== 'd'))
      return 0;
    scan.total += Number(value.slice(
      scan.offset,
      amountEnd,
    ),) * RESET_UNITS[unit];
    scan.offset = amountEnd + unit.length;
  }
  return Number.isFinite(scan.total,) ? scan.total : 0;
}

/**
 Longest delay a refusal body may set.

 Neuralwatt's rate-limit guide, in "The window is full" under "Uncached TPM Limits", gives the
 `tpm_uncached` refusal's `retry_strategy` as `"suggested_initial_delay_s": 2,` followed by
 `"max_delay_s": 60,`, read 2026-11-30, and no other example body in the guide names a larger
 value (`"max_delay_s": 30,` in the concurrency case, 60 in the 503 case). So a longer
 suggestion is a wrong or hostile number rather than a hint, and holding a member past that would
 hide one that had recovered.
 https://docs.neuralwatt.com/guides/rate-limits#:~:text=%22max_delay_s%22%3A%2060
 */
const BODY_DELAY_CAP_MS = 60_000;

/**
 How long the pool holds a member whose request failed without the failure naming a time.

 Two failures end this way and name no time of their own: a request that never reached the member,
 and a member that answered a server error before any output. The pool sets the hold itself, so the
 next request does not hand the failing member the next attempt.

 A minute, measured on 2026-11-30 over the three rounds that ended on one member's 500
 (`doc/troubleshooting/pi-virtual-writer-a-members-server-error-before-output-ended-three-rounds.md`):
 after a 500 the very next request came back to the same member within 3.41 s, 3.58 s and 4.71 s in
 the three sessions, and the requests after those repeated it on Pi's own backoff, whose measured gaps
 in the same sessions reach 62 and 64 s. A minute covers the whole of that ladder, so no retry of one
 failing request re-asks the member that failed it, while the other members are asked first as soon as
 the next request arrives. It also outlasts the transport's own ten-second connect limit, which the
 live failure of 2026-11-26 reports as `timeout: 10000ms`, and it is the longest delay a refusal body
 may name ({@link BODY_DELAY_CAP_MS}), so a hold this pool sets never outlives one a provider could
 set. The hold is not a demotion: after it the member is asked again, and while every member is held
 the pool asks them anyway rather than refusing a request none of them answered.
 */
export const FAILED_REQUEST_HOLD_MS: number = BODY_DELAY_CAP_MS;

/**
 Delay a refusal asks for in its own body.

 NeuralWatt's recorded overage refusal carries `retry_strategy.suggested_initial_delay_s`
 (`OVERAGE_REFUSAL` in the quota suite, copied from the capture), and the provider's guide asks
 clients to honour it: "The error-specific `retry_strategy` provides additional guidance"
 (https://docs.neuralwatt.com/guides/rate-limits.md, "Retry advice"). The plugin prefers this
 provider-given number over its own documented-wording guess.

 @param message - terminal rate-limit result, whose text usually carries the JSON body

 @param now - time refusal arrived

 @returns retry time, or zero when the body names no usable delay
 */
function bodyDelay({
  message,
  now,
}: {
  readonly message: FailureEvidence;
  readonly now: number;
},): number {
  /**
   Logger naming this function, so an unreadable body is attributable.
   */
  const rl = tagged({
    tag: bodyDelay.name,
    l,
  },);
  /**
   Refusal text as the adapter reported it.
   */
  const text = message.errorMessage ?? '';
  if (!text.includes('{',))
    return 0;
  /**
   Start of the JSON body a refusal carries.
   */
  const bodyStart = text.indexOf('{',);
  try {
    /**
     Parsed body the refusal carried.
     */
    const body: unknown = JSON.parse(text.slice(bodyStart,),);
    /**
     Provider's retry guidance for this refusal.
     */
    const strategy = field({
      value: body,
      key: 'retry_strategy',
    },);
    /**
     Delay that guidance names, in seconds.
     */
    const seconds = finiteNumber(field({
      value: strategy,
      key: 'suggested_initial_delay_s',
    },),);
    return (Number.isFinite(seconds,) && (seconds > 0))
      ? now + Math.min(
        seconds * SECOND_MS,
        BODY_DELAY_CAP_MS,
      )
      : 0;
  } catch (error) {
    // A truncated or non-JSON body names no delay; only the error class is logged, because the
    // refusal text may carry provider or credential detail.
    rl.debug(`Refusal body unreadable: ${describeCaught(error,)}`,);
    return 0;
  }
}

/**
 Use the response's published timing when Pi exposes it.

 @param provider - provider whose quota contract applies

 @param headers - case-insensitive response headers, scoped to this attempt

 @param now - time response arrived

 @param status - HTTP status, so Retry-After is interpreted only on a refusal

 @returns latest reset time named by a depleted limit, or zero

 @example
 ```ts
 headerReset({ provider: 'synthetic', headers: new Headers({ 'Retry-After': '1' }), now: 0, status: 429 });
 ```
 */
export function headerReset({
  provider,
  headers,
  now,
  status,
}: {
  provider: string;
  headers: Headers;
  now: number;
  status: number;
},): number {
  /**
   Explicit retry hint, read from any refused HTTP request: a 429 and a 503 or Cloudflare origin
   failure alike name when the request may return.
   */
  const retryAfter = status >= HTTP_REFUSAL_START ? headers.get('retry-after',) ?? '' : '';
  /**
   Retry-After converted to an absolute timestamp.
   */
  const retryReset = (retryAfter.length > 0) && (digitsEnd({
    value: retryAfter,
    offset: 0,
  },) === retryAfter.length)
    ? now + (Number(retryAfter,)
      * SECOND_MS)
    : resetTime(retryAfter,);
  /**
   Retry timestamp constrained to representable dates.
   */
  const validRetry = Number.isFinite(new Date(retryReset,).getTime(),) ? retryReset : 0;
  if (provider !== 'openai')
    return validRetry;
  /**
   Usage evidence for the request-count window.
   */
  const requests = headers.get('x-ratelimit-remaining-requests',) === '0'
    ? now + resetDuration(headers.get('x-ratelimit-reset-requests',) ?? '',)
    : 0;
  /**
   Reset for the token-count window, when depleted.
   */
  const tokens = headers.get('x-ratelimit-remaining-tokens',) === '0'
    ? now + resetDuration(headers.get('x-ratelimit-reset-tokens',) ?? '',)
    : 0;
  /**
   Latest deadline among depleted windows, before validating its date range.
   */
  const reset = Math.max(
    validRetry,
    requests,
    tokens,
  );
  return Number.isFinite(new Date(reset,).getTime(),) ? reset : validRetry;
}

/**
 Retry time a refusal gives, preferring the provider's own number over a documented wording guess.

 The body's `retry_strategy.suggested_initial_delay_s` comes first, because the provider stated it for
 this refusal; Qwen's documented request-rate pause applies only when no body names a delay.

 @param provider - provider that refused

 @param message - terminal rate-limit result

 @param now - time refusal arrived

 @returns retry time, or zero when neither source applies

 @example
 ```ts
 refusalReset({ provider: 'qwen-token-plan-individual', message: { stopReason: 'error' }, now: 0 }); // 0
 ```
 */
export function refusalReset({
  provider,
  message,
  now,
}: {
  readonly provider: string;
  readonly message: FailureEvidence;
  readonly now: number;
},): number {
  /**
   Delay the refusal body itself names, which outranks any published wording.
   */
  const fromBody = bodyDelay({
    message,
    now,
  },);
  if (fromBody > now)
    return fromBody;
  return (provider === 'qwen-token-plan-individual')
    && foldProviderText(message.errorMessage ?? '',)
      .includes('requests rate limit exceeded',)
    ? now + QWEN_REQUEST_RATE_WAIT_MS
    : 0;
}

//endregion Response header evidence
