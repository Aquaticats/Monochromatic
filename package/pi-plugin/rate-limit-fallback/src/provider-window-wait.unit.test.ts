/**
 A request whose every able member is inside a provider-reported retry window waits for the window that
 ends first, then asks that member, instead of ending the run on a failure Pi never repeats.

 Every case that waits installs its own clock and moves it (`caseClock`), so no case waits a window out on
 the wall clock and no case compares a span it measured against a bound: what each case holds is the
 instant, on the clock the pool itself reads, that the member whose window ended was asked at.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  normalizeContext,
  type Api,
  type Model,
  type TranscriptContext,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { FAILED_REQUEST_HOLD_MS, requestWaitBudget, waitDuration, } from '../dist/final/node/index.mjs';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  memberLimitsOf,
  paddingAboveWindow,
  paddingBelowWindow,
} from './member-limits-fixture.ts';
import {
  askInstantsOf,
  caseClock,
  holding,
  recordingAsks,
} from './provider-window-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  poolModel,
} from './stand-in-pi-fixture.ts';
import { REFUSED_CONNECTION, } from './transport-failure-fixture.ts';

//region The members and the requests these cases use

/**
 The five writer members of the pool's order: the head, the member the large request outgrows, and the
 three members that were seconds from being asked again in the sighting.
 */
const [HEAD, SECOND, THIRD, FOURTH, LAST,] = WRITER_TARGETS;

/**
 Window the second member reports, which the large request of these cases outgrows.
 */
const SECOND_LIMITS = memberLimitsOf(SECOND,);

/**
 Window the last member reports, the pool's largest.
 */
const LAST_LIMITS = memberLimitsOf(LAST,);

/**
 Every writer member registered with the window and output limit it reports, so one too-small member is
 passed over for size while the others are held.
 */
const MEMBER_MODELS: readonly Model<Api>[] = WRITER_TARGETS.map(function each(target,) {
  return {
    ...target,
    ...memberLimitsOf(target,),
  };
},);

/**
 System message every request of these cases opens with.

 Made up: it stands for no program's output.
 */
const FIXTURE_SYSTEM_TEXT = 'Fixture system instruction';

/**
 Request carrying the given padding, with a system message in front of it.

 @param padding - user text whose length sets the request's estimated size

 @returns normalized transcript, as Pi hands it to a provider

 @example
 ```ts
 requestCarrying(paddingAboveWindow(524_288));
 ```
 */
function requestCarrying(padding: string,): TranscriptContext {
  return normalizeContext({
    messages: [
      {
        role: 'system',
        content: FIXTURE_SYSTEM_TEXT,
        timestamp: 0,
      },
      {
        role: 'user',
        content: padding,
        timestamp: 0,
      },
    ],
  },);
}

/**
 The request the sighting carried: above the second member's window and inside the head's.

 Made up: the text is padding, and the size is that member's own window scaled by
 `paddingAboveWindow`, so no provider's request size is claimed here.
 */
const LARGE_REQUEST = requestCarrying(paddingAboveWindow(SECOND_LIMITS.contextWindow,),);

/**
 A request every registered member's window can hold, used where a case is about a hold rather than a
 size.
 */
const SMALL_REQUEST = requestCarrying(paddingBelowWindow(SECOND_LIMITS.contextWindow,),);

/**
 A request above every registered member's window, so no member reports a window that can hold it.
 */
const TOO_LARGE_REQUEST = requestCarrying(paddingAboveWindow(LAST_LIMITS.contextWindow,),);

//endregion The members and the requests these cases use

//region The windows and ceilings these cases use

/**
 Seconds the head's window stands off: far beyond every ceiling a case reports, standing for the
 subscription renewal the sighting's head member named, which no retry of a request outlasts.

 Stand-in: no refusal on this machine named this number for an inference request; the number exists to
 put one able member out of reach while the other windows end.
 */
