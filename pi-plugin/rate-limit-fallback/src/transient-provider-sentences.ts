/**
 The sentences a member answers with when its own serving fails, and how much of an answer each must be.
 @module
 */

import { foldProviderText, } from './provider-wire-text.ts';

//region How much of an answer a sentence must be

/**
 How much of a member's answer a sentence has to be before the pool reads it.

 `anywhere in the answer` is how a sentence is read when no ordinary answer carries it: a wording that
 long, with no status in it, is the member's declaration about its own serving wherever it sits, and a
 gateway may relay it behind a word of its own.

 `the whole answer` is how a sentence is read when the work a run is given can quote it: this
 repository's own records hold one of these sentences word for word
 (`doc/handover/cli-git-rust-implementation.md`,
 `doc/troubleshooting/pi-virtual-writer-a-members-completion-failure-ended-five-rounds.md`), so an
 answer about that work may carry it inside a longer text. Such a text is the member's answer to this
 request, not the member's declaration about its serving, and only an answer that is the sentence is
 read as that declaration.
 */
export type SentenceReading = 'anywhere in the answer' | 'the whole answer';

/**
 One provider sentence, with the record a reader checks it against.
 */
export type TransientProviderSentence = {
  /**
   The sentence in the case an answer is folded to before it is read.
   */
  readonly wording: string;
  /**
   How much of an answer must be the sentence.
   */
  readonly reading: SentenceReading;
  /**
   The day a run on this machine first recorded it in a summary kept here, `YYYY-MM-DD`.
   */
  readonly firstSeen: string;
  /**
   Where its capture is written down, in this package's `doc/captures.md`.
   */
  readonly capture: string;
};

//endregion How much of an answer a sentence must be

//region The sentences

/**
 `"Completion request failed. Please try again."` without the marks the `openai` SDK prints around a
 body whose `error` is a bare JSON string.

 Recorded on 2026-11-30 by five runs, every one from
 `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`, and read anywhere in the answer: the sentence
 names the request's failure and no status, so a gateway that relayed it inside a sentence of its own
 is still a member that could not complete the request.
 */
export const COMPLETION_FAILURE_SENTENCE: TransientProviderSentence = {
  wording: 'completion request failed. please try again.',
  reading: 'anywhere in the answer',
  firstSeen: '2026-11-30',
  capture: '`doc/captures.md`, "A member\'s completion failure, quoted form"',
};

/**
 `"Error from inference backend: ..."` without the marks the SDK prints around a bare string body.

 Recorded on 2026-12-03 by two runs from the same member, and read anywhere in the answer for the
 reason the completion failure is: the prefix is the provider's own declaration that its serving
 failed, and what follows it is the provider's detail.
 */
export const BACKEND_FAILURE_SENTENCE: TransientProviderSentence = {
  wording: 'error from inference backend:',
  reading: 'anywhere in the answer',
  firstSeen: '2026-12-03',
  capture: '`doc/captures.md`, "A member\'s own backend failure, quoted form"',
};

/**
 `The model did not begin responding in time. Please retry.`, as two runs recorded it.

 Recorded on 2026-12-04 by two runs that ended within a second of each other, each with `endReason`
 `model-error`, `retries` 0 and `modelErrorAttempts` 1, and read as the whole answer: the sentence is
 a provider's stock one, this repository's own records now hold it word for word, and a member asked
 to read those records may quote it. An answer that merely contains it is that answer.
 */
export const NO_RESPONSE_IN_TIME_SENTENCE: TransientProviderSentence = {
  wording: 'the model did not begin responding in time. please retry.',
  reading: 'the whole answer',
  firstSeen: '2026-12-04',
  capture: '`doc/captures.md`, "A member\'s answer that it did not begin responding in time, quoted form"',
};

/**
 Every sentence the pool reads, once each, so a reader sees the whole list in one place.
 */
export const TRANSIENT_PROVIDER_SENTENCES: readonly TransientProviderSentence[] = [
  COMPLETION_FAILURE_SENTENCE,
  BACKEND_FAILURE_SENTENCE,
  NO_RESPONSE_IN_TIME_SENTENCE,
];

//endregion The sentences

//region Reading one answer

/**
 Strip the one pair of quotation marks the `openai` SDK prints around a body whose `error` was a bare
 JSON string (`openai` 7.59.0 `core/error.mjs`, `makeMessage`).

 The pool reads the sentence the same way whether the adapter reported it with those marks or without
 them, because the marks are the SDK's formatting and no part of what the member said.

 @param value - an answer, already case-folded and trimmed

 @returns the answer without one wrapping pair of marks, when it had one
 */
function withoutWrappingQuotes(value: string,): string {
  if ((value.length < 2)
    || (!value.startsWith('"',))
    || (!value.endsWith('"',)))
    return value;
  return value.slice(
    1,
    -1,
  );
}

/**
 Whether a member's answer is this sentence, read the way the sentence's own entry says.

 @param text - the answer, as the adapter reported it, which may be empty

 @param sentence - the sentence to read that answer for

 @returns whether the answer is the sentence

 @example
 ```ts
 answersWithSentence({ text: 'The model did not begin responding in time. Please retry.', sentence: NO_RESPONSE_IN_TIME_SENTENCE }); // true
 ```
 */
export function answersWithSentence({
  text,
  sentence,
}: {
  readonly text: string;
  readonly sentence: TransientProviderSentence;
},): boolean {
  /**
   Case-folded answer, in the case every entry's wording is written in.
   */
  const folded = foldProviderText(text,);
  if (sentence.reading === 'anywhere in the answer')
    return folded.includes(sentence.wording,);
  return withoutWrappingQuotes(folded.trim(),) === sentence.wording;
}

//endregion Reading one answer
