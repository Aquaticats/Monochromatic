/**
 One member's attempt: its admission, its stream, and whether it ends the request or hands it on.
 @module
 */

import type {
  Api,
  AssistantMessageEvent,
  Model,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { refusalOf, } from './attempt-refusal.ts';
import { memberOptions, } from './member-attempt-options.ts';
import {
  admissionOf,
} from './member-admission.ts';
import {
  capacityOf,
  noteFailedRequest,
  noteRateLimit,
  noteSizeRefusal,
  occupySeat,
  readAtRefusal,
} from './member-capacity.ts';
import type { Member, } from './model-pools.ts';
import type { PoolObservations, } from './pool-observations.ts';
import { policyStopMessage, } from './policy-stop-message.ts';
import {
  NO_SERVER_ERROR_STATUS,
  NO_TRANSPORT_CODE,
} from './provider-wire-text.ts';
import {
  hasOpenAiPolicyOpening,
  headerReset,
  isPolicyStop,
  isSizeRefusal,
  refusalReset,
  type ResponseEvidence,
  FAILED_REQUEST_HOLD_MS,
} from './rate-limit-evidence.ts';
import {
  PoolDispatchError,
  type RoutingSession,
} from './routing-session.ts';

//region One member's attempt

/**
 Logger for one attempt's decisions. It names members, decisions and the policy stop's own text; it
 never logs credentials, quota bodies or any other raw provider message.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Admit and stream one physical member before the pool checks any later member.

 One member's whole attempt lives here: what its admission allows, what its stream reported, and
 whether that ends the logical request or hands it to the member after this one. The pool's order and
 the failure it finally owes stay in `dispatch-request.ts`; this module owns one attempt's evidence and
 its handoff decisions.

 @param member - next provider and model from the ordered pool

 @param askHeld - whether a member held after an undelivered request is asked anyway

 @param session - source of the live model catalog

 @param poolId - selected pool, so records and failures name it

 @param requestTokens - input tokens this request is estimated to carry, the size every member is measured against

 @param context - the transcript every attempt of this request sends, unchanged

 @param observations - what this request has recorded so far, written as members answer or refuse

 @param deferred - members this request passed over because their last request could not be delivered

 @param progress - how many members this request has dispatched

 @param options - caller options, including the abort signal

 @returns whether the stream emitted a result that ends this logical request

 @example
 ```ts
 for await (const handed of attemptOf({ member, askHeld: false, session, poolId, requestTokens, context, observations, deferred, progress })) render(handed);
 ```
 */
export async function* attemptOf({
  member,
  askHeld,
  session,
  poolId,
  requestTokens,
  context,
  observations,
  deferred,
  progress,
  options,
}: {
  readonly member: Member;
  readonly askHeld: boolean;
  readonly session: RoutingSession;
  readonly poolId: string;
  readonly requestTokens: number;
  readonly context: TranscriptContext;
  readonly observations: PoolObservations;
  readonly deferred: Member[];
  readonly progress: { attempts: number; };
  readonly options?: SimpleStreamOptions;
},): AsyncGenerator<AssistantMessageEvent, boolean> {
  /**
   Tagged logger that names the current attempt without exposing credentials.
   */
  const rl = tagged({
    tag: attemptOf.name,
    l,
  },);
  /**
   Cancellation that applies to this attempt.
   */
  const { signal, } = options ?? {};
  /**
   Options to share with request preparation, omitting an absent argument.
   */
  const supplied = options === undefined ? {} : { options, };
  signal?.throwIfAborted();
  /**
   Exact member from Pi's current model registry.
   */
  const resolveModel = session.registry
    .find
    .bind(session.registry,);
  /**
   Physical model resolved by Pi or undefined when the member is not configured.
   */
  const physical = resolveModel(
    member.provider,
    member.id,
  );
  /**
   Lookup key for the exact provider and model, not the selected pool alias.
   */
  const label = `${member.provider}/${member.id}`;
  if (physical === undefined) {
    rl.debug(`${poolId}: missing registry model ${label}`,);
    return false;
  }
  if ((physical.provider !== member.provider) || (physical.id !== member.id))
    throw new PoolDispatchError(`Pi registry returned a different model for ${label}`,);
  /**
   Member-specific state for rate evidence and local admission.
   */
  const capacity = capacityOf({
    members: session.members,
    label,
  },);
  /**
   Whether this member may be dispatched now.
   */
  const admission = admissionOf({
    capacity,
    now: Date.now(),
    id: poolId,
    label,
    askHeld,
    memberWindow: physical.contextWindow,
    requestTokens,
  },);
  if (admission.deferMember) {
    deferred.push(member,);
    return false;
  }
  if (admission.stop !== '') {
    observations.admissionStops
      .push(admission.stop,);
    if (!admission.tooLarge)
      observations.everyStopTooLarge = false;
    return false;
  }
  rl.debug(`${poolId}: dispatching to ${label}`,);
  /**
   Caller options stripped of credentials and scoped to the physical model.
   */
  const forwarded = memberOptions({
    model: physical,
    ...supplied,
  },);
  /**
   Response evidence shared between the callback and stream consumer.
   */
  const evidence: ResponseEvidence = { resetAt: 0, };
  progress.attempts += 1;
  /**
   Local admission held until that physical stream terminates.
   */
  using lease = occupySeat(capacity,);
  {
    /**
     Normalized stream whose terminal event decides whether to stop or hand off.
     */
    const stream = session.registry
      .streamSimple(
      physical,
      context,
      {
        ...forwarded,
        async onResponse(
          response,
          responseModel,
        ) {
          /**
           Status observed on this callback, before awaiting the caller's callback.
           */
          const { status, } = response;
          evidence.status = status;
          // Every response supplies whatever timing it names: a success's depleted-window headers,
          // and a refusal's Retry-After, which a 503 or Cloudflare status may carry as well as a 429.
          evidence.resetAt = headerReset({
            provider: physical.provider,
            headers: new Headers(response.headers,),
            now: Date.now(),
            status,
          },);
          await forwarded.onResponse?.(
            response,
            responseModel,
          );
        },
      },
      );
    /**
     Start event held before a physical attempt emits output.
     */
    const buffered: { start?: Extract<AssistantMessageEvent, { type: 'start'; }>; } = {};
    /**
     Whether a content event from this attempt has been exposed.
     */
    let committed = false;
    for await (const event of stream) {
      if (event.type === 'start') {
        buffered.start = event;
        continue;
      }
      if (event.type !== 'error') {
        if (buffered.start !== undefined) {
          yield buffered.start;
          delete buffered.start;
        }
        if ((event.type === 'done') && (evidence.resetAt > Date.now()))
          capacity.retryAt = Math.max(
            capacity.retryAt,
            evidence.resetAt,
          );
        if (event.type === 'done') {
          lease.release();
          yield event;
          return true;
        }
        // A content event is now exposed, so a later failure ends the request at this member.
        yield event;
        committed = true;
        continue;
      }
      /**
       A 429 or a transient status takes precedence over generic policy labels, but not OpenAI's
       policy opening; a transport failure carries neither.
       */
      const refusal = refusalOf({
        message: event.error,
        ...(evidence.status === undefined ? {} : { status: evidence.status, }),
      },);
      if (isPolicyStop({
        message: event.error,
        rateLimited: refusal.rateLimited,
        transient: refusal.transient,
      },)) {
        /**
         Terminal record naming the member and keeping the advisory, with retry wording removed so
         Pi's own retry classifier does not restart this request.
         */
        const stopped = {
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
        if ((!committed) && (terminalItems === 0)
          && (physical.provider === 'openai')
          && hasOpenAiPolicyOpening(event.error,))
          {
          // Pi has seen no output, so the same transcript may still be answered further along.
          // Only the OpenAI provider's own opening moves on; another member's content stop, even
          // one that opens with the same sentence, ends the request at that member.
          rl.debug(`${poolId}: ${label} stopped the request under its content policy before output; trying the next member: ${event.error
            .errorMessage
            ?? ''}`,);
          observations.policyStop = stopped;
          return false;
        }
        if (buffered.start !== undefined)
          yield buffered.start;
        lease.release();
        yield stopped;
        return true;
      }
      /**
       A provider that cannot serve this request now, but may serve the next: the owner's decision
       of 2026-11-19 moves it on like a 429, so Pi's own retry never restarts at that member.
       */
      if (refusal.transient && (!committed)
        && (event.error
          .content
          .length
          === 0))
        {
        signal?.throwIfAborted();
        /**
         Observation time used to compare provider deadlines.
         */
        const movedAt = Date.now();
        if (evidence.resetAt > movedAt)
          capacity.retryAt = Math.max(
            capacity.retryAt,
            evidence.resetAt,
          );
        else if (refusal.serverError !== NO_SERVER_ERROR_STATUS) {
          // The member's own serving failed and it named no time to come back, so the pool holds it
          // for a while of its own: otherwise the very next request hands it the attempt again, which
          // on 2026-11-30 is what ended three rounds on one member's 500.
          noteFailedRequest({
            capacity,
            now: movedAt,
          },);
          rl.warn(`${poolId}: ${label} answered HTTP ${String(refusal.serverError,)} before any output; holding it ${FAILED_REQUEST_HOLD_MS} ms and trying the next member`,);
          observations.lastRefusal = event;
          return false;
        }
        rl.debug(`${poolId}: ${label} refused with a transient provider status before output; trying the next member`,);
        observations.lastRefusal = event;
        return false;
      }
      if (refusal.rateLimited && (!committed)
        && (event.error
          .content
          .length
          === 0))
        {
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
            provider: physical.provider,
            message: event.error,
            now,
          },);
        // Read the provider's own quota now that it refused, bounded by the read's deadline. The
        // evidence describes the plan at the moment of refusal and governs the next admission.
        await readAtRefusal({
          capacity,
          registry: session.registry,
          model: physical,
          ...supplied,
        },);
        signal?.throwIfAborted();
        noteRateLimit({
          capacity,
          provider: physical.provider,
          errorMessage: event.error
            .errorMessage
            ?? '',
          retryAt,
        },);
        rl.debug(`${poolId}: ${label} returned HTTP 429 before output`,);
        observations.lastRefusal = event;
        return false;
      }
      /**
       A request that never reached the member, which the owner's decision covers by the same rule:
       nothing was shown, so another member may answer, and Pi's own retry would ask the same
       unreachable member again.
       */
      if ((refusal.unreachableCode !== NO_TRANSPORT_CODE) && (!committed)
        && (event.error
          .content
          .length
          === 0))
        {
        signal?.throwIfAborted();
        noteFailedRequest({
          capacity,
          now: Date.now(),
        },);
        rl.warn(`${poolId}: ${label} could not be reached before any output (${refusal.unreachableCode}); holding it ${FAILED_REQUEST_HOLD_MS} ms and trying the next member`,);
        observations.lastRefusal = event;
        return false;
      }
      // A refusal for the size of the request is the member saying what it holds, not a failure of
      // the request: another member may still hold it, exactly as after a 429. The size it refused is
      // recorded against this member, so the next request of that size or larger is not asked of it.
      if (isSizeRefusal({ message: event.error, },) && (!committed)
        && (event.error
          .content
          .length
          === 0))
        {
        signal?.throwIfAborted();
        noteSizeRefusal({
          capacity,
          requestTokens,
        },);
        rl.debug(`${poolId}: ${label} refused this request of ${String(requestTokens)} estimated tokens for its size before output; trying the next member`,);
        observations.lastRefusal = event;
        observations.sizeRefusal = {
          label,
          window: physical.contextWindow,
        };
        return false;
      }
      // A terminal failure Pi may not re-ask elsewhere: the request ends at this member.
      lease.release();
      yield event;
      return true;
    }
    throw new PoolDispatchError(`${label} closed without a terminal assistant event`,);
  }
}

//endregion One member's attempt
