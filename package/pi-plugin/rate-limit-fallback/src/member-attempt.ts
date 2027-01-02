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
import { memberOptions, } from './member-attempt-options.ts';
import {
  admissionOf,
} from './member-admission.ts';
import {
  capacityOf,
  occupySeat,
} from './member-capacity.ts';
import {
  failureDecision,
  MOVES_ON,
} from './member-failure-decision.ts';
import type { Member, } from './model-pools.ts';
import {
  noteAdmission,
  type PoolObservations,
} from './pool-observations.ts';
import {
  headerReset,
  type ResponseEvidence,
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

 @param reportOnly - whether this pass records each member's own state and asks none of them, which
 reads every member's window without spending a request on one

 @param session - source of the live model catalog

 @param poolId - selected pool, so records and failures name it

 @param requestTokens - input tokens this request is estimated to carry, the size every member is measured against

 @param context - the transcript every attempt of this request sends, unchanged

 @param observations - what this request has recorded so far, written as members answer or refuse

 @param deferred - members this request passed over because their last request could not be delivered

 @param progress - how many members this request has dispatched

 @param nextLabel - exact label of the next member the pool asks, for a policy move log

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
  reportOnly = false,
  session,
  poolId,
  requestTokens,
  context,
  observations,
  deferred,
  progress,
  nextLabel,
  options,
}: {
  readonly member: Member;
  readonly askHeld: boolean;
  readonly reportOnly?: boolean;
  readonly session: RoutingSession;
  readonly poolId: string;
  readonly requestTokens: number;
  readonly context: TranscriptContext;
  readonly observations: PoolObservations;
  readonly deferred: Member[];
  readonly progress: { attempts: number; };
  readonly nextLabel?: string;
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
    quiet: reportOnly,
    memberWindow: physical.contextWindow,
    requestTokens,
  },);
  if (!noteAdmission({
    admission,
    observations,
    deferred,
    member,
    label,
  },))
    return false;
  // A pass that only reports state asks nobody: the pool reads every member's window this way without
  // spending a request on a member it will wait for anyway.
  if (reportOnly)
    return false;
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
      // What this answer means for the request is one policy, decided in one place: it either moves
      // the request on with the same transcript, or ends it here with the event the caller reads.
      /**
       Event that ends the request here, or {@link MOVES_ON} when the member handed it on.
       */
      const decision = await failureDecision({
        event,
        label,
        provider: physical.provider,
        afterOutput: committed || (event.error
          .content
          .length
          > 0),
        evidence,
        capacity,
        observations,
        requestTokens,
        registry: session.registry,
        model: physical,
        poolId,
        ...(nextLabel === undefined ? {} : { nextLabel, }),
        ...supplied,
      },);
      if (decision === MOVES_ON)
        return false;
      if (buffered.start !== undefined) {
        yield buffered.start;
        delete buffered.start;
      }
      lease.release();
      yield decision;
      return true;
    }
    throw new PoolDispatchError(`${label} closed without a terminal assistant event`,);
  }
}

//endregion One member's attempt
