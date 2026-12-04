/**
 What one request may spend waiting out the windows a provider named: a window longer than Pi's longest
 single retry delay is waited out and the request is answered, a window renewed while the request waits
 is waited again, every member held hours or days off ends the request at once with no wait, a budget
 that is spent ends it in words naming each member and the time waited, and the request's own
 cancellation still ends a wait at once.

 Every case installs its own clock and moves it (`caseClock`), so no case waits a window out on the wall
 clock and no case compares a span it measured against a bound: what each case holds is the instant on
 the clock the pool itself reads, learned when the stand-in named the window.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import { normalizeContext, } from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { waitDuration, } from '../dist/final/node/index.mjs';
import { memberLimitsOf, paddingBelowWindow, } from './member-limits-fixture.ts';
import {
  labelOf,
  WRITER_TARGETS,
} from './member-order-fixture.ts';
import {
  askInstantsOf,
  caseClock,
  holding,
  recordingAsks,
  renewing,
} from './provider-window-fixture.ts';
import {
  collect,
  fixture,
  poolModel,
  type MemberCall,
} from './stand-in-pi-fixture.ts';

//region The members, the windows and the budget these cases use

/**
 The five writer members, in the pool's order.
 */
const [HEAD, SECOND, THIRD, FOURTH, LAST,] = WRITER_TARGETS;

/**
 Every writer member registered with the window and output limit it reports.
 */
const MEMBER_MODELS = WRITER_TARGETS.map(function each(target,) {
  return {
    ...target,
    ...memberLimitsOf(target,),
  };
},);

/**
 Seconds the window stands off in these cases.

 Stand-in: a provider's window is the provider's, and these cases move it to a length a suite can
 measure. The relation the day of 2026-12-02 met is the one that matters here, and `CEILING_MS` keeps
 it: the window outlasts Pi's longest single retry delay.
 */
const WINDOW_SECONDS = 2;

/**
 Longest wait one retry of these cases may take: below the window above, so a window outlasts one delay
 and only a budget of several waits can cover it.
 */
const CEILING_MS = 1_000;

/**
 Tries Pi's retry policy reports where the budget must cover one window, and a little more.
 */
const ONE_WINDOW_TRIES = 3;

/**
 Gap one case plants between the request that teaches the pool its windows and the request that waits
 one out, standing for the pause a loaded host takes between two requests.

The control this case replaced allowed 100 ms of such a pause and went red on a host loaded enough to
spend more; this gap is five times that allowance, so a control that measured the wait as a span from
its own start would still be short of the window, and the instant the window was learned is the only
thing that answers it.
 */
const TEACHING_GAP_MS = 500;

/**
 Tries Pi's retry policy reports where the budget must cover a window renewed while the request waited.
 */
const RENEWED_TRIES = 5;

/**
 Tries a request reports when the case must teach the pool its windows without waiting for any: a host
 that turned Pi's retry off.
 */
const NO_TRIES = 0;

/**
 Pi's retry policy the stand-in host reports, in one object that a case changes between requests.

 The pool reads Pi's settings again each time it decides a wait, so a case teaches the pool its windows
 on a request whose policy allows no wait at all, then reports the budget the case is about. That is how
 a case starts from the state the day of 2026-12-02 met, where every member's window was already
 learned, without spending real minutes teaching it.

 Stand-in for Pi's effective settings, not a measurement.
 */
function policyAllowing(tries: number,): { retry: { maxAgentDelayMs: number; maxRetries: number } } {
  return {
    retry: {
      maxAgentDelayMs: CEILING_MS,
      maxRetries: tries,
    },
  };
}

/**
 Seconds a window stands off when the case needs it to outlast every budget here: the subscription
 renewal the sighting's head member named, which no retry of a request outlasts.

 Stand-in: no refusal on this machine named this number for an inference window; it puts a member out
 of reach of any wait.
 */
const FAR_WINDOW_SECONDS = 18 * 24 * 60 * 60;

/**
 Every member held for the window above, so the window that ends first is the head's.
 */
