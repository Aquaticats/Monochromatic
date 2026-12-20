/**
 The session state one routing decision reads, and the failure raised before any member answers.
 @module
 */

import type { AllowanceCache, } from './allowance-loss-order.ts';
import type { MemberCapacity, } from './member-capacity.ts';
import {
  earliestRetryWindow,
  type ProviderRetryWindow,
  type RequestWaitBudget,
  type RequestWaitsTaken,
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
   Cached allowance-loss readings for this session, keyed by exact member label.
   */
  readonly allowanceCaches: AllowanceCache;
  /**
   Pi's own retry timing, which bounds every wait one request may take.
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
   What Pi's own retry would spend on one request, which bounds every wait this request took.
   */
  budget: RequestWaitBudget;
  /**
   What this request spent waiting before it gave up.
   */
  waited: RequestWaitsTaken;
}>;

/**
 Word the failure a pool raises when it asked nobody, naming what stands in the request's way.

 With a provider's window among the reasons, the message also says how far off the window that ends
 first is, what this request spent waiting in all, and why the pool stops rather than waiting for it:
 the run is told the one thing that can be acted on, which is when this work can be asked for again. A
 request whose reasons name no provider's timing keeps the shorter wording, because nothing there can
 end.

 @param poolId - selected pool, so the message names the selection the caller made

 @param admissionStops - named reason each member was not admitted, in the pool's order

 @param retryWindows - provider-reported windows this request could not ask a member inside

 @param budget - what Pi's own retry would spend on one request

 @param waited - what this request spent waiting before it gave up

 @returns message text naming every member's state and, where a window decided it, the wait

 @example
 ```ts
 noEligibleMemberMessage({ poolId: 'writer-pool', admissionStops: [stop], retryWindows: [window], budget, waited });
 ```
 */
export function noEligibleMemberMessage({
  poolId,
  admissionStops,
  retryWindows,
  budget,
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
    budget,
    waited,
  },)}`;
}

/**
 Say how far off the window that ends first is, what this request spent waiting, and why the pool
 stopped rather than waiting for it.

 The three shapes differ in what ended the waiting: the budget's count of waits is spent, its time is
 spent or does not reach this window, or the request never waited and this window lies beyond the whole
 budget.

 @param earliest - window that ends first among the members this request could not ask

 @param budget - what Pi's own retry would spend on one request

 @param waited - what this request spent waiting before it gave up

 @returns the sentence a reader acts on

 @example
 ```ts
 waitingSentence({ earliest: window, budget, waited });
 ```
 */
function waitingSentence({
  earliest,
  budget,
  waited,
}: {
  readonly earliest: ProviderRetryWindow;
  readonly budget: RequestWaitBudget;
  readonly waited: RequestWaitsTaken;
},): string {
  /**
   How far off the window that ends first is, as a person reads it.
   */
  const remaining = waitDuration(Math.max(
    0,
    earliest.until - Date.now(),
  ),);
  if (waited.count >= budget.waits)
    return `The window that ends first is ${earliest.label}'s, ending in ${remaining}, and this request has taken all ${String(
      budget.waits,
    )} waits Pi's own retry makes on one request, ${waitDuration(
      waited.totalMs,
    )} in all, so the pool stops here instead of holding the turn open again. Ask for this work again once that window has ended.`;
  if (waited.totalMs > 0)
    return `The window that ends first is ${earliest.label}'s, ending in ${remaining}, and this request has waited ${waitDuration(
      waited.totalMs,
    )} in all, which leaves ${waitDuration(Math.max(
      0,
      budget.totalMs - waited.totalMs,
    ),)} of the ${waitDuration(
      budget.totalMs,
    )} Pi's own retry would spend on one request, so the pool stops here instead of holding the turn open again. Ask for this work again once that window has ended.`;
  return `The window that ends first is ${earliest.label}'s, ending in ${remaining}, and the pool waits for a provider's window only while the whole request stays inside the ${waitDuration(
    budget.totalMs,
  )} Pi's own retry would spend on one request, so it stops here instead of holding the turn open. Ask for this work again once that window has ended.`;
}

//endregion The failure no member could be asked
