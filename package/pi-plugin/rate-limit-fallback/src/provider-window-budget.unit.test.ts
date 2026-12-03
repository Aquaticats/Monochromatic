/**
 What one request may spend waiting out the windows a provider named: a window longer than Pi's longest
 single retry delay is waited out and the request is answered, a window renewed while the request waits
 is waited again, every member held hours or days off ends the request at once with no wait, a budget
 that is spent ends it in words naming each member and the time waited, and the request's own
 cancellation still ends a wait at once.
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
  holding,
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
 The four writer members, in the pool's order.
 */
const [HEAD, SECOND, THIRD, LAST,] = WRITER_TARGETS;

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

The old control allowed 100 ms of it and went red on a host loaded enough to take longer; this case
plants a gap well over that allowance so the control that reads the wait from the learned instant is
shown to hold where the one that measured a span does not.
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
  [labelOf(LAST,)]: WINDOW_SECONDS,
};

/**
 Every member held for the far window, so no member can be asked inside any budget.
 */
const EVERY_MEMBER_FAR_OFF = {
  [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
  [labelOf(SECOND,)]: FAR_WINDOW_SECONDS,
  [labelOf(THIRD,)]: FAR_WINDOW_SECONDS,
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
  // The clock is the process's and these cases measure real waits, so every reader and writer of shared
  // state sits under one sequential ancestor (`AGENTS.md` rule `SUF`,
  // `.agents/skills/testing-practices/SKILL.md`).
  concurrency: 1,
  children: [
    //region A window Pi's own retry would not have waited

    it({
      name: 'waits out a window longer than Pi’s longest retry delay, and the request is answered',
      fn: async function beyondOneDelay() {
        const policy = policyAllowing(NO_TRIES,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: holding(EVERY_MEMBER_ONE_WINDOW_OFF,),
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        // The request that taught the pool each window, on a policy that allows no wait.
        const taught = await collect(provider.streamSimple(model, REQUEST, options,),);
        expect(taught.result.stopReason,).toBe('error',);
        expect(askedLabels(calls,),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        // The gap a loaded host takes between the request that teaches the window and the request that
        // waits it out: the window the stand-in named is already running when the second request starts.
        await new Promise(function waitOutTheGap(resolve,) {
          setTimeout(resolve, TEACHING_GAP_MS,);
        },);
        policy.retry.maxRetries = ONE_WINDOW_TRIES;
        /**
         Time the second request took, which the window that ends first sets.
         */
        const startedAt = performance.now();
        const asked = await collect(provider.streamSimple(model, REQUEST, options,),);
        /**
         Wait this request took, measured on the case's own clock rather than assumed.
         */
        const elapsedMs = performance.now() - startedAt;
        // This case's own control: the window outlasts one delay of Pi's retry, so a pool bounded by one
        // delay could not have waited for it at all.
        expect(WINDOW_SECONDS * 1_000,).toBeGreaterThan(CEILING_MS,);
        // The head's window ends first and the head answers: the request was answered after the wait.
        const askedAfter = askedLabels(calls,)
          .slice(WRITER_TARGETS.length,);
        expect(askedAfter.at(0,),).toBe(labelOf(HEAD,),);
        expect(asked.result.stopReason,).toBe('stop',);
        expect(asked.result.provider,).toBe(HEAD.provider,);
        expect(elapsedMs,).toBeGreaterThanOrEqual((WINDOW_SECONDS * 1_000) - 100,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'waits again for a window renewed while it waited, and then the request is answered',
      fn: async function renewed() {
        const policy = policyAllowing(NO_TRIES,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          // Each member renews its window once and answers the third time it is asked.
          play: renewing({
            windows: EVERY_MEMBER_ONE_WINDOW_OFF,
            refusals: 2,
          },),
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        policy.retry.maxRetries = RENEWED_TRIES;
        /**
         Time the second request took, which two windows set and one would not.
         */
        const startedAt = performance.now();
        const asked = await collect(provider.streamSimple(model, REQUEST, options,),);
        /**
         Wait the renewed-window request took, measured on the case's own clock.
         */
        const elapsedMs = performance.now() - startedAt;
        expect(asked.result.stopReason,).toBe('stop',);
        expect(asked.result.provider,).toBe(HEAD.provider,);
        // Two windows were waited out: the renewed one too, which is what the day's runs stopped at.
        expect(elapsedMs,).toBeGreaterThanOrEqual((2 * WINDOW_SECONDS * 1_000) - 100,);
        // The head was asked after each wait: it refused inside the first window, then answered.
        const headCalls = askedLabels(calls,)
          .filter(label => label === labelOf(HEAD,),);
        expect(headCalls.length,).toBeGreaterThanOrEqual(3,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'says one line for each wait it takes, naming the member and how far off its window is',
      fn: async function oneLinePerWait(ctx,) {
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        const { provider, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: renewing({
            windows: EVERY_MEMBER_ONE_WINDOW_OFF,
            refusals: 2,
          },),
        },);
        const model = poolModel({
          provider,
          id: 'writer-pool',
        },);
        await collect(provider.streamSimple(model, REQUEST, options,),);
        info.resetHistory();
        policy.retry.maxRetries = RENEWED_TRIES;
        await collect(provider.streamSimple(model, REQUEST, options,),);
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
        const gaveUp = await collect(provider.streamSimple(model, REQUEST, options,),);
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
        const gaveUp = await collect(provider.streamSimple(model, REQUEST, options,),);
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
        const info = ctx.sinon.stub(console, 'info',);
        const policy = policyAllowing(NO_TRIES,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: policy,
          play: holding(EVERY_MEMBER_ONE_WINDOW_OFF,),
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
         Time the cancelled request took, measured on this case's own clock.
         */
        const startedAt = performance.now();
        /**
         Request waiting on the window that ends first, which is a whole window off, so the case ends it
         long before the window does.
         */
        const waiting = collect(provider.streamSimple(model, REQUEST, {
          ...options,
          signal: cancellation.signal,
        },),);
        await new Promise(function settle(resolve,) {
          setTimeout(resolve, 100,);
        },);
        cancellation.abort();
        const ended = await waiting;
        /**
         Wait the cancelled request took before it ended.
         */
        const elapsedMs = performance.now() - startedAt;
        await setImmediate();
        /**
         Wait lines this request produced, which show the wait the cancellation ended was taken.
         */
        const waits = waitLines(info.getCalls()
          .map(firstArgumentOf,),);
        expect(waits,).toHaveLength(1,);
        expect(ended.result.stopReason,).toBe('aborted',);
        expect(elapsedMs,).toBeLessThan(WINDOW_SECONDS * 1_000,);
        // The cancelled member was never asked: the cancellation ended the wait, not the window.
        expect(askedLabels(calls,),).toHaveLength(WRITER_TARGETS.length,);
      },
      timeout: 30_000,
    },),

    //endregion The request's own cancellation
  ],
},);

//endregion The cases
