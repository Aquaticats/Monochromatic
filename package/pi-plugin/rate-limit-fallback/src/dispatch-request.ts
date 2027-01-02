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
import {
  orderMembersByAllowanceLoss,
  refreshAllowanceCaches,
} from './allowance-loss-order.ts';
import { attemptOf, } from './member-attempt.ts';
import { noMemberCompletedMessage, } from './completion-failure-message.ts';
import {
  poolMembers,
  type Member,
} from './model-pools.ts';
import {
  type PoolObservations,
  refusalOutranksWindows,
  type TerminalError,
} from './pool-observations.ts';
import {
  canWaitForWindow,
  earliestRetryWindow,
  NO_WAITS_TAKEN,
  type RequestWaitsTaken,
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

 A request ends only when no member can be asked now and no window standing in the way ends inside
 what Pi's own retry would have spent on it. The pass that reports each member's state asks nobody,
 and it is read for that: a member it finds free is asked by the next round rather than named among
 the members held, because a member's window can end between two passes a millisecond apart.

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
   Ordered members that pool id names, or an empty list when the package offers no such pool.
   */
  const configuredMembers = poolMembers(id,);
  if (configuredMembers.length === 0)
    throw new PoolDispatchError(`Unknown rate-limit-fallback model: ${id}`,);
  /**
   Options to share with request preparation, omitting an absent argument.
   */
  const supplied = options === undefined ? {} : { options, };
  await refreshAllowanceCaches({
    poolId: id,
    members: configuredMembers,
    registry: session.registry,
    cache: session.allowanceCaches,
    ...supplied,
  },);
  /**
   Ordered members that pool id names, earliest unused-allowance loss first, then today's order.
   */
  const members = orderMembersByAllowanceLoss({
    members: configuredMembers,
    cache: session.allowanceCaches,
    now: Date.now(),
  },);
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
    askableNow: [],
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
  const progress: {
    attempts: number;
    waited: RequestWaitsTaken;
  } = {
    attempts: 0,
    waited: NO_WAITS_TAKEN,
  };
  for (;;) {
    /**
     Members this request had dispatched before this round, so what this round asked is the difference.
     */
    const askedBefore = progress.attempts;
    // Every round reports the state the pool finds now: a member asked in an earlier round that refused
    // was held by that refusal without becoming an admission stop, so its window is read here.
    unavailable.admissionStops = [];
    unavailable.askableNow = [];
    unavailable.retryWindows = [];
    unavailable.everyStopTooLarge = true;
    for (const [index, member,] of members.entries()) {
      /**
       Next member in this pool's order, named in a policy move's one log line.
       */
      const next = members[index + 1];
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
        ...(next === undefined ? {} : { nextLabel: `${next.provider}/${next.id}`, }),
        ...supplied,
      },))
        return;
    }
    // No member was dispatched in this round: ask the ones held after an undelivered request, so a
    // request no member answered still ends on the refusal that member gave.
    if ((progress.attempts === askedBefore) && (deferred.length > 0)) {
      for (const [index, member,] of deferred.entries()) {
        /**
         Next deferred member, named in a policy move's one log line.
         */
        const next = deferred[index + 1];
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
          ...(next === undefined ? {} : { nextLabel: `${next.provider}/${next.id}`, }),
          ...supplied,
        },))
          return;
      }
    }
    /**
     What Pi's own retry would spend on one request, read when a wait is decided so a setting changed
     mid-session is obeyed by the next wait.
     */
    const { waits } = session;
    /**
     The total time and the count of waits one request may take.
     */
    const budget = waits.requestWaitBudget();
    for (const settled of settledOf({
      observations: unavailable,
      requestTokens,
      poolId: id,
      attempts: progress.attempts,
    },)) {
      yield settled;
      return;
    }
    /**
     The reasons this round found, kept because the pass below reports the state as it stands now and a
     seat that freed in between would otherwise leave the failure with no member to name.
     */
    const roundStops = [...unavailable.admissionStops,];
    /**
     The provider windows this round found, kept for the same reason.
     */
    const roundWindows = [...unavailable.retryWindows,];
    // What every member's own state is right now, without asking any of them: a member this round asked
    // and that answered a refusal is held by it, and only an admission says so. The wait and the failure
    // are both decided from this one view, so the failure names the same state the wait was measured
    // against.
    unavailable.admissionStops = [];
    unavailable.askableNow = [];
    unavailable.retryWindows = [];
    unavailable.everyStopTooLarge = true;
    for (const member of members)
      yield* attemptOf({
        member,
        askHeld: false,
        reportOnly: true,
        session,
        poolId: id,
        requestTokens,
        context,
        observations: unavailable,
        deferred,
        progress,
        ...supplied,
      },);
    // A member this pass found it could ask is a member the request still has. The pass before it may
    // have found that member held, because the window the request had just waited for ended between the
    // two passes: on 2026-12-04 one run read the clock one millisecond before its member's window ended
    // in the pass that asks, and after it in the pass that reports. Naming the members still held over a
    // member the request can ask ends a run that had work left to do, so the request goes back to the
    // head and asks it. Only a window this round watched end sends it back: a member that was free all
    // round is asked by this round's own first pass, so a second way back for one finding cannot arise.
    /**
     Members this round found inside a provider's window that the pass just written finds outside one.
     */
    const released = roundWindows.filter(function endedSinceTheRound(window,) {
      return !unavailable.retryWindows
        .some(function stillInside(now,) {
          return now.member === window.member;
        },);
    },);
    if ((progress.attempts === askedBefore) && (released.length > 0)) {
      rl.info(`${id}: ${released
        .map(function labelOfWindow(window,) { return window.label; },)
        .join(', ',)} left a provider-reported window while this request was deciding; asking again instead of stopping on the members still held`,);
      continue;
    }
    /**
     Window that ends first among the members this request cannot ask for a provider's own timing, as a
     list of one or none.
     */
    const [waiting,] = earliestRetryWindow(unavailable.retryWindows,);
    if (waiting !== undefined) {
      /**
       Time until the window that ends first has ended, measured from now.
       */
      const waitMs = Math.max(
        0,
        waiting.until - Date.now(),
      );
      // A window Pi's own retry would have waited on this request is waited out, whoever answered in
      // this round: the member that refused with a renewed window is held by that window now, and a
      // request that stopped at the first renewal is what ended a run of 2026-12-02.
      if (canWaitForWindow({
        remainingMs: waitMs,
        budget,
        waited: progress.waited,
      },)) {
        rl.info(`${id}: every member able to hold this request is inside a provider-reported window; waiting ${waitDuration(waitMs,)} for ${waiting.label} to be asked again`,);
        /**
         When this wait began, so the record holds the time it really took rather than the time it aimed
         at.
         */
        const startedAt = Date.now();
        // oxlint-disable-next-line no-await-in-loop -- one request waits out one window at a time, and the next wait depends on what the member answers once this one has ended
        await waitForRetryWindow({
          window: waiting,
          ...(signal === undefined ? {} : { signal, }),
        },);
        /**
         What this request has spent waiting once this wait was over.
         */
        const spent = progress.waited;
        progress.waited = {
          count: spent.count + 1,
          totalMs: spent.totalMs + (Date.now() - startedAt),
        };
        continue;
      }
    }
    // Nothing left to wait for: hand back the refusal this request met, as it arrived, so Pi's own retry
    // sees the status that caused it, or raise the one failure that names each member.
    /**
     Windows every able member is inside now, as they stand after this round.
     */
    const windows = unavailable.retryWindows;
    /**
     Last refusal this request met.
     */
    const { lastRefusal, } = unavailable;
    /**
     Members the pass just written found the pool may ask now.
     */
    const freeNow = unavailable.askableNow;
    /**
     Whether every member this request could not ask is inside a provider's window now, so no retry of
     the request ends anywhere but here.
     */
    const windowsStand = (windows.length > 0) && (freeNow.length === 0);
    if ((lastRefusal !== undefined) && refusalOutranksWindows({
      windowsStand,
      waited: progress.waited,
    },)) {
      yield lastRefusal;
      return;
    }
    /**
     Reasons the pass just written found, and the provider windows among them.
     */
    const reportedStops = unavailable.admissionStops;
    /**
     Provider windows the pass just written found.
     */
    const reportedWindows = unavailable.retryWindows;
    /**
     Reasons the failure names: the state now, and the state this round found when that pass saw nothing.
     */
    const stopped = reportedStops.length > 0 ? reportedStops : roundStops;
    /**
     Provider windows the failure names, by the same rule.
     */
    const windowsNamed = reportedWindows.length > 0 ? reportedWindows : roundWindows;
    if (stopped.length > 0)
      throw new PoolDispatchError(noEligibleMemberMessage({
        poolId: id,
        admissionStops: stopped,
        retryWindows: windowsNamed,
        budget,
        waited: progress.waited,
      },),);
    throw new PoolDispatchError(`No ${id} member is registered in Pi. Check the member model catalogs.`,);
  }
}

//endregion Request stream

//region What one request can already answer

/**
 Hand back the failure this request already holds, if it holds one.

 Two failures are answered here and neither may be replaced by a later one: a policy stop the pool set
 aside ends the run where it arrived, and a request no member's window can hold is raised in the wording
 Pi reads as an overflow. A refusal the pool set aside is handed back by the caller once every window
 the request may still wait out has run out, because until then the member that answered it may serve
 the request again.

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
 for (const settled of settledOf({ observations, requestTokens: 1_000, poolId: 'writer-pool', attempts: 1 })) {
   yield settled;
   return;
 }
 ```
 */
function* settledOf({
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
  return false;
}

//endregion What one request can already answer
