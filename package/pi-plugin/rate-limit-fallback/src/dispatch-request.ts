/**
 Stream the first available member without mixing messages from different attempts.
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
import { attemptOf, } from './member-attempt.ts';
import { refusalOf, } from './attempt-refusal.ts';
import {
  admissionOf,
} from './member-admission.ts';
import {
  capacityOf,
  noteRateLimit,
  noteSizeRefusal,
  noteUnreachable,
  occupySeat,
  readAtRefusal,
} from './member-capacity.ts';
import {
  poolMembers,
  type Member,
} from './model-pools.ts';
import { policyStopMessage, } from './policy-stop-message.ts';
import type { PoolObservations, } from './pool-observations.ts';
import { NO_TRANSPORT_CODE, } from './provider-wire-text.ts';
import { estimateRequestTokens, } from './request-size.ts';
import {
  PoolDispatchError,
  type RoutingSession,
} from './routing-session.ts';
import {
  RequestTooLargeError,
  requestTooLargeMessage,
} from './request-too-large.ts';
import {
  hasOpenAiPolicyOpening,
  isSizeRefusal,
  refusalReset,
  headerReset,
  isPolicyStop,
  type ResponseEvidence,
  UNREACHABLE_MEMBER_HOLD_MS,
} from './rate-limit-evidence.ts';

//region Logging

/**
 Logger for dispatch decisions. It names members, decisions and the policy stop's own text; it never
 logs credentials, quota bodies or any other raw provider message. Pi writes these records as JSONL to
 the nearest `node_modules/.monochromatic/<day>/` or `~/.local/state/monochromatic/log`.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

//endregion Logging

//region Request stream

/**
 Start each request at the head of its pool, and hand off a 429, a transient provider failure (503 or
 Cloudflare 520 to 526), a refusal for the size of the request, or a policy stop that arrived before
 output.

 A member whose own reported window cannot hold this request is passed over before anything is sent to
 it, for this request alone: the next member that can hold it is asked instead. A member that refused
 a request for its size is not asked for that size or larger again in the same session, and stays
 askable for every smaller request. The pool's advertised window is its head member's, so a later
 member's smaller window no longer decides when Pi compacts; it decides only which requests that
 member is asked.

 @param session - source of the live model catalog and previous quota evidence

 @param model - selected pool model

 @param context - full Pi transcript to give each attempt

 @param options - caller options including abort signal and observers

 @returns normalized events from exactly one member, or a terminal setup failure

 @throws PoolDispatchError when routing is impossible or a provider omits its terminal event

 @example
 ```ts
 for await (const event of dispatchRequest({ session, model, context })) render(event);
 ```
 */
export async function* dispatchRequest({
  session,
  model,
  context,
  options,
}: {
  session: RoutingSession;
  model: Model<Api>;
  context: TranscriptContext;
  options?: SimpleStreamOptions;
},): AsyncGenerator<AssistantMessageEvent> {
  /**
   Tagged logger that names the current operation without exposing credentials.
   */
  const rl = tagged({
    tag: dispatchRequest.name,
    l,
  },);
  /**
   Selected pool id, not the id sent to a physical provider.
   */
  const { id, } = model;
  /**
   Ordered members that pool id names, or undefined when the package offers no such pool.
   */
  const members = poolMembers(id,);
  if (members.length === 0)
    throw new PoolDispatchError(`Unknown rate-limit-fallback model: ${id}`,);
  /**
   Estimated input tokens this request carries, read once: every attempt of one logical request sends
   the same transcript, and a retry after Pi compacts the turn is a new request with its own size.
   */
  const requestTokens = estimateRequestTokens(context,);
  /**
   Cancellation that applies to every attempt of this logical request.
   */
  const { signal, } = options ?? {};
  /**
   Observations to report if the pool cannot answer, one kind per way a request can fail to settle.
   */
  const unavailable: PoolObservations = {
    admissionStops: [],
    everyStopTooLarge: true,
  };
  /**
   Members this request passes over because their last request could not be delivered, kept so the
   pool can ask them anyway when no other member was tried. A member whose own window cannot hold
   this request is not one of them: asking it could only end in its own rejection.
   */
  const deferred: Member[] = [];
  /**
   What this request has done so far, held in one object so no name leaks past its step.
   */
  const progress = { attempts: 0, };
  /**
   Options to share with request preparation, omitting an absent argument.
   */
  const supplied = options === undefined ? {} : { options, };
  for (const member of members) {
    if (yield* attemptOf({
      member,
      askHeld: false,
      session,
      poolId: id,
      requestTokens,
      context,
      observations: unavailable,
      deferred,
      progress,
      ...supplied,
    },))
      return;
  }
  // No member was dispatched at all: ask the ones held after an undelivered request, so a request no
  // member answered still ends on the refusal that member gave.
  if ((progress.attempts === 0) && (deferred.length > 0)) {
    for (const member of deferred) {
      if (yield* attemptOf({
        member,
        askHeld: true,
        session,
        poolId: id,
        requestTokens,
        context,
        observations: unavailable,
        deferred,
        progress,
        ...supplied,
      },))
        return;
    }
  }
  // A stop the pool set aside ends the run here, so Pi's own retry cannot restart at the member that
  // produced it.
  if (unavailable.policyStop !== undefined) {
    yield unavailable.policyStop;
    return;
  }
  // Nothing answered and the request's size is why: a member refused it for its size, or no member's
  // window could hold it. Pi answers that by compacting the transcript and asking the turn again, and
  // it reads the event only from the message text, so the pool raises its own failure rather than
  // passing up a member's wording Pi may not know.
  /**
   Whether the only admissions this request got were members saying they cannot hold its size.
   */
  const {
    admissionStops,
    everyStopTooLarge,
  } = unavailable;
  /**
   Whether every stop this request got was a member saying it cannot hold the request's size.
   */
  const onlySizeStops = (admissionStops.length > 0) && everyStopTooLarge;
  if ((unavailable.sizeRefusal !== undefined) || onlySizeStops)
    throw new RequestTooLargeError(requestTooLargeMessage({
      requestTokens,
      poolId: id,
      admissionStops: unavailable.admissionStops,
      ...(unavailable.sizeRefusal === undefined ? {} : { sizeRefusal: unavailable.sizeRefusal, }),
    },),);
  if (unavailable.lastRefusal !== undefined) {
    yield unavailable.lastRefusal;
    return;
  }
  if (unavailable.admissionStops
    .length
    > 0)
    throw new PoolDispatchError(`There is no eligible ${id} member: ${unavailable.admissionStops
      .join('; ',)}.`,);
  throw new PoolDispatchError(`No ${id} member is registered in Pi. Check the member model catalogs.`,);
}

//endregion Request stream
