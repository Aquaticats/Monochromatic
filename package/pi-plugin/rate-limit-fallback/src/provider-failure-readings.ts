/**
 Readings of one member's terminal refusal: whether it is transient, unreachable, a size refusal, a
 policy stop, or one of the serving failures a member answers with. @module
 */

import {
  type AssistantMessage,
  isContextOverflow,
} from '@earendil-works/pi-ai';
import {
  answersWithSentence,
  BACKEND_FAILURE_SENTENCE,
  COMPLETION_FAILURE_SENTENCE,
  NO_RESPONSE_IN_TIME_SENTENCE,
} from './transient-provider-sentences.ts';
import {
  foldProviderText,
  HTTP_RATE_LIMIT_STATUS,
  isTransientStatus,
  leadingStatus,
  NO_TRANSPORT_CODE,
  transportFailureCode,
} from './provider-wire-text.ts';

//region Provider error readings

/**
 Failure fields used for evidence decisions, independent of mutability of the original Pi message.
 */
export type FailureEvidence = Pick<Readonly<AssistantMessage>, 'errorMessage' | 'stopReason'>;

/**
 First HTTP status that refuses a request, where a `Retry-After` header applies.
 */
export const HTTP_REFUSAL_START = 400;

/**
 Distinguishes OpenAI's policy stop from a 429 that only mentions risk.
 */
const OPENAI_POLICY_OPENING = 'this content was flagged for possible ';

/**
 Stable part of a provider's content block by label, independent of the label it names.
 */
const BLOCKED_BY_LABEL_WORDING = 'blocked by label';

/**
 Opening of the block sentence a provider answers with before any output, such as OpenRouter's
 2027-01-01 refusal `Response content blocked by label 'Jailbreak'. Request ID: …`.

 Anchored at the start so a refusal that merely quotes such words is no policy stop.
 */
const BLOCKED_BY_LABEL_OPENING = `response content ${BLOCKED_BY_LABEL_WORDING}`;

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
 Whether the failure text carries OpenAI's stock sentence anywhere, as a quoting refusal does.

 @param message - failed provider message

 @returns whether the folded text contains OpenAI's stock opening

 @example
 ```ts
 hasOpenAiPolicyOpeningAnywhere({ stopReason: 'error', errorMessage: 'HTTP 429: This content was flagged for possible cybersecurity risk' }); // true
 ```
 */
export function hasOpenAiPolicyOpeningAnywhere(message: FailureEvidence,): boolean {
  return (message.stopReason === 'error')
    && foldProviderText(message.errorMessage ?? '',)
      .includes(OPENAI_POLICY_OPENING,);
}

/**
 Whether the failure opens with a provider's block wording `blocked by label`, whatever the label.

 Anchored at the start, so a refusal that only quotes such words is no block.

 @param message - failed provider message

 @returns whether the folded text starts with the block sentence

 @example
 ```ts
 hasBlockedByLabelOpening({ stopReason: 'error', errorMessage: "Response content blocked by label 'Jailbreak'." }); // true
 ```
 */
export function hasBlockedByLabelOpening(message: FailureEvidence,): boolean {
  return (message.stopReason === 'error')
    && foldProviderText(message.errorMessage ?? '',)
      .startsWith(BLOCKED_BY_LABEL_OPENING,);
}

/**
 The label a provider's block-by-label message names, or the bare wording when it names none.

 Hand-written fallback: no capture carries a block message without a quoted label; that case logs
 the stable wording alone rather than the message, which can carry a request id.

 @param message - failed provider message that opened with `blocked by label`

 @returns the label alone, never the rest of the message

 @example
 ```ts
 blockedByLabelOf({ stopReason: 'error', errorMessage: "Response content blocked by label 'Jailbreak'. Request ID: …" }); // 'Jailbreak'
 ```
 */
export function blockedByLabelOf(message: FailureEvidence,): string {
  /**
   Original message, whose prefix may carry any case of the block wording.
   */
  const text = message.errorMessage ?? '';
  /**
   Text after the block wording, whose offset in the folded text equals its offset here.
   */
  const after = text.slice(
    foldProviderText(text,)
      .indexOf(BLOCKED_BY_LABEL_WORDING,)
      + BLOCKED_BY_LABEL_WORDING.length,
  )
    .trimStart();
  /**
   Opening quote around the label, or empty when the message writes it bare.
   */
  const quote = after.charAt(0,);
  if ((quote === '\'') || (quote === '"')) {
    /**
     Offset of the closing quote, or -1 when the message ends inside the quote.
     */
    const close = after.indexOf(
      quote,
      1,
    );
    return close === (-1) ? after.slice(1,) : after.slice(
      1,
      close,
    );
  }
  /**
   Offset of the sentence's first period, or -1 when it has none.
   */
  const stop = after.indexOf('.',);
  return (stop === (-1) ? after : after.slice(
    0,
    stop,
  )).trim();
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
  if (hasBlockedByLabelOpening(message,))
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


//endregion Provider error readings
