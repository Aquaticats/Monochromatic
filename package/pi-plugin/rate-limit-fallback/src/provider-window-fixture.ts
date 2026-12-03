/**
 Stand-in members that refuse with a provider's own retry window, for the suites that decide when one
 request waits and for how long.
 @module
 */

import {
  lazyStream,
  type AssistantMessageEventStream,
} from '@earendil-works/pi-ai';
import type { TestContext, } from '@monochromatic-dev/test-harness-core/ts';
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

//region The clock a case drives

/**
 A clock a case moves itself, standing where the process's timers and wall clock stood.

 A wait of this package is Pi's `sleep`, which sets a timer, and every instant it reads is the process's
 `Date.now`; a case that replaces both moves the wait's own time instead of waiting it out while a
 loaded host decides how long the wait looks (`AGENTS.md` rule `SUF`). It starts where the process's own
 clock stood, so a sink that names a folder by the day still writes that day's folder.
 */
export type CaseClock = Readonly<{
  /**
   Instant this clock stands at.
   */
  now: () => number;
  /**
   Let the request just started run until it waits on this clock, without moving it.
   */
  settle: () => Promise<void>;
  /**
   Move this clock on by a span, firing every timer it reaches on the way.
   */
  advance: (spanMs: number) => Promise<void>;
  /**
   Move this clock on by a span without firing any timer, as time passing while no wait is pending does.
   */
  skip: (spanMs: number) => void;
}>;

/**
 Install the clock a case moves itself, in the sandbox that restores it when the case ends.

 Only `setTimeout`, `clearTimeout` and `Date` are replaced: a timer this case did not make, such as the
 harness's own deadline, is a native one, and `shouldClearNativeTimers` hands its clear to the real
 function instead of leaving it running (`ledger B837`).

 @param ctx - case context, whose sandbox owns the install

 @returns the clock, and the two moves a case makes on it

 @example
 ```ts
 const clock = caseClock(ctx);
 await clock.settle();
 await clock.advance(2_000);
 ```
 */
export function caseClock(ctx: TestContext,): CaseClock {
  /**
   Where the process's clock stood when the case started, which is where its own clock starts.
   */
  const startedAt = Date.now();
  /**
   Clock the sandbox restores when this case ends, installed over the timers and the wall clock.
   */
  const clock = ctx.sinon
    .useFakeTimers({
      now: startedAt,
      toFake: [
        'setTimeout',
        'clearTimeout',
        'Date',
      ],
      shouldClearNativeTimers: true,
    },);
  return {
    now: function instant(): number {
      return clock.now;
    },
    async settle(): Promise<void> {
      // The request reaches its wait through promises alone, so draining them at an unmoved instant is
      // all it takes; a case that cannot reach the wait here fails on the instants it reads after.
      await clock.tickAsync(0,);
    },
    async advance(spanMs: number,): Promise<void> {
      await clock.tickAsync(spanMs,);
    },
    skip(spanMs: number,): void {
      // A timer armed by something this clock did not make, such as the harness's own deadline for this
      // case, must not fire because a case moved its own clock on between two requests.
      clock.setSystemTime(clock.now + spanMs,);
    },
  };
}

//endregion The clock a case drives

//region The instants a case's members were asked at

/**
 One member request with the instant the case's own clock read when it reached the member.
 */
export type CaseAsk = Readonly<{
  /**
   Exact provider and model the request reached, as the suite labels it.
   */
  label: string;
  /**
   Instant the case's clock read when that request reached the member.
   */
  at: number;
}>;

/**
 Record the instant of each member request on the clock the case moves itself.

 A case holds the wait a member's window set against the instant that window was learned, so the instant
 each ask happened at is the only reading it needs, and it is taken from the same clock the pool reads
 rather than from the process's (`AGENTS.md` rule `SUF`).

 @param clock - clock the case moves

 @param play - member behaviour the request meets

 @returns the behaviour to hand the fixture, and the asks it recorded, in order

 @example
 ```ts
 const asked = recordingAsks({ clock, play: holding(windows) });
 const host = await fixture({ extension, models, play: asked.play });
 ```
 */
export function recordingAsks({
  clock,
  play,
}: {
  readonly clock: CaseClock;
  readonly play: (call: MemberCall,) => AssistantMessageEventStream;
},): Readonly<{
  play: (call: MemberCall,) => AssistantMessageEventStream;
  asks: CaseAsk[];
}> {
  /**
   Asks this behaviour recorded, in the order the pool made them.
   */
  const asks: CaseAsk[] = [];
  return {
    asks,
    play(call: MemberCall,): AssistantMessageEventStream {
      asks.push({
        label: labelOf(call.model,),
        at: clock.now(),
      },);
      return play(call,);
    },
  };
}

/**
 The instants one member was asked at, in the order the pool asked it.

 @param asks - asks one case recorded

 @param label - exact provider and model to collect

 @returns that member's instants, in order

 @example
 ```ts
 askInstantsOf({ asks: asked.asks, label: labelOf(HEAD) });
 ```
 */
export function askInstantsOf({
  asks,
  label,
}: {
  readonly asks: readonly CaseAsk[];
  readonly label: string;
},): number[] {
  /**
   Instants this member was asked at, in order.
   */
  const instants: number[] = [];
  for (const ask of asks) {
    if (ask.label === label)
      instants.push(ask.at,);
  }
  return instants;
}

//endregion The instants a case's members were asked at
