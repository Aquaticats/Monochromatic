/**
 Decide whether one member may be dispatched now, from the evidence the pool holds about it.
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  type MemberCapacity,
  observedCeiling,
} from './member-capacity.ts';
import { spentQuotaStop, } from './pool-observations.ts';
import {
  exceedsLearnedBound,
  FAILED_REQUEST_HOLD_MS,
} from './rate-limit-evidence.ts';

//region One admission decision

/**
 Logger for admission decisions. It names members and times; it never logs credentials or bodies.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 What the pool may do with a member at this moment.

 A member whose every field leaves it dispatched is asked now.
 */
export type Admission = {
  /**
   Asked only if no other member can be tried, because its request could not be delivered recently.
   */
  readonly deferMember: boolean;
  /**
   Plain sentence naming why the member is skipped, or empty when it is not.

   A skipped member is one whose window cannot hold this request, one the provider gave a time for, or
   one a reading found no capacity for: the request names it and its state when nothing answers.
   */
  readonly stop: string;
  /**
   Whether that sentence is about the request's size rather than the member's own state.

   A pool whose every skip is about size has a request no member can hold, which Pi answers by
   compacting; a skip for a provider's hold or a local ceiling is not that, so the difference decides
   which failure the pool raises.
   */
  readonly tooLarge: boolean;
  /**
   Time the provider named for this member's own window, or zero when this member was not stopped by
   one.

   Only a provider's own statement puts a time here: a local concurrency ceiling, a read that found no
   capacity, and the request's size name none, so only a window a provider named can be waited for.
   */
  readonly retryAt: number;
};

/**
 Decide whether one member may be dispatched.

 The request's own size comes first, because nothing about the member's state can widen a window: a
 member whose reported window cannot hold this request never receives it, and the pool asks the next
 member instead. That is the owner's decision of 2026-11-27
 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
 "Skip a member too small for the request, and advertise the head's window"). It is decided per
 request and nothing about it is kept, so the same member is asked again for the next request.

 A size the member itself refused is the second size check: that size and larger are not asked of it
 again this session, because the member has already said what it holds. A request below that size is
 asked as before, and a member whose refusal came with no learned size is not covered at all.

 The member's own statements come next: that its account cannot pay for a request, a hold it named,
 then the ceiling its refusal or quota reading reported. Only then does the pool's own hold apply,
 because that one is a guess the pool may set aside when nothing else can answer.

 @param capacity - member state this session holds

 @param now - admission time, shared by every check

 @param id - selected pool, so a record names it

 @param label - exact provider and model the decision is about

 @param askHeld - whether a member the pool holds after a failure that named no time is asked anyway

 @param quiet - whether this decision is only reported, so no line names a member the pool is not asking

 @param memberWindow - window that member reports, or zero when it reports none

 @param requestTokens - input tokens this request is estimated to carry

 @returns whether the member is dispatched, skipped, or deferred

 @example
 ```ts
 admissionOf({ capacity, now: Date.now(), id: 'writer-pool', label: 'neuralwatt/deepseek-v4.1-flash-flex-10', askHeld: false, memberWindow: 1_048_560, requestTokens: 600_000 });
 ```
 */
