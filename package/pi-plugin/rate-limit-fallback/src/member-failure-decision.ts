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
import {
  type AttemptDecision,
  MOVES_ON,
} from './attempt-decision.ts';
import { refusalOf, } from './attempt-refusal.ts';
import {
  couldNotComplete,
} from './member-completion-decision.ts';
import { failureDecisionLogger, } from './member-failure-decision-logger.ts';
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
  blockedByLabelOf,
  hasBlockedByLabelOpening,
  hasOpenAiPolicyOpening,
  hasOpenAiPolicyOpeningAnywhere,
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

export {
  MOVES_ON,
  type AttemptDecision,
} from './attempt-decision.ts';

//region What one attempt does next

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
   Exact label of the next member the pool asks, so a policy move names both members.
   */
  nextLabel?: string;
  /**
   Caller options, for the refusal-time quota read and for cancellation.
   */
  options?: SimpleStreamOptions;
}>;


/**
 Exact provider and model of the member a recorded stop names.

 @param provider - provider the stopped answer came from

 @param model - model the stopped answer came from

 @returns label in the form the pool and Pi name a member

 @example
 ```ts
 labelOfStoppedMember({ provider: 'openrouter', model: 'meta/muse-ember-1.1', }); // 'openrouter/meta/muse-ember-1.1'
 ```
 */
function labelOfStoppedMember({
  model,
  provider,
}: {
  readonly model: string;
  readonly provider: string;
},): string {
  return `${provider}/${model}`;
}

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

 @param nextLabel - exact label of the next member the pool asks, so a policy move names both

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
  nextLabel,
  options,
}: DecisionFacts,): Promise<AttemptDecision> {
  /**
   Tagged logger that names the member and the decision.
   */
  const rl = tagged({
    tag: failureDecision.name,
    l: failureDecisionLogger,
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
     Member that stopped this request first, when an earlier member already moved it on.
     */
    const firstStop = observations.policyStop;
    /**
     Labels that stopped the request, the first one and this one when a second member also stopped it.
     */
    const memberLabels = firstStop === undefined
      ? [label,]
      : [
        labelOfStoppedMember(firstStop.error,),
        label,
      ];
    /**
     Terminal record naming the member and keeping the advisory, with retry wording removed so Pi's
     own retry classifier does not restart this request.
     */
    const stopped: TerminalError = {
      ...event,
      error: {
        ...event.error,
        errorMessage: policyStopMessage({
          memberLabels,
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
    /**
     Whether this member's own block wording stopped the request.
     */
    const blockedByLabel = hasBlockedByLabelOpening(event.error,);
    /**
     Whether this member's own policy opening stopped the request.
     */
    const ownOpening = hasOpenAiPolicyOpening(event.error,)
      || blockedByLabel;
    if (ownOpening)
      capacity.policyBlocked = true;
    /**
     Whether the stop may hand the request on: every policy stop does, except one that only quotes
     OpenAI's sentence inside another refusal.
     */
    const movesOn = ownOpening || (!hasOpenAiPolicyOpeningAnywhere(event.error,));
    /**
     Whether nothing of this answer was shown yet and no other member stopped the request before.
     */
    const isFirstStopBeforeOutput = (!afterOutput)
      && (terminalItems === 0)
      && (firstStop === undefined);
    if (movesOn && isFirstStopBeforeOutput) {
      // Pi has seen no output, so the same transcript may still be answered further along. The
      // member that stopped it is not asked again this session.
      /**
       What the move log names as the stop's label, never the provider message or its request id.
       */
      const moveLabel = blockedByLabel
        ? `blocked by label '${blockedByLabelOf(event.error,)}'`
        : 'a content-policy stop';
      rl.info(`${poolId}: moving the request from ${label} to ${nextLabel ?? 'no later member'} after ${moveLabel}`,);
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
