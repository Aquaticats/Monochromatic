/**
 The session state one routing decision reads, and the failure raised before any member answers.
 @module
 */

import type { MemberCapacity, } from './member-capacity.ts';
import {
  earliestRetryWindow,
  type ProviderRetryWindow,
  type RetryWaitsOwner,
  waitDuration,
} from './provider-window-wait.ts';
import type { RoutingRegistry, } from './quota-endpoints.ts';

//region Session state and routing errors

/**
 Session-scoped registry and the retry evidence collected from it.
 */
export type RoutingSession = {
  /**
   Registry supplied by Pi, not by a credential loader.
   */
  readonly registry: RoutingRegistry;
  /**
   Capacity and reset evidence keyed by exact physical model.
   */
  readonly members: Map<string, MemberCapacity>;
  /**
   Pi's own retry timing, which bounds the one wait a request may take.
   */
  readonly waits: RetryWaitsOwner;
};

/**
 Failure before any member could produce a terminal event.
 */
export class PoolDispatchError extends Error {
  /**
   Distinguishes pool dispatch failures from errors raised by member adapters.
   */
  override readonly name = 'PoolDispatchError';
}

//endregion Session state and routing errors

//region The failure no member could be asked

/**
 What one request recorded when it found no member it could ask.
 */
export type NoEligibleMemberFacts = Readonly<{
  /**
   Pool whose members were passed over, so the message names the selection the caller made.
   */
  poolId: string;
  /**
   Named reason each member was not admitted, in the pool's order.
   */
  admissionStops: readonly string[];
  /**
   Provider-reported windows this request recorded, one per member it passed over for one.
   */
  retryWindows: readonly ProviderRetryWindow[];
  /**
   Longest wait Pi's own retry takes between two tries of one request, in milliseconds.
   */
  ceilingMs: number;
  /**
   Whether this request already waited out the window that ended first before it gave up.
   */
  waited: boolean;
}>;

/**
 Word the failure a pool raises when it asked nobody, naming what stands in the request's way.

 With a provider's window among the reasons, the message also says how far off the window that ends
 first is, why the pool stops rather than waiting for it, and what a person can do next: the run is
 told the one thing that can be acted on, which is when this work can be asked for again. A request
 whose reasons name no provider's timing keeps the shorter wording, because nothing there can end.

 @param poolId - selected pool, so the message names the selection the caller made

 @param admissionStops - named reason each member was not admitted, in the pool's order

 @param retryWindows - provider-reported windows this request could not ask a member inside

 @param ceilingMs - longest wait Pi's own retry takes between two tries of one request

 @param waited - whether this request already waited out the window that ended first

 @returns message text naming every member's state and, where a window decided it, the wait

 @example
 ```ts
 noEligibleMemberMessage({ poolId: 'writer-pool', admissionStops: [stop], retryWindows: [window], ceilingMs: 60_000, waited: false });
 ```
 */
export function noEligibleMemberMessage({
  poolId,
  admissionStops,
  retryWindows,
  ceilingMs,
  waited,
}: NoEligibleMemberFacts,): string {
  /**
   Every member's own state, as the single sentence this failure has always carried.
   */
  const stopped = `There is no eligible ${poolId} member: ${admissionStops.join('; ',)}.`;
  /**
   Window that ends first, whose end is what a reader can wait for, as a list of one or none.
   */
  const [earliest,] = earliestRetryWindow(retryWindows,);
  if (earliest === undefined)
    return stopped;
  return `${stopped} ${waitingSentence({
    earliest,
    ceilingMs,
    waited,
  },)}`;
}

/**
 Say how far off the window that ends first is, why the pool stopped rather than waiting for it, and
 what a person can do next.

 The two shapes differ in why waiting stopped: the window outlasts the longest wait Pi's own retry
 takes, or this request had already waited its one window out and the pool does not hold a turn for a
 second one.

 @param earliest - window that ends first among the members this request could not ask

 @param ceilingMs - longest wait Pi's own retry takes between two tries of one request

 @param waited - whether this request already waited out a window before it gave up

 @returns the sentence a reader acts on

 @example
 ```ts
 waitingSentence({ earliest: window, ceilingMs: 60_000, waited: false });
 ```
 */
function waitingSentence({
  earliest,
  ceilingMs,
  waited,
}: {
  readonly earliest: ProviderRetryWindow;
  readonly ceilingMs: number;
  readonly waited: boolean;
},): string {
  /**
   How far off the window that ends first is, as a person reads it.
   */
  const remaining = waitDuration(Math.max(
    0,
    earliest.until - Date.now(),
  ),);
  if (waited)
    return `This request already waited out the window that ended first, and the window that ends first now is ${earliest.label}'s, ending in ${remaining}; the pool waits once for a request, so it stops here instead of holding the turn open again. Ask for this work again once that window has ended.`;
  return `The window that ends first is ${earliest.label}'s, ending in ${remaining}, and the pool waits for a provider's window only while it ends within the ${String(
    ceilingMs,
  )} ms Pi's own retry waits between two tries of one request, so it stops here instead of holding the turn open. Ask for this work again once that window has ended.`;
}

//endregion The failure no member could be asked
