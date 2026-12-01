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
import { attemptOf, } from './member-attempt.ts';
import { noMemberCompletedMessage, } from './completion-failure-message.ts';
import {
  poolMembers,
  type Member,
} from './model-pools.ts';
import type {
  PoolObservations,
  TerminalError,
} from './pool-observations.ts';
import {
  earliestRetryWindow,
  waitDuration,
  waitForRetryWindow,
} from './provider-window-wait.ts';
import { estimateRequestTokens, } from './request-size.ts';
import {
  noEligibleMemberMessage,
  PoolDispatchError,
  type RoutingSession,
} from './routing-session.ts';
import {
  RequestTooLargeError,
  requestTooLargeMessage,
} from './request-too-large.ts';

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
 Start each request at the head of its pool, and hand off a 429, a transient provider failure (500, 502,
 503, 504, or Cloudflare 520 to 526), a member's answer that its quota or balance is spent (402), a
 refusal for the size of the request, or a policy stop that arrived before output.

 A member that answered that its quota or balance is spent is not asked again until the time that
 answer named, or the pool's own hold when it named none, so a run whose member ran out of balance goes
 on with the members that can still serve it. A request that finds every member stopped or spent ends
 with one failure naming each member and what it answered (`noEligibleMemberMessage`).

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
    retryWindows: [],
    completionFailures: [],
    everyStopTooLarge: true,
  };
  /**
   Members this request passes over because the pool holds them after a failure that named no time,
   kept so the
   pool can ask them anyway when no other member was tried. A member whose own window cannot hold
   this request is not one of them: asking it could only end in its own rejection.
   */
  const deferred: Member[] = [];
  /**
   What this request has done so far, held in one object so no name leaks past its step.
   */
  const progress = {
    attempts: 0,
    waited: false,
  };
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
  for (const settled of answerOf({
    observations: unavailable,
    requestTokens,
    poolId: id,
    attempts: progress.attempts,
  },)) {
    yield settled;
    return;
  }
  // Every member able to hold this request named a time its provider will serve again, and this
  // request met no refusal of its own to hand back. Pi repeats only the failures it classifies as
  // transient, so handing it a routing failure ends the run; instead the pool waits for the window
  // that ends first, bounded by the wait Pi's own retry takes between two tries, and asks that member
  // once the window has ended. Nothing else is waited for: a member whose window ends later is only
  // named in the failure, if one is raised.
  /**
   Window that ends first among the members this request could not ask for a provider's own timing, as
   a list of one or none.
   */
  const [waiting,] = earliestRetryWindow(unavailable.retryWindows,);
  if ((progress.attempts === 0) && (waiting !== undefined)) {
    /**
     Longest wait Pi's own retry takes between two tries of one request, read when the wait is decided.
     */
    const ceilingMs = session.waits
      .longestRetryWaitMs();
    /**
     Time until the window that ends first has ended, measured from now.
     */
    const waitMs = Math.max(
      0,
      waiting.until - Date.now(),
    );
    if (waitMs <= ceilingMs) {
      rl.info(`${id}: every member able to hold this request is inside a provider-reported window; waiting ${waitDuration(waitMs,)} for ${waiting.label} to be asked again`,);
      progress.waited = true;
      await waitForRetryWindow({
        window: waiting,
        ...(signal === undefined ? {} : { signal, }),
      },);
      if (yield* attemptOf({
        member: waiting.member,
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
      for (const settled of answerOf({
        observations: unavailable,
        requestTokens,
        poolId: id,
        attempts: progress.attempts,
      },)) {
        yield settled;
        return;
      }
    }
  }
  if (unavailable.admissionStops
    .length
    > 0)
    throw new PoolDispatchError(noEligibleMemberMessage({
      poolId: id,
      admissionStops: unavailable.admissionStops,
      retryWindows: unavailable.retryWindows,
      ceilingMs: session.waits
        .longestRetryWaitMs(),
      waited: progress.waited,
    },),);
  throw new PoolDispatchError(`No ${id} member is registered in Pi. Check the member model catalogs.`,);
}

//endregion Request stream

//region What one request can already answer

/**
 Hand back the answer this request already holds, if it holds one.

 Three failures are answered here and none of them may be replaced by a later one: a policy stop the
 pool set aside ends the run where it arrived, a request no member's window can hold is raised in the
 wording Pi reads as an overflow, and otherwise the last refusal is returned exactly as it arrived, so
 Pi's own retry repeats the status that caused it.

 Yields the one terminal event this request owes, if it owes one, so a caller reads the absence as an
 empty stream: `AGENTS.md` rule `no-nullish-union` keeps absence out of this package's types.

 A request every asked member answered with the same completion failure is told in one failure naming
 each of them and what it said: that sentence matches no phrase of Pi's own retry classifier, so
 handing up the last one alone would end the run with nothing a reader can act on.

 @param observations - what this request has recorded so far

 @param requestTokens - input tokens this request is estimated to carry

 @param poolId - selected pool, so a raised failure names it

 @param attempts - how many members this request dispatched, which decides whether every one of them
 answered the same completion failure

 @returns whether the request ends on an event yielded here

 @throws RequestTooLargeError when the request's size is the only thing that stood in its way

 @throws PoolDispatchError when every member this request asked could not complete it

 @example
 ```ts
 for (const settled of answerOf({ observations, requestTokens: 1_000, poolId: 'writer-pool', attempts: 1 })) {
   yield settled;
   return;
 }
 ```
 */
function* answerOf({
  observations,
  requestTokens,
  poolId,
  attempts,
}: {
  readonly observations: PoolObservations;
  readonly requestTokens: number;
  readonly poolId: string;
  readonly attempts: number;
},): Generator<TerminalError, boolean> {
  // A stop the pool set aside ends the run here, so Pi's own retry cannot restart at the member that
  // produced it.
  if (observations.policyStop !== undefined) {
    yield observations.policyStop;
    return true;
  }
  // Nothing answered and the request's size is why: a member refused it for its size, or no member's
  // window could hold it. Pi answers that by compacting the transcript and asking the turn again, and
  // it reads the event only from the message text, so the pool raises its own failure rather than
  // passing up a member's wording Pi may not know.
  /**
   Whether every stop this request got was a member saying it cannot hold the request's size.
   */
  const onlySizeStops = (observations.admissionStops
    .length
    > 0) && observations.everyStopTooLarge;
  if ((observations.sizeRefusal !== undefined) || onlySizeStops)
    throw new RequestTooLargeError(requestTooLargeMessage({
      requestTokens,
      poolId,
      admissionStops: observations.admissionStops,
      ...(observations.sizeRefusal === undefined ? {} : { sizeRefusal: observations.sizeRefusal, }),
    },),);
  // Every member this request asked said it could not complete it, in a sentence Pi's own retry
  // classifier reads as nothing it may repeat: handing up the last one would end the run with nothing
  // a reader can act on, so the failure names each member and what it answered.
  /**
   How many members answered that they could not complete this request.
   */
  const completionFailures = observations.completionFailures
    .length;
  if ((completionFailures === attempts) && (completionFailures > 0))
    throw new PoolDispatchError(noMemberCompletedMessage({
      poolId,
      answers: observations.completionFailures,
    },),);
  if (observations.lastRefusal === undefined)
    return false;
  yield observations.lastRefusal;
  return true;
}

//endregion What one request can already answer