const FAR_WINDOW_SECONDS = 18 * 24 * 60 * 60;

/**
 Seconds a window stands off when the case needs it to outlast Pi's own default budget of a request's
 waits, which is several minutes.

 Stand-in: no capture names this refusal; the number exists to put every member out of reach of the
 default budget.
 */
const HOURS_WINDOW_SECONDS = 5 * 60 * 60;

/**
 Seconds a window stands off when the case needs it to outlast every ceiling here.

 Stand-in: no capture names this refusal; the number exists to hold a member past a minute.
 */
const HELD_WINDOW_SECONDS = 120;

/**
 Seconds the last member's window stands off when it is the window that ends first.

 Stand-in: no capture names this refusal; the number is short so a case finishes soon.
 */
const NEAR_WINDOW_SECONDS = 2;

/**
 Ceiling every case reports unless it says otherwise: above the windows that are waited for and well
 below the ones that are not.

 Stand-in for Pi's effective retry policy, not a measurement: the cases need a ceiling that separates
 their windows, and a wait a suite can measure.
 */
const NEAR_CEILING_MS = 5 * 60_000;

/**
 Ceiling of a pool that may not wait at all, which a request reports when a host turns Pi's retry off.
 */
const NO_WAIT_CEILING_MS = 0;

//endregion The windows and ceilings these cases use


