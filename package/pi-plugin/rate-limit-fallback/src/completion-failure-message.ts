/**
 What a member's completion answer becomes after output, and the account a request no member completed.
 @module
 */

import { withoutRetryWording, } from './policy-stop-message.ts';

//region One member's answer after it had begun

/**
 The wording Pi's own retry classifier reads as a transient failure.

 `stream was interrupted` is one of `RETRYABLE_PROVIDER_ERROR_PATTERN`'s own phrases
 (`@earendil-works/pi-ai` dist/utils/retry.js), and it is what the recorded answer was: a stream that
 broke after its member had written part of an answer. A control in
 `src/member-completion-failure.unit.test.ts` holds this paragraph to Pi's installed classifier rather
 than to a copy of that list.

 The member's own sentence carries no retry wording of its own
 (`"Completion request failed. Please try again."` matches no phrase of Pi's list, which is why Pi
 ended the three rounds of 2026-11-30 instead of repeating them), so this paragraph is what keeps the
 turn alive.
 */
const INTERRUPTED_WORDING = 'its stream was interrupted';

/**
 Say a member failed after its answer had begun, in a wording Pi's own retry repeats.

 Pi's retry is the only recovery Pi offers for part of an answer that already reached the caller: it
 appends a context edit that leaves the attempt out of the model projection
 (`@earendil-works/pi-coding-agent` dist/core/agent-session.js, `prepareRetry` calling
 `_omitRecoveryAttempt`), waits its own backoff and asks the request again. The pool holds the member
 that failed, so that repeated request starts at the member after it.

 @param memberLabel - physical provider and model that could not complete the request

 @param answer - the member's own sentence, kept so a person reads what it said

 @returns terminal failure text Pi's installed classifier reads as retryable

 @example
 ```ts
 completionFailureAfterOutput({ memberLabel: 'synthetic/model', answer: 'connection lost' });
 ```
 */
export function completionFailureAfterOutput({
  memberLabel,
  answer,
}: {
  readonly memberLabel: string;
  readonly answer: string;
},): string {
  return `${memberLabel} could not complete this request after its answer had begun: ${INTERRUPTED_WORDING}. `
    + `Pi's own retry asks the request again with this attempt left out of the transcript, and the pool holds ${memberLabel}, so the next attempt is asked of another member. `
    + `The member answered: ${withoutRetryWording(answer,)}`;
}

//endregion One member's answer after it had begun

//region A request no member completed

/**
 One member's answer, as the pool records it while a request tries its members.
 */
export type FailureAnswer = Readonly<{
  /**
   Exact provider and model the answer came from.
   */
  label: string;
  /**
   The member's own text, as the adapter reported it.
   */
  answer: string;
  /**
   Whether this answer is the completion failure of "One member's answer after it had begun".
   */
  completionFailure: boolean;
}>;

/**
 Say a request ended because every member that could be asked said it could not complete it.

 This failure replaces neither a policy stop nor a refusal for size, which Pi answers better, and it
 stands in for the last answer only when one member answered with the completion failure: the member's
 own sentence matches no phrase of Pi's retry classifier, so handing it up unchanged ends the run with
 nothing a reader can act on. Here every member's own answer stands in the one failure, so a person
 reads which members were asked and what each said.

 The wording carries no retry trigger: every member that could hold the request has just said it could
 not complete it, so Pi's retry would ask the same members again.

 @param poolId - selected pool, so the failure names the selection the caller made

 @param answers - each asked member's answer, in the order the pool asked them

 @returns terminal failure text naming every member and what it answered

 @example
 ```ts
 noMemberCompletedMessage({ poolId: 'writer-pool', answers });
 ```
 */
export function noMemberCompletedMessage({
  poolId,
  answers,
}: {
  readonly poolId: string;
  readonly answers: readonly FailureAnswer[];
},): string {
  /**
   One member's answer, as a reader follows the list.
   */
  const said = answers.map(function oneMember(entry,) {
    return `${entry.label} answered ${withoutRetryWording(entry.answer,)}`;
  },);
  return `No ${poolId} member completed this request: ${said.join('; ',)}. `
    + 'Every member that could hold it was asked, so this request ends here; asking it again would ask the same members.';
}

//endregion A request no member completed
