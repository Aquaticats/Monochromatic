/**
 What one member's terminal failure means for the request it was asked.
 @module
 */

import type {
  Api,
  AssistantMessage,
  Model,
  SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { refusalOf, } from './attempt-refusal.ts';
import {
  completionFailureAfterOutput,
} from './completion-failure-message.ts';
import {
  noteFailedRequest,
  noteRateLimit,
  noteSizeRefusal,
  noteSpentQuota,
  readAtRefusal,
  type MemberCapacity,
} from './member-capacity.ts';
import {
  noteSpentQuotaAnswer,
  type PoolObservations,
  type TerminalError,
} from './pool-observations.ts';
import { policyStopMessage, } from './policy-stop-message.ts';
import {
  NO_SERVER_ERROR_STATUS,
  NO_SPENT_QUOTA_STATUS,
  NO_TRANSPORT_CODE,
} from './provider-wire-text.ts';
import {
  hasOpenAiPolicyOpening,
  isBackendFailure,
  isCompletionFailure,
  isNoResponseInTimeFailure,
  isPolicyStop,
  isSizeRefusal,
  refusalReset,
  type ResponseEvidence,
  FAILED_REQUEST_HOLD_MS,
} from './rate-limit-evidence.ts';
import type { RoutingRegistry, } from './quota-endpoints.ts';

//region What one attempt does next

/**
 Logger for failure decisions. It names members, decisions and a policy stop's own text; it never logs
 credentials, quota bodies or any other raw provider message.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 The one decision that yields nothing: the member handed the request on with its own answer recorded.

 A sentinel rather than a nullish value, so absence stays out of this package's types (`AGENTS.md`
 rule `no-nullish-union`): the only other value a decision can be is the event the caller hands Pi.
 */
export const MOVES_ON: unique symbol = Symbol(
  'sentinel standing for a request handed to the following member',
);

/**
 What one member's terminal failure means: the event that ends the request here, or {@link MOVES_ON}.
 */
export type AttemptDecision = TerminalError | typeof MOVES_ON;

/**
 Fields one terminal failure is read through, apart from the response the adapter exposed.
 */
type DecisionFacts = Readonly<{
  /**
   Terminal event the member's stream produced.
   */
  event: TerminalError;
  /**
   Exact provider and model the failure came from, as the pool and Pi name it.
   */
  label: string;
  /**
   Provider that answered, which decides whether a policy stop may move the request on.
   */
  provider: string;
  /**
   Whether a content event from this attempt already reached the caller, or the terminal message
   already carries content.
   */
  afterOutput: boolean;
  /**
   Timing and status the member's response exposed.
   */
  evidence: ResponseEvidence;
  /**
   State shared by this member's requests, written when the failure holds it.
   */
  capacity: MemberCapacity;
  /**
   What this request has recorded so far, written here.
   */
  observations: PoolObservations;
  /**
   Input tokens this request is estimated to carry, which a size refusal is recorded against.
   */
  requestTokens: number;
  /**
   Registry that resolves this member's own quota credential.
   */
  registry: RoutingRegistry;
  /**
   Exact physical member that answered.
   */
  model: Model<Api>;
  /**
   Selected pool, so a logged decision names the selection the caller made.
   */
  poolId: string;
  /**
   Caller options, for the refusal-time quota read and for cancellation.
   */
  options?: SimpleStreamOptions;
}>;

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
function couldNotComplete({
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
    l,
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

/**
 Decide what one member's terminal failure means, and record what the request learns from it.

 The order is the policy the README states: a policy stop first, then a 429, then a transient provider
 status, then a request that never reached the member, then a refusal for the request's size, and last
 a member that answered it could not complete the request at all, in one of the sentences a member
 answers with when its own serving fails: the record's completion sentence, its own inference backend
 failing, and its answer that it did not begin responding in time. A decision that moves on writes the
 observations the request needs later: the member a request nobody completed names, the size a member
 refused, and the answer the pool hands up when nothing else could be tried.

 @param event - terminal event the member's stream produced

 @param label - exact provider and model the failure came from

 @param provider - provider that answered, which decides whether a policy stop may move on

 @param afterOutput - whether the caller already holds part of an answer, or the terminal message does

 @param evidence - timing and status the member's response exposed

 @param capacity - state shared by this member's requests, written when the failure holds it

 @param observations - what this request has recorded so far, written here

 @param requestTokens - input tokens this request is estimated to carry

 @param registry - registry that resolves this member's own quota credential

 @param model - exact physical member that answered

 @param poolId - selected pool, so a logged decision names the selection the caller made

 @param options - caller options, for the refusal-time quota read and for cancellation

 @returns the event that ends the request here, or {@link MOVES_ON}

 @example
 ```ts
 const decision = await failureDecision({ event, label, provider, afterOutput, evidence, capacity, observations, requestTokens, registry, model, poolId });
 if (typeof decision !== 'symbol') render(decision);
 ```
 */
export async function failureDecision({
  event,
  label,
  provider,
  afterOutput,
  evidence,
  capacity,
  observations,
  requestTokens,
  registry,
  model,
  poolId,
  options,
}: DecisionFacts,): Promise<AttemptDecision> {
  /**
   Tagged logger that names the member and the decision.
   */
  const rl = tagged({
    tag: failureDecision.name,
    l,
  },);
  /**
   Cancellation that applies to every attempt of this request.
   */
  const { signal, } = options ?? {};
  /**
   The member's own failure fields, which never represent a successful reply here.
   */
  const message: Pick<Readonly<AssistantMessage>, 'errorMessage' | 'stopReason'> = event.error;
  /**
   A 429 or a transient status takes precedence over generic policy labels, but not OpenAI's policy
   opening; a transport failure carries neither.
   */
  const refusal = refusalOf({
    message,
    ...(evidence.status === undefined ? {} : { status: evidence.status, }),
  },);
  if (isPolicyStop({
    message,
    rateLimited: refusal.rateLimited,
    transient: refusal.transient,
  },)) {
    /**
     Terminal record naming the member and keeping the advisory, with retry wording removed so Pi's
     own retry classifier does not restart this request.
     */
    const stopped: TerminalError = {
      ...event,
      error: {
        ...event.error,
        errorMessage: policyStopMessage({
          memberLabel: label,
          message: event.error
            .errorMessage
            ?? '',
        },),
      },
    };
    /**
     Items the terminal message carries; Pi saw no output while this is zero.
     */
    const terminalItems = event.error
      .content
      .length;
    if ((!afterOutput) && (terminalItems === 0)
      && (provider === 'openai')
      && hasOpenAiPolicyOpening(event.error,))
      {
      // Pi has seen no output, so the same transcript may still be answered further along. Only the
      // OpenAI provider's own opening moves on; another member's content stop, even one that opens
      // with the same sentence, ends the request at that member.
      rl.debug(`${poolId}: ${label} stopped the request under its content policy before output; trying the next member: ${event.error
        .errorMessage
        ?? ''}`,);
      observations.policyStop = stopped;
      return MOVES_ON;
    }
    return stopped;
  }
  /**
   A provider that cannot serve this request now, but may serve the next: the owner's decision of
   2026-11-19 moves it on like a 429, so Pi's own retry never restarts at that member.
   */
  if (refusal.transient && (!afterOutput)) {
    signal?.throwIfAborted();
    /**
     Observation time used to compare provider deadlines.
     */
    const movedAt = Date.now();
    if (evidence.resetAt > movedAt) {
      capacity.retryAt = Math.max(
        capacity.retryAt,
        evidence.resetAt,
      );
      rl.debug(`${poolId}: ${label} refused with a transient provider status before output; trying the next member`,);
    }
    else if (refusal.serverError !== NO_SERVER_ERROR_STATUS) {
      // The member's own serving failed and it named no time to come back, so the pool holds it
      // for a while of its own: otherwise the very next request hands it the attempt again, which
      // on 2026-11-30 is what ended three rounds on one member's 500.
      noteFailedRequest({
        capacity,
        now: movedAt,
      },);
      rl.warn(`${poolId}: ${label} answered HTTP ${String(refusal.serverError,)} before any output; holding it ${FAILED_REQUEST_HOLD_MS} ms and trying the next member`,);
    }
    else
      rl.debug(`${poolId}: ${label} refused with a transient provider status before output; trying the next member`,);
    observations.lastRefusal = event;
    return MOVES_ON;
  }
  if (refusal.rateLimited && (!afterOutput)) {
    signal?.throwIfAborted();
    /**
     Observation time used to compare provider deadlines.
     */
    const now = Date.now();
    /**
     Earliest time this member should be reconsidered after the refusal.
     */
    const retryAt = evidence.resetAt > now
      ? evidence.resetAt
      : refusalReset({
        provider,
        message,
        now,
      },);
    // Read the provider's own quota now that it refused, bounded by the read's deadline. The
    // evidence describes the plan at the moment of refusal and governs the next admission.
    await readAtRefusal({
      capacity,
      registry,
      model,
      ...(options === undefined ? {} : { options, }),
    },);
    signal?.throwIfAborted();
    noteRateLimit({
      capacity,
      provider,
      errorMessage: event.error
        .errorMessage
        ?? '',
      retryAt,
    },);
    rl.debug(`${poolId}: ${label} returned HTTP 429 before output`,);
    observations.lastRefusal = event;
    return MOVES_ON;
  }
  /**
   A member's answer that its account cannot pay for the request, which names no time to come back and
   is no failure of this request: the request goes on to a member that can still serve it, and the
   member is not asked again until the time recorded.
   */
  if ((refusal.spentQuota !== NO_SPENT_QUOTA_STATUS) && (!afterOutput)) {
    signal?.throwIfAborted();
    /**
     Observation time used to decide the hold.
     */
    const spentAt = Date.now();
    // A balance is an account's state, not a window of this request's, so the request does not wait
    // for it and no quota endpoint is read: what a member that cannot pay says about its plan is not
    // a limit the next request could use. The answer names no time of its own, so the pool holds the
    // member with the hold it sets for a failure that named none, and a time the answer does name is
    // taken instead, as a 429's own timing is.
    /**
     The member's own sentence, as the adapter reported it, which the record and the failure both keep.
     */
    const answer = event.error
      .errorMessage
      ?? '';
    /**
     Time after which this member may be asked again.
     */
    const until = evidence.resetAt > spentAt
      ? evidence.resetAt
      : spentAt + FAILED_REQUEST_HOLD_MS;
    // The member's own state for the next requests of this session, and what this request has heard,
    // so a request no member answered names each member and the answer it gave.
    noteSpentQuota({
      capacity,
      answer,
      until,
    },);
    noteSpentQuotaAnswer({
      observations,
      label,
      spent: {
        answer,
        until,
      },
    },);
    rl.warn(`${poolId}: ${label} answered HTTP ${String(refusal.spentQuota,)} before any output, that its quota or balance is spent; holding it ${String(until - spentAt,)} ms and trying the next member`,);
    return MOVES_ON;
  }
  /**
   A request that never reached the member, which the owner's decision covers by the same rule:
   nothing was shown, so another member may answer, and Pi's own retry would ask the same
   unreachable member again.
   */
  if ((refusal.unreachableCode !== NO_TRANSPORT_CODE) && (!afterOutput)) {
    signal?.throwIfAborted();
    noteFailedRequest({
      capacity,
      now: Date.now(),
    },);
    rl.warn(`${poolId}: ${label} could not be reached before any output (${refusal.unreachableCode}); holding it ${FAILED_REQUEST_HOLD_MS} ms and trying the next member`,);
    observations.lastRefusal = event;
    return MOVES_ON;
  }
  // A refusal for the size of the request is the member saying what it holds, not a failure of
  // the request: another member may still hold it, exactly as after a 429. The size it refused is
  // recorded against this member, so the next request of that size or larger is not asked of it.
  if (isSizeRefusal({ message: event.error, },) && (!afterOutput)) {
    signal?.throwIfAborted();
    noteSizeRefusal({
      capacity,
      requestTokens,
    },);
    rl.debug(`${poolId}: ${label} refused this request of ${String(requestTokens)} estimated tokens for its size before output; trying the next member`,);
    observations.lastRefusal = event;
    observations.sizeRefusal = {
      label,
      window: model.contextWindow,
    };
    return MOVES_ON;
  }
  // A member that could not complete the request at all names no status, so Pi's own retry reads its
  // sentence as nothing it may repeat and ends the run. So does a member whose own inference backend
  // failed, which names its backend instead of a status. Both are the member's serving failing for this
  // request. A failure the request itself is at fault for carries a status a provider documents as such
  // (a 400, a 401, a 403, a 404, a 413 or a 422), so none of those reaches either reading.
  if (isCompletionFailure({ message, },)) {
    signal?.throwIfAborted();
    return couldNotComplete({
      event,
      label,
      afterOutput,
      capacity,
      observations,
      poolId,
      said: 'could not complete the request',
    },);
  }
  if (isBackendFailure({
    message,
    ...(evidence.status === undefined ? {} : { status: evidence.status, }),
  },)) {
    signal?.throwIfAborted();
    return couldNotComplete({
      event,
      label,
      afterOutput,
      capacity,
      observations,
      poolId,
      said: 'its own inference backend failed',
    },);
  }
  // A member that did not begin responding in time is the same kind of answer: its serving raised a
  // sentence with no status in it, so Pi's own retry reads nothing it may repeat and the run would
  // end there. Before any output another member may answer the same transcript; after output the
  // failure is worded for Pi's retry, as a completion failure's is.
  if (isNoResponseInTimeFailure({ message, },)) {
    signal?.throwIfAborted();
    return couldNotComplete({
      event,
      label,
      afterOutput,
      capacity,
      observations,
      poolId,
      said: 'did not begin responding in time',
    },);
  }
  // A terminal failure Pi may not re-ask elsewhere: the request ends at this member.
  return event;
}

//endregion What one attempt does next
