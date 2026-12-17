/**
 The decision for a member that could not complete the request: move the same transcript on before
 any output, and end the request at that member in a wording Pi's own retry repeats once part of an
 answer had reached the caller. @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  completionFailureAfterOutput,
} from './completion-failure-message.ts';
import {
  type AttemptDecision,
  MOVES_ON,
} from './attempt-decision.ts';
import {
  noteFailedRequest,
  type MemberCapacity,
} from './member-capacity.ts';
import { failureDecisionLogger, } from './member-failure-decision-logger.ts';
import type {
  PoolObservations,
  TerminalError,
} from './pool-observations.ts';
import { FAILED_REQUEST_HOLD_MS, } from './rate-limit-evidence.ts';

//region A member that could not complete the request

/**
 Facts of a failure in which a member says it could not complete this request, in either wording the
 pool reads: the record's completion sentence, and the member's own backend failing.
 */
type UncompletedFacts = Readonly<{
  /**
   Terminal event the member's stream produced.
   */
  event: TerminalError;
  /**
   Exact provider and model the failure came from, as the pool and Pi name it.
   */
  label: string;
  /**
   Whether a content event from this attempt already reached the caller, or the terminal message
   already carries content.
   */
  afterOutput: boolean;
  /**
   State shared by this member's requests, written when the failure holds it.
   */
  capacity: MemberCapacity;
  /**
   What this request has recorded so far, written here.
   */
  observations: PoolObservations;
  /**
   Selected pool, so a logged decision names the selection the caller made.
   */
  poolId: string;
  /**
   What the member said, as the log line names it.
   */
  said: string;
}>;

/**
 Answer a member that could not complete this request: move the same transcript on before any output,
 and end the request at that member in a wording Pi's own retry repeats once part of an answer had
 reached the caller.

The member's serving failed for this request, and only what it had already written decides what the pool
may do about it. Before any output another member may answer the same transcript, exactly as after a
server error, and the failing member is held so a repeated request does not start at it. After output a
second member's events would leave the part-written answer in the transcript beside them, because Pi
pushes one assistant message per stream `start` and replaces it on every content event after that; Pi's
own retry is then the one recovery that leaves the attempt out of the next request (`prepareRetry`
calling `_omitRecoveryAttempt` in `@earendil-works/pi-coding-agent` dist/core/agent-session.js), so the
failure is worded for that retry and the hold makes the repeated request start at another member.

 @param event - terminal event the member's stream produced

 @param label - exact provider and model the failure came from

 @param afterOutput - whether the caller already holds part of an answer, or the terminal message does

 @param capacity - state shared by this member's requests, written here as the hold

 @param observations - what this request has recorded so far, written here

 @param poolId - selected pool, so a logged decision names the selection the caller made

 @param said - what the member said, as the log line names it

 @returns the event that ends the request here, or {@link MOVES_ON}

 @example
 ```ts
 const decision = await couldNotComplete({ event, label, afterOutput, capacity, observations, poolId, said: 'could not complete the request' });
 ```
 */
export function couldNotComplete({
  event,
  label,
  afterOutput,
  capacity,
  observations,
  poolId,
  said,
}: UncompletedFacts,): AttemptDecision {
  /**
   Tagged logger that names the member and the decision.
   */
  const rl = tagged({
    tag: couldNotComplete.name,
    l: failureDecisionLogger,
  },);
  noteFailedRequest({
    capacity,
    now: Date.now(),
  },);
  if (!afterOutput) {
    // Nothing reached the caller, so another member may answer the same transcript, exactly as after a
    // server error.
    observations.completionFailures
      .push({
        label,
        answer: event.error
          .errorMessage
          ?? '',
        completionFailure: true,
      },);
    rl.warn(`${poolId}: ${label} ${said} before any output; holding it ${FAILED_REQUEST_HOLD_MS} ms and trying the next member`,);
    observations.lastRefusal = event;
    return MOVES_ON;
  }
  rl.warn(`${poolId}: ${label} ${said} after its answer had begun; holding it ${FAILED_REQUEST_HOLD_MS} ms and leaving the retry to Pi`,);
  return {
    ...event,
    error: {
      ...event.error,
      errorMessage: completionFailureAfterOutput({
        memberLabel: label,
        answer: event.error
          .errorMessage
          ?? '',
      },),
    },
  };
}

//endregion A member that could not complete the request