export function admissionOf({
  capacity,
  now,
  id,
  label,
  askHeld,
  quiet = false,
  memberWindow,
  requestTokens,
}: {
  readonly capacity: MemberCapacity;
  readonly now: number;
  readonly id: string;
  readonly label: string;
  readonly askHeld: boolean;
  readonly quiet?: boolean;
  readonly memberWindow: number;
  readonly requestTokens: number;
},): Admission {
  /**
   Logger naming this decision and the pool it belongs to.
   */
  const rl = tagged({
    tag: admissionOf.name,
    l,
  },);
  if ((memberWindow > 0) && (requestTokens > memberWindow)) {
    // Neither a provider's timing nor the pool's own hold can widen a member's window, so a request
    // this member cannot hold is not sent to it at all. The stop names the member, the window it
    // reports and the request's estimated size, so a pool that answers nothing says which member was
    // left out and by how much. The member is asked again for the next request: nothing is recorded.
    rl.debug(`${id}: ${label} reports ${String(memberWindow)} tokens of window and this request is estimated at ${String(requestTokens)} tokens; trying the next member`,);
    return {
      deferMember: false,
      stop: `${label} was not asked: its window is ${String(memberWindow)} tokens and this request is estimated at ${String(requestTokens)} tokens`,
      tooLarge: true,
      retryAt: 0,
    };
  }
  /**
   Bound this member learned earlier in this session, before it refused any request for its size.
   */
  const bound = capacity.size;
  if ((bound !== undefined) && exceedsLearnedBound({
    bound,
    requestTokens,
  },)) {
    // The member itself refused a request of this size or a smaller one, so its published window is
    // more than it holds. Nothing is stored for this request: the bound is the member's own evidence
    // and outlives it.
    /**
     Size the member refused earlier, the evidence this request is measured against.
     */
    const { refusedAtTokens, } = bound;
    rl.debug(`${id}: ${label} refused a request of ${String(refusedAtTokens,)} tokens earlier this session and this request is estimated at ${String(requestTokens)} tokens; trying the next member`,);
    return {
      deferMember: false,
      stop: `${label} was not asked: it refused a request of ${String(refusedAtTokens,)} tokens earlier this session and this request is estimated at ${String(requestTokens)} tokens`,
      tooLarge: true,
      retryAt: 0,
    };
  }
  if (capacity.policyBlocked === true) {
    rl.debug(`${id}: ${label} stopped an earlier request under its content policy this session; staying with the member that answered`,);
    return {
      deferMember: false,
      stop: `${label} is not asked again this session: its content policy stopped an earlier request`,
      tooLarge: false,
      retryAt: 0,
    };
  }
  /**
   The member's own answer that its account cannot pay, or undefined when it has none.
   */
  const spent = capacity.spentQuota;
  if ((spent !== undefined) && (spent.until > now)) {
    // The member answered that the account behind it cannot pay for the request. That state ends when
    // a person or a plan change ends it, not while one request waits, so the request does not wait for
    // it: the stop names the member, what it answered and when it will be asked again, and a request
    // that finds every member in this state raises a failure a reader can act on.
    rl.debug(`${id}: ${label} answered that its quota or balance is spent and is not asked again until ${new Date(spent.until,).toISOString()}`,);
    return {
      deferMember: false,
      stop: spentQuotaStop({
        label,
        spent,
      },),
      tooLarge: false,
      retryAt: 0,
    };
  }
  if (capacity.retryAt > now) {
    rl.debug(`${id}: ${label} has a provider-reported retry window`,);
    return {
      deferMember: false,
      stop: `${label} is held until ${new Date(capacity.retryAt,).toISOString()}`,
      tooLarge: false,
      retryAt: capacity.retryAt,
    };
  }
  if ((!askHeld) && (capacity.holdUntil > now)) {
    // The provider named no time, because its request never arrived or its own serving failed: the
    // pool holds the member for a while of its own so the next request does not hand it the attempt,
    // and asks it last when nothing else can answer, so a failure no member survived still returns
    // that member's own refusal.
    rl.debug(`${id}: ${label} failed its last request and is held for ${FAILED_REQUEST_HOLD_MS} ms; asking it last`,);
    return {
      deferMember: true,
      stop: '',
      tooLarge: false,
      retryAt: 0,
    };
  }
  /**
   A refusal's own cap when one is in force, else the published ceiling an earlier refusal read.
   */
  const observed = observedCeiling({
    capacity,
    now,
  },);
  /**
   Published ceiling from an earlier refusal's reading, absent until then.
   */
  const published = capacity.evidence
    .concurrency;
  /**
   Cap this admission must stay under; unbounded when nothing has been learned yet.

   The observed cap governs alone: the refusal describes the account as it stands, while the
   published number is the plan's promise, which an exception such as NeuralWatt's pay-as-you-go
   mode overrides.
   */
  const ceiling = Number.isNaN(observed,) ? (published ?? Infinity) : observed;
  if (capacity.active < ceiling)
    return {
      deferMember: false,
      stop: '',
      tooLarge: false,
      retryAt: 0,
    };
  if ((ceiling === 0) && (!quiet)) {
    // A reading that reports no capacity excludes the member for the rest of the session, because
    // admission never dispatches it again and so no later refusal reads a fresh ceiling. The turn
    // says nothing about this when another member answers, so the record names the member, the
    // ceiling and the reading's time at a level a person reads.
    rl.info(`${id}: ${label} is excluded for the rest of this session: the reading at ${new Date(capacity.concurrencyReadAt,).toISOString()} reported a concurrency ceiling of zero`,);
  }
  rl.debug(`${id}: ${label} local concurrency reached published or observed cap ${ceiling}`,);
  return {
    deferMember: false,
    stop: ceiling === 0
      ? `${label} has a published concurrency ceiling of zero`
      : `${label} is at its local concurrency ceiling (${capacity.active} of ${ceiling} in use)`,
    tooLarge: false,
    retryAt: 0,
  };
}

//endregion One admission decision