const EVERY_MEMBER_ONE_WINDOW_OFF = {
  [labelOf(HEAD,)]: WINDOW_SECONDS,
  [labelOf(SECOND,)]: WINDOW_SECONDS,
  [labelOf(THIRD,)]: WINDOW_SECONDS,
  [labelOf(FOURTH,)]: WINDOW_SECONDS,
  [labelOf(LAST,)]: WINDOW_SECONDS,
};

/**
 Every member held for the far window, so no member can be asked inside any budget.
 */
const EVERY_MEMBER_FAR_OFF = {
  [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
  [labelOf(SECOND,)]: FAR_WINDOW_SECONDS,
  [labelOf(THIRD,)]: FAR_WINDOW_SECONDS,
  [labelOf(FOURTH,)]: FAR_WINDOW_SECONDS,
  [labelOf(LAST,)]: FAR_WINDOW_SECONDS,
};

/**
 The wait a window of `WINDOW_SECONDS` costs, as the pool writes an amount of time.
 */
const WINDOW_AS_WRITTEN = waitDuration(WINDOW_SECONDS * 1_000,);

/**
 Windows every writer member reports, which the request below must stay under.
 */
const MEMBER_WINDOWS = WRITER_TARGETS.map(target => memberLimitsOf(target,).contextWindow,);

/**
 Shortest member window these cases keep their request below, so every member's own window holds it and
 no case is decided by a size instead of a hold.
 */
const SMALLEST_MEMBER_WINDOW = Math.min(...MEMBER_WINDOWS,);

/**
 A request every registered member's window can hold, so each case is about a hold rather than a size.
 */
const REQUEST = normalizeContext({
  messages: [
    {
      role: 'system',
      content: 'Fixture system instruction',
      timestamp: 0,
    },
    {
      role: 'user',
      content: paddingBelowWindow(SMALLEST_MEMBER_WINDOW,),
      timestamp: 0,
    },
  ],
},);

//endregion The members, the windows and the budget these cases use

//region What one request asked

/**
 The members one fixture asked, in the order it asked them, as the pool names them.

 @param calls - member requests the fixture captured

 @returns one label per request, in order

 @example
 ```ts
 askedLabels({ calls }); // ['neuralwatt/deepseek-v4.1-flash-flex']
 ```
 */
function askedLabels(calls: readonly MemberCall[],): string[] {
  return calls.map(call => labelOf(call.model,),);
}

/**
 The first argument one console call carried, which is the line the pool wrote.

 @param call - one recorded console call

 @returns that argument, as a value of unknown type

 @example
 ```ts
 firstArgumentOf(info.getCalls().at(0,));
 ```
 */
function firstArgumentOf(call: { readonly args: readonly unknown[]; },): unknown {
  return call.args.at(0,);
}

/**
 The lines the pool logged about waiting, apart from anything else it logged.

 @param logged - every console argument the pool wrote during one request

 @returns the wait lines, in order

 @example
 ```ts
 waitLines(logged); // ['writer-pool: every member able to hold this request is inside a provider-reported window; waiting 2.0 seconds for …']
 ```
 */
function waitLines(logged: readonly unknown[],): string[] {
  /**
   Lines this filter reads: only text can name a window.
   */
  const text = logged.filter((line,): line is string => (typeof line) === 'string',);
  return text.filter(line => line.includes('inside a provider-reported window',),);
}

//endregion What one request asked

//region The cases

await describe({
  name: 'a request whose able members are all inside a provider-reported window',
  // Each case installs a fake clock, so every case that reads or moves the process's time sits under
  // one sequential ancestor (`AGENTS.md` rule `SUF`,
  // `.agents/skills/testing-practices/SKILL.md`).
  concurrency: 1,
  children: [
    //region A window Pi's own retry would not have waited

    it({
      name: 'waits out a window longer than Pi’s longest retry delay, and the request is answered',
      fn: async function beyondOneDelay(ctx,) {
        const clock = caseClock(ctx,);
        const policy = policyAllowing(NO_TRIES,);
        /**
         Member behaviour, and the instant of each request on the clock the pool itself reads.
         */
        const asked = recordingAsks({
          clock,
          play: holding(EVERY_MEMBER_ONE_WINDOW_OFF,),
        },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: asked.play,
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        // The request that taught the pool each window, on a policy that allows no wait.
        const taught = await collect(provider.streamSimple(model, REQUEST, options,),);
        expect(taught.result.stopReason,).toBe('error',);
        expect(askedLabels(calls,),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        /**
         Instant the head named its window at, which is when the window it named started running.
         */
        const learnedAt = askInstantsOf({
          asks: asked.asks,
          label: labelOf(HEAD,),
        },).at(0,) ?? 0;
        // The gap a loaded host takes between the request that teaches the window and the request that
        // waits it out: the window the stand-in named is already running when the second request starts.
        // No timer is pending here, so the gap moves the clock without firing one.
        clock.skip(TEACHING_GAP_MS,);
        policy.retry.maxRetries = ONE_WINDOW_TRIES;
        /**
         Instant the second request started at.
         */
        const startedAt = clock.now();
        const pending = collect(provider.streamSimple(model, REQUEST, options,),);
        // Let the request reach its wait, then move this case's clock to the instant the head's window
        // ends, counted from the instant the stand-in learned it: the wait ends there, so the member is
        // asked there and not a millisecond later.
        await clock.settle();
        await clock.advance((learnedAt + (WINDOW_SECONDS * 1_000)) - clock.now(),);
        const answered = await pending;
        // This case's own control: the window outlasts one delay of Pi's retry, so a pool bounded by one
        // delay could not have waited for it at all.
        expect(WINDOW_SECONDS * 1_000,).toBeGreaterThan(CEILING_MS,);
        // The head's window ends first and the head answers: the request was answered after the wait.
        const askedAfter = askedLabels(calls,)
          .slice(WRITER_TARGETS.length,);
        expect(askedAfter.at(0,),).toBe(labelOf(HEAD,),);
        expect(answered.result.stopReason,).toBe('stop',);
        expect(answered.result.provider,).toBe(HEAD.provider,);
        /**
         Instants the head was asked at, in order: once by the request that taught the pool its window,
         and once by the request that waited it out.
         */
        const headAt = askInstantsOf({
          asks: asked.asks,
          label: labelOf(HEAD,),
        },);
        /**
         Instant the head was asked again at, on the clock the pool reads.
         */
        const answeredAt = headAt.at(1,) ?? 0;
        // The member was asked once its window had ended, counted from the instant the stand-in named
        // it, and not from the instant this request started.
        expect(answeredAt,).toBe(learnedAt + (WINDOW_SECONDS * 1_000),);
        // Which is why the span from this request's start is shorter than the window by exactly the gap:
        // the bound a control that measured that span used to hold (the window less its own allowance)
        // rejects this case, and the instant the window was learned is what holds it.
        expect(answeredAt - startedAt,).toBe((WINDOW_SECONDS * 1_000) - TEACHING_GAP_MS,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'waits again for a window renewed while it waited, and then the request is answered',
      fn: async function renewed(ctx,) {
        const clock = caseClock(ctx,);
        const policy = policyAllowing(NO_TRIES,);
        /**
         Member behaviour, and the instant of each request on the clock the pool itself reads.
         */
        const asked = recordingAsks({
          clock,
          // Each member renews its window once and answers the third time it is asked.
          play: renewing({
            windows: EVERY_MEMBER_ONE_WINDOW_OFF,
            refusals: 2,
          },),
        },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: asked.play,
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        /**
         Instant the head named its window at, which is when the first window started running.
         */
        const learnedAt = askInstantsOf({
          asks: asked.asks,
          label: labelOf(HEAD,),
        },).at(0,) ?? 0;
        // The same gap a loaded host takes, so the second request starts after its window has begun.
        clock.skip(TEACHING_GAP_MS,);
        policy.retry.maxRetries = RENEWED_TRIES;
        const pending = collect(provider.streamSimple(model, REQUEST, options,),);
        // Move this case's clock to the instant each window ends, one window at a time, counted from the
        // instant the stand-in learned the first: the wait the renewed window set ends one window's span
        // after the one it replaced, whichever instant that request started at.
        await clock.settle();
        await clock.advance((learnedAt + (WINDOW_SECONDS * 1_000)) - clock.now(),);
        await clock.advance(WINDOW_SECONDS * 1_000,);
        const answered = await pending;
        expect(answered.result.stopReason,).toBe('stop',);
        expect(answered.result.provider,).toBe(HEAD.provider,);
        /**
         Instants the head was asked at, in order: the request that taught it the window, then one for
         each wait this case's request takes.
         */
        const headAt = askInstantsOf({
          asks: asked.asks,
          label: labelOf(HEAD,),
        },);
        // Two windows were waited out, the renewed one too: each ended one window's span after the one it
        // replaced had ended, counted from the instant that window was learned.
        expect(headAt.slice(1,),).toEqual([
          learnedAt + (WINDOW_SECONDS * 1_000),
          learnedAt + (2 * WINDOW_SECONDS * 1_000),
        ],);
        // The head was asked after each wait: it refused inside the first window, then refused again
        // inside the renewed one, then answered.
        const headCalls = askedLabels(calls,)
          .filter(label => label === labelOf(HEAD,),);
        expect(headCalls.length,).toBeGreaterThanOrEqual(3,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'says one line for each wait it takes, naming the member and how far off its window is',
      fn: async function oneLinePerWait(ctx,) {
        const clock = caseClock(ctx,);
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        /**
         The play the stand-in members answer with, shared by both requests so each member renews its
         window once.
         */
        const play = renewing({
          windows: EVERY_MEMBER_ONE_WINDOW_OFF,
          refusals: 2,
        },);
        const { provider, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play,
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        info.resetHistory();
        policy.retry.maxRetries = RENEWED_TRIES;
        const pending = collect(provider.streamSimple(model, REQUEST, options,),);
        // Two windows are waited out, each on this case's own clock, one after the other.
        await clock.settle();
        await clock.advance(WINDOW_SECONDS * 1_000,);
        await clock.advance(WINDOW_SECONDS * 1_000,);
        await pending;
        // The console sink emits on a later turn than the request resolves.
        await setImmediate();
        /**
         Wait lines this request produced.
         */
        const waits = waitLines(info.getCalls()
          .map(firstArgumentOf,),);
        // The renewed window is waited out too, and each wait is a line of its own.
        expect(waits.length,).toBeGreaterThanOrEqual(2,);
        for (const line of waits) {
          expect(line,).toContain(labelOf(HEAD,),);
          expect(line,).toContain(WINDOW_AS_WRITTEN,);
          expect(line.includes('\n',),).toBe(false,);
        }
      },
      timeout: 30_000,
    },),

    //endregion A window Pi's own retry would not have waited

    //region A window no budget can reach

    it({
      name: 'ends at once, with no wait, when every member is held hours or days off',
      fn: async function farOff(ctx,) {
        const clock = caseClock(ctx,);
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: holding(EVERY_MEMBER_FAR_OFF,),
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        info.resetHistory();
        policy.retry.maxRetries = RENEWED_TRIES;
        /**
         Instant this case's clock read when the second request started.
         */
        const startedAt = clock.now();
        const pending = collect(provider.streamSimple(model, REQUEST, options,),);
        await clock.settle();
        const gaveUp = await pending;
        // The request ended with this case's clock where it stood: no wait of any length was taken.
        expect(clock.now(),).toBe(startedAt,);
        await setImmediate();
        /**
         Message the run is left with, which a person reads instead of the code.
         */
        const message = gaveUp.result.errorMessage ?? '';
        /**
         Wait lines this request produced, which must be none.
         */
        const waits = waitLines(info.getCalls()
          .map(firstArgumentOf,),);
        expect(waits,).toEqual([],);
        // Nobody was asked a second time: the window that ends first is out of every budget here.
        expect(askedLabels(calls,),).toHaveLength(WRITER_TARGETS.length,);
        expect(gaveUp.result.stopReason,).toBe('error',);
        // Every member is named, as this failure always named them, with the window that ends first.
        for (const target of WRITER_TARGETS)
          expect(message,).toContain(`${labelOf(target,)} is held until`,);
        expect(message,).toContain(`The window that ends first is ${labelOf(HEAD,)}'s, ending in 18.0 days`,);
        expect(message,).toContain('so it stops here instead of holding the turn open.',);
        expect(message,).toContain('Ask for this work again once that window has ended.',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ends with the failure that names each member and the time waited when the budget is spent',
      fn: async function spent(ctx,) {
        const clock = caseClock(ctx,);
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          // No member ever answers: every window the pool waits out is renewed.
          play: renewing({ windows: EVERY_MEMBER_ONE_WINDOW_OFF, },),
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        info.resetHistory();
        policy.retry.maxRetries = ONE_WINDOW_TRIES;
        const pending = collect(provider.streamSimple(model, REQUEST, options,),);
        // One whole window is moved, which is the one wait this budget covers.
        await clock.settle();
        await clock.advance(WINDOW_SECONDS * 1_000,);
        const gaveUp = await pending;
        await setImmediate();
        /**
         Message the run is left with, which a reader acts on.
         */
        const message = gaveUp.result.errorMessage ?? '';
        /**
         Wait lines this request produced: the one wait its budget covered.
         */
        const waits = waitLines(info.getCalls()
          .map(firstArgumentOf,),);
        expect(waits,).toHaveLength(1,);
        expect(gaveUp.result.stopReason,).toBe('error',);
        expect(message,).toContain('There is no eligible writer-pool member:',);
        for (const target of WRITER_TARGETS)
          expect(message,).toContain(labelOf(target,),);
        // The window that stands in the way now, and what this request spent on the one it waited out.
        expect(message,).toContain(`The window that ends first is ${labelOf(HEAD,)}'s, ending in ${WINDOW_AS_WRITTEN}`,);
        expect(message,).toContain(`this request has waited ${WINDOW_AS_WRITTEN} in all`,);
        expect(message,).toContain('Ask for this work again once that window has ended.',);
        // The request asked every member once on the teaching request and every member once after its
        // wait, and gave up rather than spend a second window it could not afford.
        expect(askedLabels(calls,),).toHaveLength(2 * WRITER_TARGETS.length,);
      },
      timeout: 30_000,
    },),

    //endregion A window no budget can reach

    //region The request's own cancellation

    it({
      name: 'ends its wait at once when the request is cancelled',
      fn: async function cancelled(ctx,) {
        const clock = caseClock(ctx,);
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        const play = holding(EVERY_MEMBER_ONE_WINDOW_OFF,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play,
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        info.resetHistory();
        policy.retry.maxRetries = ONE_WINDOW_TRIES;
        /**
         Cancellation of the request whose wait this case ends.
         */
        const cancellation = new AbortController();
        /**
         Instant this case's clock read when it cancelled the request.
         */
        const cancelledAt = clock.now();
        /**
         Request waiting on the window that ends first, which is a whole window off, so the case ends it
         long before the window does.
         */
        const waiting = collect(provider.streamSimple(model, REQUEST, {
          ...options,
          signal: cancellation.signal,
        },),);
        // Let the request reach its wait on this clock, which the case then leaves where it stands: only
        // the cancellation can end that wait before the window does.
        await clock.settle();
        cancellation.abort();
        const ended = await waiting;
        await setImmediate();
        /**
         Wait lines this request produced, which show the wait the cancellation ended was taken.
         */
        const waits = waitLines(info.getCalls()
          .map(firstArgumentOf,),);
        expect(waits,).toHaveLength(1,);
        expect(ended.result.stopReason,).toBe('aborted',);
        // The window this request waited for had not ended: the case cancelled inside it, and no tick of
        // this case's clock was needed for the wait to end.
        expect(clock.now(),).toBe(cancelledAt,);
        expect(clock.now(),).toBeLessThan((cancelledAt + (WINDOW_SECONDS * 1_000)) - 1,);
        // The cancelled member was never asked: the cancellation ended the wait, not the window.
        expect(askedLabels(calls,),).toHaveLength(WRITER_TARGETS.length,);
      },
      timeout: 30_000,
    },),

    //endregion The request's own cancellation
  ],
},);

//endregion The cases