await describe({
  name: 'a request whose able members are all inside a provider-reported window',
  // Each case that waits installs a fake clock, so every case that reads or moves the process's time sits
  // under one sequential ancestor (`AGENTS.md` rule `SUF`,
  // `.agents/skills/testing-practices/SKILL.md`).
  concurrency: 1,
  children: [
    //region The sighting, asked again

    it({
      name: 'is asked again and answered by the member whose window ends first',
      fn: async function sighting(ctx,) {
        const clock = caseClock(ctx,);
        /**
         The play the stand-in members answer with, shared by both requests so each member names its
         window once.
         */
        const play = holding({
          [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
          [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
          [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
          [labelOf(LAST,)]: NEAR_WINDOW_SECONDS,
        },);
        /**
         Member behaviour, and the instant of each request on the clock the pool itself reads.
         */
        const recording = recordingAsks({ clock, play, },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play: recording.play,
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        // The request that taught the pool each window, which is also the request the sighting met:
        // the head and the two later members refuse with a time, and the second member's window is
        // smaller than the request.
        const taught = await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        expect(taught.result.stopReason,).toBe('error',);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
        /**
         Instant the last member named the window that ends first at.
         */
        const learnedAt = askInstantsOf({ asks: recording.asks, label: labelOf(LAST,), },).at(0,) ?? 0;
        const pending = collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        // Move this case's clock to the instant that window ends, counted from the instant the stand-in
        // learned it: the wait ends there, so the member is asked there.
        await clock.settle();
        await clock.advance((learnedAt + (NEAR_WINDOW_SECONDS * 1_000)) - clock.now(),);
        const answered = await pending;
        // Nobody was asked until the window that ends first had ended, and then only that member was.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
          labelOf(LAST,),
        ],);
        expect(answered.result.stopReason,).toBe('stop',);
        expect(answered.result.provider,).toBe(LAST.provider,);
        /**
         Instants the last member was asked at: the request that taught it its window, and the request
         that waited it out.
         */
        const lastAt = askInstantsOf({ asks: recording.asks, label: labelOf(LAST,), },);
        // The member was asked at the instant its window ended and not a moment earlier: counted from
        // when the window was learned, which is the only reading that does not move with the gap
        // between the two requests.
        expect(lastAt.at(1,),).toBe(learnedAt + (NEAR_WINDOW_SECONDS * 1_000),);
        // The later member's longer window was not waited for: only that one member was asked again.
        expect(lastAt,).toHaveLength(2,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'says in one line that it waits, and for which member',
      fn: async function waitLine(ctx,) {
        const clock = caseClock(ctx,);
        const info = ctx.sinon.stub(console, 'info',);
        /**
         The play the stand-in members answer with, shared by both requests so each member names its
         window once.
         */
        const play = holding({
          [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
          [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
          [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
          [labelOf(LAST,)]: NEAR_WINDOW_SECONDS,
        },);
        const { provider, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play,
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        const pending = collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        // The wait is moved by this case's clock, and the line it logged is read once the request ends.
        await clock.settle();
        await clock.advance(NEAR_WINDOW_SECONDS * 1_000,);
        await pending;
        // The console sink emits on a later turn than the request resolves.
        await setImmediate();
        /**
         Lines this case's wait produced, apart from anything else the pool logged.
         */
        const waits = info.getCalls()
          .map(call => String(call.args.at(0,),),)
          .filter(line => line.includes('inside a provider-reported window',),);
        expect(waits,).toHaveLength(1,);
        /**
         The one line, whose words name the member that was waited for.
         */
        const line = waits.at(0,) ?? '';
        expect(line,).toContain('waiting',);
        expect(line,).toContain(labelOf(LAST,),);
        // One line: the pool does not narrate the members it is not waiting for.
        expect(line.includes('\n',),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'answers from the head when its own window is the one that ends first',
      fn: async function headFirst(ctx,) {
        const clock = caseClock(ctx,);
        /**
         The play the stand-in members answer with, shared by both requests so each member names its
         window once.
         */
        const play = holding({
          [labelOf(HEAD,)]: NEAR_WINDOW_SECONDS,
          [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
          [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
          [labelOf(LAST,)]: HELD_WINDOW_SECONDS,
        },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play,
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        const pending = collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        await clock.settle();
        await clock.advance(NEAR_WINDOW_SECONDS * 1_000,);
        const answered = await pending;
        // The head's window ends before the later members', so the head is the member asked, and the
        // pool does not go on to ask a later member.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
          labelOf(HEAD,),
        ],);
        expect(answered.result.provider,).toBe(HEAD.provider,);
        expect(answered.result.stopReason,).toBe('stop',);
      },
      timeout: 30_000,
    },),

    //endregion The sighting, asked again

    //region Every able member far off

    it({
      name: 'tells the run how far off the window that ends first is, and why it stopped rather than wait',
      fn: async function farOff(ctx,) {
        const clock = caseClock(ctx,);
        /**
         Ceiling below this case's windows, so every able member is out of the pool's reach.
         */
        const ceilingMs = (HELD_WINDOW_SECONDS * 1_000) / 4;
        /**
         What Pi's own retry would spend on this request, which the window must outlast.
         */
        const budget = requestWaitBudget({ retry: { maxAgentDelayMs: ceilingMs, }, },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: ceilingMs, }, },
          play: holding({
            [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
            [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
            [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
            [labelOf(LAST,)]: HELD_WINDOW_SECONDS,
          },),
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        /**
         Instant this case's clock read when the second request started.
         */
        const startedAt = clock.now();
        const pending = collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        await clock.settle();
        const gaveUp = await pending;
        /**
         Message the run is left with, which a person reads instead of the code.
         */
        const message = gaveUp.result.errorMessage ?? '';
        // The request ended with this case's clock where it stood: no wait of any length was taken.
        expect(clock.now(),).toBe(startedAt,);
        // Nobody was asked: the window that ends first outlasts the ceiling, so there is no second
        // round of attempts.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
        expect(gaveUp.result.stopReason,).toBe('error',);
        // Every member's own state is still named, as this failure always named them.
        expect(message,).toContain('There is no eligible writer-pool member:',);
        expect(message,).toContain(`${labelOf(THIRD,)} is held until`,);
        expect(message,).toContain(`${labelOf(LAST,)} is held until`,);
        expect(message,).toContain(`${labelOf(SECOND,)} was not asked: its window is ${String(SECOND_LIMITS.contextWindow,)} tokens`,);
        // This case's own control: the window that ends first outlasts the whole budget.
        expect(budget.totalMs,).toBeLessThan(HELD_WINDOW_SECONDS * 1_000,);
        // The window that ends first is named with how far off it is, the budget it is measured
        // against, and what a person can do next.
        expect(message,).toContain(`The window that ends first is ${labelOf(THIRD,)}'s, ending in 2.0 minutes`,);
        expect(message,).toContain(`the ${waitDuration(budget.totalMs,)} Pi's own retry would spend on one request`,);
        expect(message,).toContain('Ask for this work again once that window has ended.',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'waits for no window when the retry policy Pi reports allows no wait',
      fn: async function noCeiling() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NO_WAIT_CEILING_MS, }, },
          play: holding({
            [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
            [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
            [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
            [labelOf(LAST,)]: NEAR_WINDOW_SECONDS,
          },),
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        const gaveUp = await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
        expect(gaveUp.result.errorMessage,).toContain(`the ${waitDuration(requestWaitBudget({ retry: { maxAgentDelayMs: NO_WAIT_CEILING_MS, }, },).totalMs,)} Pi's own retry would spend on one request`,);
        // The short window is named too: the pool reports the wait it did not take.
        expect(gaveUp.result.errorMessage,).toContain(`The window that ends first is ${labelOf(LAST,)}'s`,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'reads Pi’s own default budget when the settings name no retry policy',
      fn: async function defaultCeiling() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play: holding({
            [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
            [labelOf(THIRD,)]: HOURS_WINDOW_SECONDS,
            [labelOf(FOURTH,)]: HOURS_WINDOW_SECONDS,
            [labelOf(LAST,)]: HOURS_WINDOW_SECONDS,
          },),
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        const gaveUp = await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        /**
         Budget the pool used, whose ceiling is the default Pi exports rather than a number of this
         package.
         */
        const budget = requestWaitBudget({},);
        // The case's own control: the windows it holds are beyond that default, so the pool stops.
        expect(budget.totalMs,).toBeLessThan(HOURS_WINDOW_SECONDS * 1_000,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
        expect(gaveUp.result.errorMessage,).toContain(`the ${waitDuration(budget.totalMs,)} Pi's own retry would spend on one request`,);
      },
      timeout: 30_000,
    },),

    //endregion Every able member far off

    //region The request's own cancellation

    it({
      name: 'ends its wait at once when the request is cancelled',
      fn: async function cancelled(ctx,) {
        const clock = caseClock(ctx,);
        /**
         The play the stand-in members answer with, shared by both requests so each member names its
         window once.
         */
        const play = holding({
          [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
          [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
          [labelOf(FOURTH,)]: HELD_WINDOW_SECONDS,
          [labelOf(LAST,)]: HELD_WINDOW_SECONDS,
        },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play,
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        /**
         Cancellation of the request whose wait this case ends.
         */
        const cancellation = new AbortController();
        /**
         Instant this case's clock read when it cancelled the request.
         */
        const cancelledAt = clock.now();
        /**
         Request waiting on the window that ends first, which is two minutes off, so only the
         cancellation can end it inside this case's timeout.
         */
        const waiting = collect(provider.streamSimple(model, LARGE_REQUEST, {
          ...options,
          signal: cancellation.signal,
        },),);
        // Let the request reach its wait on this clock, then cancel without moving the clock: the window
        // is two minutes off, so no tick of this case's clock can have ended the wait.
        await clock.settle();
        cancellation.abort();
        const ended = await waiting;
        expect(ended.result.stopReason,).toBe('aborted',);
        expect(clock.now(),).toBe(cancelledAt,);
        // The cancelled member was never asked: the cancellation ended the wait, not the window.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
      },
      timeout: 30_000,
    },),

    //endregion The request's own cancellation

    //region What does not change

    it({
      name: 'keeps the size path for a request no member’s window can hold',
      fn: async function tooLarge() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play: holding({
            [labelOf(HEAD,)]: FAR_WINDOW_SECONDS,
            [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
            [labelOf(LAST,)]: NEAR_WINDOW_SECONDS,
          },),
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const refused = await collect(provider.streamSimple(model, TOO_LARGE_REQUEST, options,),);
        // No member was asked, and the pool raises the failure Pi answers by compacting rather than a
        // failure naming a wait.
        expect(calls,).toEqual([],);
        expect(refused.result.stopReason,).toBe('error',);
        expect(refused.result.errorMessage,).toContain("No writer-pool member's window holds this request",);
        expect(refused.result.errorMessage,).not.toContain('The window that ends first',);
      },
    },),
    it({
      name: 'ends the request at the member that answered a policy stop, without waiting',
      fn: async function policyStop() {
        /**
         OpenAI's own opening, which ends a request at a member that is not registered as `openai`.
         */
        const stop = 'This content was flagged for possible cybersecurity risk.';
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play(call,) {
            return labelOf(call.model,) === labelOf(HEAD,)
              ? immediate({ model: call.model, errorMessage: stop, },)
              : holding({
                [labelOf(SECOND,)]: HELD_WINDOW_SECONDS,
                [labelOf(THIRD,)]: HELD_WINDOW_SECONDS,
                [labelOf(LAST,)]: HELD_WINDOW_SECONDS,
              },)(call,);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const stopped = await collect(provider.streamSimple(model, LARGE_REQUEST, options,),);
        // The stop ends the request at the head: nothing later is asked, and no wait replaces it.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(stopped.result.stopReason,).toBe('error',);
        expect(stopped.result.errorMessage,).toContain(`${labelOf(HEAD,)} stopped the request under its content policy:`,);
        expect(stopped.result.errorMessage,).toContain(stop,);
        expect(stopped.result.errorMessage,).not.toContain('The window that ends first',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'still asks a member that failed its last request, before any window is waited for',
      fn: async function failedMemberFirst(ctx,) {
        const clock = caseClock(ctx,);
        /**
         The play the stand-in members answer with, shared by both requests so each member names its
         window once.
         */
        const play = holding({
          [labelOf(SECOND,)]: FAR_WINDOW_SECONDS,
          [labelOf(THIRD,)]: FAR_WINDOW_SECONDS,
          [labelOf(FOURTH,)]: FAR_WINDOW_SECONDS,
          [labelOf(LAST,)]: FAR_WINDOW_SECONDS,
        },);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          settings: { retry: { maxAgentDelayMs: NEAR_CEILING_MS, }, },
          play(call,) {
            // The head's request never reaches it, which holds the head for the pool's own minute; the
            // four later members name a window on the same request, each far beyond any budget here.
            return labelOf(call.model,) === labelOf(HEAD,)
              ? immediate({
                model: call.model,
                errorMessage: REFUSED_CONNECTION.text,
              },)
              : play(call,);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const taught = await collect(provider.streamSimple(model, SMALL_REQUEST, options,),);
        expect(taught.result.stopReason,).toBe('error',);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
        ],);
        // The next request arrives inside the pool's hold on the head, which is asked before any
        // provider's window is waited for.
        clock.skip(FAILED_REQUEST_HOLD_MS / 2,);
        /**
         Instant this case's clock read when the second request started.
         */
        const startedAt = clock.now();
        const pending = collect(provider.streamSimple(model, SMALL_REQUEST, options,),);
        await clock.settle();
        await pending;
        // The request ended with this case's clock where it stood: no wait was taken, though every later
        // member's window is far beyond any budget here.
        expect(clock.now(),).toBe(startedAt,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(THIRD,),
          labelOf(FOURTH,),
          labelOf(LAST,),
          labelOf(HEAD,),
        ],);
      },
      timeout: 30_000,
    },),

    //endregion What does not change
  ],
},);
