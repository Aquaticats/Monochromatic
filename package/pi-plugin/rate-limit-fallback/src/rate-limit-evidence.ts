/**
 Turn provider quota facts into bounded retry windows, not estimates of free slots.
 @module
 */

import {
  type AssistantMessage,
  isContextOverflow,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { describeCaught, } from './error-class-name.ts';
import {
  answersWithSentence,
  BACKEND_FAILURE_SENTENCE,
  COMPLETION_FAILURE_SENTENCE,
  NO_RESPONSE_IN_TIME_SENTENCE,
} from './transient-provider-sentences.ts';
import {
  digitsEnd,
  foldProviderText,
  HTTP_RATE_LIMIT_STATUS,
  isTransientStatus,
  leadingStatus,
  NO_TRANSPORT_CODE,
  transportFailureCode,
} from './provider-wire-text.ts';

//region Provider error and timestamp formats

/**
 Failure fields used for evidence decisions, independent of mutability of the original Pi message.
 */
type FailureEvidence = Pick<Readonly<AssistantMessage>, 'errorMessage' | 'stopReason'>;

/**
 Logger for refusal-body parsing, which never logs refusal text or credentials.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Milliseconds per second, for HTTP and header timestamps and for the wait a person reads.
 */
export const SECOND_MS = 1_000;

/**
 First HTTP status that refuses a request, where a `Retry-After` header applies.
 */
const HTTP_REFUSAL_START = 400;

/**
 Alibaba Cloud's suggested pause for a request-rate error, not a quota cap.

 The Token Plan FAQ's section "Rate limiting and concurrency" holds an error table whose row for
 `429 Requests rate limit exceeded` gives "Requests are too concentrated in a short period" as
 the cause and, read 2026-11-30,
 "Wait about 1 minute before retrying and reduce the request frequency" as the handling.
 https://www.alibabacloud.com/help/en/model-studio/token-plan-faq#:~:text=Wait%20about%201%20minute%20before%20retrying%20and%20reduce%20the%20request%20frequency
 */
const QWEN_REQUEST_RATE_WAIT_MS = 60_000;

/**
 Distinguishes OpenAI's policy stop from a 429 that only mentions risk.
 */
const OPENAI_POLICY_OPENING = 'this content was flagged for possible ';

/**
 Refusal wordings that state a request outgrew the context window, in the form a member on this
 machine answered with and that Pi's own overflow list does not read.

 Capture: `400 "Context limit exceeded"`, 28 characters, recorded in `doc/captures.md` under
 "Synthetic's size refusal, quoted form", from four runs that ended on it on 2026-11-29. The quoted
 shape is the `openai` SDK's `APIError.makeMessage` printing a body whose `error` field is a JSON
 string (`openai` `core/error.mjs`), not Pi's own formatting.

 `@earendil-works/pi-ai` 1.7.0 `dist/utils/overflow.js` reads `context window exceeded`,
 `context_length_exceeded`, `too many tokens` and `token limit exceeded`, and none of them matches
 this text, which is why the pool reads it here as well as through Pi's list.
 */
const SIZE_REFUSAL_WORDINGS = ['context limit exceeded',] as const;

/**
 Policy labels that accept a single space, underscore, or hyphen as the separator.

 Stand-ins with no producer: neither an installed adapter nor any recorded provider message on this
 machine emits them. They stay as a conservative name for a content-stop refusal; the move on before
 output is gated on OpenAI's opening alone.
 */
const POLICY_LABELS = [
  'content filter',
  'safety policy',
  'safety violation',
  'policy violation',
] as const;

/**
 Whether the failure is a refusal the pool may hand to the next member because the provider is
 temporarily unable to serve it: HTTP 500, 502, 503 or 504, or one of Cloudflare's origin statuses
 520 to 526.

 502 and 504 are gateway failures and 500 is the plain internal server error: each says the provider
 could not serve this request, and Pi's own retry repeats every one of them at the same member
 (`@earendil-works/pi-ai` dist/utils/retry.js:46, the status list `429|500|502|503|504|520|524|525`).
 The owner's decision of 2026-11-19 covers 503 and Cloudflare's statuses; the decision of 2026-11-30
 covers a member's server error, which a retry elsewhere can clear. A status a provider documents as
 the request's own fault, such as a 400, a 401, a 403 or a 413, is never one of these.

 The status comes from Pi's adapter when it exposed one, and otherwise from the status the refusal's
 own text opens with, exactly as a 429's does.

 @param message - terminal assistant result, which never represents a successful reply here

 @param status - actual HTTP status when Pi's adapter exposed it

 @returns whether dispatch may try the next member

 @example
 ```ts
 isTransientRefusal({ message: { stopReason: 'error', errorMessage: '523: <html>' } }); // true
 ```
 */
export function isTransientRefusal({
  message,
  status,
}: {
  readonly message: FailureEvidence;
  readonly status?: number;
},): boolean {
  if (message.stopReason !== 'error')
    return false;
  /**
   Status the adapter exposed, or the one the refusal text opens with.
   */
  const refusalStatus = status ?? leadingStatus(message.errorMessage ?? '',);
  return (refusalStatus !== 0) && isTransientStatus(refusalStatus,);
}

/**
 Whether the failure is a member whose request never reached it, and which code says so.

 A connect timeout, a refused or reset connection and a name that does not resolve all stop a request
 before the member produced a response, so none of them carries an HTTP status. A member that did
 answer carries one, in the response Pi's adapter exposed or in the status its refusal text opens
 with, and its own status decides what that refusal is: a code its body happens to name is not a
 member that could not be reached.

 @param message - terminal assistant result, which never represents a successful reply here

 @param status - actual HTTP status when Pi's adapter exposed it

 @returns the transport code the failure names, or {@link NO_TRANSPORT_CODE} when it names none

 @example
 ```ts
 unreachableCode({ message: { stopReason: 'error', errorMessage: 'Connection error.: read ECONNRESET' } }); // 'ECONNRESET'
 ```
 */
export function unreachableCode({
  message,
  status,
}: {
  readonly message: FailureEvidence;
  readonly status?: number;
},): string {
  if (message.stopReason !== 'error')
    return NO_TRANSPORT_CODE;
  // A refusal the member answered with is the member's answer, whatever its body names.
  if ((status !== undefined) && (status >= HTTP_REFUSAL_START))
    return NO_TRANSPORT_CODE;
  /**
   Refusal text as the adapter reported it.
   */
  const text = message.errorMessage ?? '';
  if (leadingStatus(text,) !== 0)
    return NO_TRANSPORT_CODE;
  return transportFailureCode(text,);
}

/**
 Whether the failure states that the request outgrew the context window the member holds it in.

 Two readings, either of which is enough, because both describe the same event: the one Pi itself
 acts on, and the one a member on this machine answered with and Pi's list misses. Delegating the
 first to `isContextOverflow` keeps the pool and Pi's own recovery agreeing on every wording Pi
 learns, without this package keeping a second copy of that list (`@earendil-works/pi-ai`
 dist/utils/overflow.js).

 A wording in neither reading is not a size refusal here: the request ends at that member and its
 refusal goes up unchanged, where Pi still reads it with the same list. `README.md`, "Order and
 refusal policy" states that, and `doc/captures.md` records how a new wording is added once a capture
 exists.

 @param message - terminal assistant result, which never represents a successful reply here

 @returns whether dispatch may ask the next member instead of ending the request at this one

 @example
 ```ts
 isSizeRefusal({ message: { stopReason: 'error', errorMessage: '400 "Context limit exceeded"' } }); // true
 ```
 */
export function isSizeRefusal({ message, }: { readonly message: AssistantMessage; },): boolean {
  if (message.stopReason !== 'error')
    return false;
  if (isContextOverflow(message,))
    return true;
  /**
   Case-folded refusal text, so a member that capitalizes it differently still reads.
   */
  const text = foldProviderText(message.errorMessage ?? '',);
  return SIZE_REFUSAL_WORDINGS.some(function statesSize(wording,) {
    return text.includes(wording,);
  },);
}

/**
 Whether a member answered that it could not complete the request, without saying why.

 The sentence is one a member answers with when its own serving fails, so it lives with the other such
 sentences in `transient-provider-sentences.ts`, with the day a run here first recorded it and the
 capture it is quoted from. It is read anywhere in the answer, because no ordinary answer carries a
 sentence that long with no status in it.

 Capture: `"Completion request failed. Please try again."`, 46 characters, from five runs that ended on
 it on 2026-11-30, every one from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`. The two
 quotation marks are the `openai` SDK's: a body whose `error` is a bare JSON string is stringified by
 `APIError.makeMessage`, and the failed response carried no status for it to print in front (`openai`
 7.59.0 `core/error.mjs`; the frame is thrown by `core/streaming.mjs`). Pi keeps that message and
 reads no status in it, so a member that answers this way is one Pi cannot decide about: none of
 `RETRYABLE_PROVIDER_ERROR_PATTERN`'s phrases is in it (`@earendil-works/pi-ai` dist/utils/retry.js),
 which is why Pi ended those rounds instead of repeating them.

 Read after every refusal above, so a status the member stated outranks the sentence: a 500 whose body
 quotes it is a server error, a 429 is a rate limit, and a refusal for size is still a refusal for
 size. Folded, so a member that capitalizes it differently still reads.

 A wording in no entry of that list, and in none of the readings above, is not one of these: the
 request ends at the member that answered it, and `doc/captures.md` says how a sentence is added once a
 capture exists.

 @param message - terminal assistant result, which never represents a successful reply here

 @returns whether the pool may hand the request to the next member

 @example
 ```ts
 isCompletionFailure({ stopReason: 'error', errorMessage: '"Completion request failed. Please try again."' }); // true
 ```
 */
export function isCompletionFailure({ message, }: { readonly message: FailureEvidence; },): boolean {
  return (message.stopReason === 'error')
    && answersWithSentence({
      text: message.errorMessage ?? '',
      sentence: COMPLETION_FAILURE_SENTENCE,
    },);
}

/**
 Whether a member reported that its own inference backend failed, with no HTTP status in front.

 The wording, its day and its capture live in `transient-provider-sentences.ts` with the other
 sentences, and it is read anywhere in the answer for the reason the completion failure is.

 Capture: `"Error from inference backend: engine-core error: engine core reported fatal failure"`, 85
 characters, from two runs that ended on it on 2026-12-03. Both came from
 `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`, both after part of an answer had been written
 (38 and 328 output tokens), and neither carried a status in front of it.

 The words are the provider's own declaration that its inference backend failed, which is the member's
 serving rather than the request: the 500 of 2026-11-30 opens with the same prefix behind a status
 (`500 "Error from inference backend: 500 Internal server error"`, `doc/captures.md`, "A member's
 server error, quoted form"), and a message that opens with a status is read by that status, never by
 this wording.

 This is the member's own breakdown rather than the request's own fault: a provider documents a request
 fault with a status, so a 400, a 401, a 403, a 404, a 413 or a 422 is the member's answer about the
 request, a refused login is a 401, and a refusal for size names its status or Pi's own overflow
 wording. None of those arrives without a status, while a member whose serving failed says so in words
 that name its own backend.

 Read after every refusal above, so a status the member stated, or the adapter exposed, outranks the
 sentence.

 @param message - terminal assistant result, which never represents a successful reply here

 @param status - HTTP status Pi's adapter exposed, absent when it exposed none

 @returns whether the pool reads this failure as the member's own backend failing

 @example
 ```ts
 isBackendFailure({ message: { stopReason: 'error', errorMessage: '"Error from inference backend: engine-core error: engine core reported fatal failure"' } }); // true
 ```
 */
export function isBackendFailure({
  message,
  status,
}: {
  readonly message: FailureEvidence;
  readonly status?: number;
},): boolean {
  if (message.stopReason !== 'error')
    return false;
  // An answer the member refused this request with is its answer about the request, and the status it
  // refused with decides what that answer is. A status below {@link HTTP_REFUSAL_START} is the
  // response the answer came on, which every mid-stream failure carries.
  if ((status !== undefined) && (status >= HTTP_REFUSAL_START))
    return false;
  /**
   Case-folded failure text, so a member that capitalizes it differently still reads.
   */
  const text = foldProviderText(message.errorMessage ?? '',);
  if (leadingStatus(text,) !== 0)
    return false;
  return answersWithSentence({
    text: message.errorMessage ?? '',
    sentence: BACKEND_FAILURE_SENTENCE,
  },);
}

/**
 Whether a member answered that it did not begin responding in time.

 The sentence, its day and its capture live in `transient-provider-sentences.ts` with the other
 sentences, and it is read as the whole answer: the sentence is a provider's stock one, this
 repository's own records hold it word for word, and a member asked to read those records may quote it.
 An answer that carries it inside a longer text is that text, so it is the member's answer to this
 request and ends the request at that member.

 That reading is also what keeps a status out of it: an answer that opens with a 400 or a 429 is not
 this sentence, so a provider that documents the request's own fault still ends the request there, and
 the order below reads a 429 or a server error before this sentence even when the body quotes it.

 @param message - terminal assistant result, which never represents a successful reply here

 @returns whether the pool may hand the request to the next member

 @example
 ```ts
 isNoResponseInTimeFailure({ stopReason: 'error', errorMessage: 'The model did not begin responding in time. Please retry.' }); // true
 ```
 */
export function isNoResponseInTimeFailure({ message, }: { readonly message: FailureEvidence; },): boolean {
  return (message.stopReason === 'error')
    && answersWithSentence({
      text: message.errorMessage ?? '',
      sentence: NO_RESPONSE_IN_TIME_SENTENCE,
    },);
}

/**
 Whether the failure opens with OpenAI's own policy-stop sentence.

 Only this sentence moves a request on to the next member: another vendor's content stop, and a
 refusal that merely quotes the sentence, end the request at the member that produced them. The
 match is anchored because OpenAI's stock refusal begins with the sentence in both recorded captures
 (`policy-stop-fixture.ts`), while a 429 body or a quoting refusal carries it later in the text.

 @param message - failed provider message

 @returns whether the folded text starts with OpenAI's stock refusal

 @example
 ```ts
 hasOpenAiPolicyOpening({ stopReason: 'error', errorMessage: 'This content was flagged for possible risk' }); // true
 ```
 */
export function hasOpenAiPolicyOpening(message: FailureEvidence,): boolean {
  return (message.stopReason === 'error')
    && foldProviderText(message.errorMessage ?? '',)
      .startsWith(OPENAI_POLICY_OPENING,);
}

/**
 Match policy text without misreading a refusal that merely mentions a policy or risk.

 A 429 and a transient provider failure are refusals the pool hands to the next member, so neither
 may become a stop through wording inside a body: only OpenAI's opening outranks them.

 @param message - failed provider message

 @param rateLimited - whether the adapter text or response supplied a 429 status

 @param transient - whether the adapter text or response supplied a 503 or Cloudflare 52x status

 @returns whether Pi should see a non-retryable policy error

 @example
 ```ts
 isPolicyStop({ message: { stopReason: 'error', errorMessage: 'Possible risk' }, rateLimited: false, transient: false });
 ```
 */
export function isPolicyStop({
  message,
  rateLimited,
  transient,
}: {
  readonly message: FailureEvidence;
  readonly rateLimited: boolean;
  readonly transient: boolean;
},): boolean {
  if (message.stopReason !== 'error')
    return false;
  /**
   Case-folded text with original spacing for the OpenAI refusal wording.
   */
  const text = foldProviderText(message.errorMessage ?? '',);
  // The stock sentence still outranks an explicit HTTP 429 wherever it sits, so a 429 body that
  // quotes it is a non-retryable stop rather than a rate limit; only the move needs it at the start.
  if (text.includes(OPENAI_POLICY_OPENING,))
    return true;
  if (rateLimited || transient)
    return false;
  if (text.includes('possible risk',))
    return true;
  /**
   The other policy labels also accept a single underscore or hyphen separator.
   */
  const labels = text.replaceAll(
    '_',
    ' ',
  )
    .replaceAll(
    '-',
    ' ',
    );
  return POLICY_LABELS.some(function matchesPolicy(label,) {
    return labels.includes(label,);
  },);
}

/**
 Identify a terminal HTTP rate limit without treating text that merely mentions 429 as a status.

 @param message - terminal assistant result, which never represents a successful reply here

 @param status - actual HTTP status when Pi's adapter exposed it

 @returns whether dispatch may consider another provider

 @example
 ```ts
 isRateLimit({ message: { stopReason: 'error', errorMessage: '429: {"message":"Too many requests"}' } }); // true
 ```
 */
export function isRateLimit({
  message,
  status,
}: {
  readonly message: FailureEvidence;
  readonly status?: number;
},): boolean {
  return (message.stopReason === 'error')
    && ((status === HTTP_RATE_LIMIT_STATUS)
      || ((status === undefined) && (leadingStatus(message.errorMessage ?? '',) === HTTP_RATE_LIMIT_STATUS)));
}

/**
 Parse a reset from a provider-supplied date.

 @param value - candidate date

 @returns epoch milliseconds, or zero for unavailable evidence

 @example
 ```ts
 resetTime('1970-01-01T00:00:01Z'); // 1000
 ```
 */
export function resetTime(value: unknown,): number {
  if ((typeof value) !== 'string')
    return 0;
  /**
   Parsed epoch time before rejecting unavailable date strings.
   */
  const time = Date.parse(value,);
  return Number.isFinite(time,) ? time : 0;
}

/**
 Read finite numeric JSON without coercing absent or null values to zero.

 @param value - untrusted JSON value

 @returns finite number, or NaN if the value is not a finite number

 @example
 ```ts
 finiteNumber('7'); // NaN
 ```
 */
export function finiteNumber(value: unknown,): number {
  return ((typeof value) === 'number') && Number.isFinite(value,) ? value : Number.NaN;
}

/**
 Read one property without accepting primitive data as a record.

 @param value - untrusted JSON value

 @param key - property to inspect

 @returns field if present

 @example
 ```ts
 field({ value: { remaining: 0 }, key: 'remaining' }); // 0
 ```
 */
export function field({
  value,
  key,
}: {
  value: unknown;
  key: string
},): unknown {
  if (((typeof value) !== 'object') || (value === null)
    || (!(key in value)))
    return undefined;
  return Reflect.get(
    value,
    key,
  );
}

/**
 Parse Synthetic's overlapping quota windows. A snapshot can defer a request only when it
 both reports exhaustion and gives a time to check again.

 @param quota - parsed response or response-header body

 @returns latest reported retry time among exhausted windows

 @example
 ```ts
 syntheticReset({ planWeeklyLimit: { percentRemaining: 1 } }); // 0
 ```
 */
export function syntheticReset(quota: unknown,): number {
  /**
   Provider quota block for the paid subscription window.
   */
  const subscription = field({
    value: quota,
    key: 'subscription',
  },);
  /**
   Usage evidence for the request-count window.
   */
  const requests = finiteNumber(field({
    value: subscription,
    key: 'requests',
  },),);
  /**
   Published request allowance for the subscription window.
   */
  const limit = finiteNumber(field({
    value: subscription,
    key: 'limit',
  },),);
  /**
   Renewal time only when the subscription allowance is depleted.
   */
  const subscriptionReset = (limit > 0)
    && (requests >= limit)
    ? resetTime(field({
      value: subscription,
      key: 'renewsAt',
    },),)
    : 0;
  /**
   Weekly block under the current or previous Synthetic field name.
   */
  const weekly = field({
    value: quota,
    key: 'planWeeklyLimit',
  },)
    ?? field({
      value: quota,
      key: 'weeklyTokenLimit',
    },);
  /**
   Regeneration time only when weekly quota is depleted.
   */
  const weeklyReset = field({
    value: weekly,
    key: 'percentRemaining',
  },) === 0
    ? resetTime(field({
      value: weekly,
      key: 'nextRegenAt',
    },),)
    : 0;
  return Math.max(
    subscriptionReset,
    weeklyReset,
  );
}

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
