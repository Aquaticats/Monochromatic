/**
 Stand-in members that refuse with a provider's own retry window, for the suites that decide when one
 request waits and for how long.
 @module
 */

import {
  lazyStream,
  type AssistantMessageEventStream,
} from '@earendil-works/pi-ai';
import { labelOf, } from './member-order-fixture.ts';
import {
  immediate,
  rateLimitRefusal,
  RATE_LIMIT_STATUS,
  type MemberCall,
} from './stand-in-pi-fixture.ts';

//region One refusal that names a window

/**
 One member's 429 carrying the retry window it names.

 Stand-in shape: the `onResponse` call is made here because no installed adapter exposed a failed
 response when this fixture was written (`@earendil-works/pi-ai` dist/api/openai-completions.js called
 the hook on a successful response alone), so this covers the header path rather than a real refusal.
 The refusal text is the installed Completions adapter's own formatting (`rateLimitRefusal`).

 @param call - member request the pool made

 @param seconds - how far off the window is, as `Retry-After` states it

 @returns stream that refuses with that window

 @example
 ```ts
 heldRefusal({ call, seconds: 120 });
 ```
 */
export function heldRefusal({
  call,
  seconds,
}: {
  readonly call: MemberCall;
  readonly seconds: number
},): AssistantMessageEventStream {
  return lazyStream(
    call.model,
    async function refused() {
      /**
       The failed response this member exposes, in the shape Pi's adapter reports one.
       */
      const response = {
        status: RATE_LIMIT_STATUS,
        headers: { 'Retry-After': String(seconds,), },
      };
      /**
       Options the pool handed this member, empty when it handed none.
       */
      const { options: handed, } = call;
      /**
       The caller's own response observer, absent when the pool handed none.
       */
      const { onResponse, } = handed ?? {};
      if (onResponse !== undefined) {
        await onResponse(
          response,
          call.model,
        );
      }
      return immediate({
        model: call.model,
        errorMessage: rateLimitRefusal({ model: call.model, },),
      },);
    },
  );
}

//endregion One refusal that names a window

//region Members that hold a window once, or renew it

/**
 Hold the named members inside the window each names, once, and answer every later request.

 A member names its window on the request that teaches the pool the window, and answers once the pool
 asks it again after that window has ended, which is what tells a case that the wait really ended and
 that its member was really asked.

 @param windows - seconds of window per member label

 @returns member behaviour a fixture can play

 @example
 ```ts
 const play = holding({ [labelOf(HEAD)]: 2 });
 ```
 */
export function holding(windows: Readonly<Record<string, number>>,): (call: MemberCall,) => AssistantMessageEventStream {
  /**
   Members that have already named their window in this case.
   */
  const named = new Set<string>();
  return function play(call: MemberCall,): AssistantMessageEventStream {
    /**
     Label of the member this call reached.
     */
    const label = labelOf(call.model,);
    /**
     Seconds of window the member names, or undefined when it names none here.
     */
    const seconds = windows[label];
    /**
     Whether this member names its window on this call rather than answering.
     */
    const refuses = (seconds !== undefined) && (!named.has(label,));
    if (!refuses)
      return immediate({ model: call.model, },);
    named.add(label,);
    return heldRefusal({
      call,
      seconds,
    },);
  };
}

/**
 Refuse with a window on each of a member's first calls, then answer.

 Stand-in: a provider that renews the same window every time it is asked inside it, which is not a
 shape any refusal on this machine was captured in; the cases use it to decide what the pool does with
 a window that is renewed while the request waits, which the day of 2026-12-02 met as a hold that
 ended and was set again.

 @param windows - seconds of window per member label

 @param refusals - how many calls that member refuses before it answers; absent means it never answers

 @returns member behaviour a fixture can play

 @example
 ```ts
 const play = renewing({ windows: { [labelOf(HEAD)]: 2 }, refusals: 2 });
 ```
 */
export function renewing({
  windows,
  refusals = Number.POSITIVE_INFINITY,
}: {
  readonly windows: Readonly<Record<string, number>>;
  readonly refusals?: number
},): (call: MemberCall,) => AssistantMessageEventStream {
  /**
   How many calls each member has taken in this case.
   */
  const asked = new Map<string, number>();
  return function play(call: MemberCall,): AssistantMessageEventStream {
    /**
     Label of the member this call reached.
     */
    const label = labelOf(call.model,);
    /**
     Seconds of window the member names, or undefined when it names none here.
     */
    const seconds = windows[label];
    if (seconds === undefined)
      return immediate({ model: call.model, },);
    /**
     Calls this member has taken before this one.
     */
    const taken = asked.get(label,) ?? 0;
    asked.set(
      label,
      taken + 1,
    );
    if (taken >= refusals)
      return immediate({ model: call.model, },);
    return heldRefusal({
      call,
      seconds,
    },);
  };
}

//endregion Members that hold a window once, or renew it
