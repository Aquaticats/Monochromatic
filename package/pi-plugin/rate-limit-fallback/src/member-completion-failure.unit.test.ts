/**
 A member's completion failure moves the request on before output, and is left to Pi's retry after it.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  isRetryableAssistantError,
  type AssistantMessageEvent,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { FAILED_REQUEST_HOLD_MS, isCompletionFailure, } from '../dist/final/node/index.mjs';
import {
  COMPLETION_FAILURE_TEXT,
  completionFailureStream,
} from './completion-failure-fixture.ts';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/**
 Writer head, the member every request starts at.
 */
const [HEAD, SECOND,] = WRITER_TARGETS;

/**
 Reviewer head and the member after it.
 */
const [REVIEWER_HEAD, REVIEWER_SECOND,] = REVIEWER_TARGETS;

/**
 First attempt a pool makes, the one the failing member gets.
 */
const FIRST_ATTEMPT = 1;

/**
 Count one event type in what the caller saw.
 */
function countOf(
  events: readonly AssistantMessageEvent[],
  type: AssistantMessageEvent['type'],
): number {
  return events.filter(event => event.type === type,).length;
}

/**
 `provider/id` of an assistant record, whose `model` field names the physical model that answered.

 @param message - terminal assistant record

 @returns exact member label the record names
 */
function recordLabel(message: { readonly provider: string; readonly model: string; },): string {
  return `${message.provider}/${message.model}`;
}

await describe({
  name: 'a member that could not complete the request',
  // The hold case replaces a process-wide clock and the log case captures the console, so the cases
  // run one at a time.
  concurrency: 1,
  children: [
    //region The reading

    describe({
      name: isCompletionFailure.name,
      children: [
        it({
          name: 'reads the recorded answer, quotes and all',
          fn: async () => {
            expect(isCompletionFailure({
              message: {
                stopReason: 'error',
                errorMessage: COMPLETION_FAILURE_TEXT,
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads the same sentence from a body whose error was an object',
          fn: async () => {
            // Made up boundary: the installed adapter prints a body whose `error` is an object without
            // the SDK's quotation marks, and no run recorded that shape; what is read is the words.
            expect(isCompletionFailure({
              message: {
                stopReason: 'error',
                errorMessage: 'Completion request failed. Please try again.',
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not read a refusal the provider documents as the request’s own fault',
          fn: async () => {
            // Made up: no capture; boundary is that the reading is this sentence alone.
            expect(isCompletionFailure({
              message: {
                stopReason: 'error',
                errorMessage: '400 The request was malformed',
              },
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read a successful message',
          fn: async () => {
            expect(isCompletionFailure({
              message: {
                stopReason: 'stop',
                errorMessage: COMPLETION_FAILURE_TEXT,
              },
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The reading

    //region Before any output

    it({
      name: 'moves on before any output, as a server error does',
      fn: async function beforeOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? completionFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'none',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(calls.every(call => call.context === TRANSCRIPT,),).toBe(true,);
        // The failing member's failure reaches no one, and the caller holds one start for one answer.
        expect(countOf(events, 'start',),).toBe(1,);
        expect(countOf(events, 'error',),).toBe(0,);
        expect([result.provider, result.model,],).toEqual([SECOND.provider, SECOND.id,],);
      },
    },),
    it({
      name: 'moves the reviewer pool on before any output',
      fn: async function reviewerPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? completionFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'none',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(REVIEWER_HEAD,), labelOf(REVIEWER_SECOND,),],);
        expect([result.provider, result.model,],).toEqual([REVIEWER_SECOND.provider, REVIEWER_SECOND.id,],);
      },
    },),
    it({
      name: 'warns about the move in words of its own, naming the member and the hold',
      fn: async function moveLog(ctx,) {
        const warn = ctx.sinon.stub(console, 'warn',);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? completionFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'none',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The console sink emits on a later turn than the request resolves.
        await setImmediate();
        /**
         Lines this case's move produced, apart from anything else the pool logged.
         */
        const moves = warn.getCalls()
          .map(call => String(call.args.at(0,),),)
          .filter(line => line.includes('could not complete',),);
        expect(moves,).toHaveLength(1,);
        const line = moves.at(0,) ?? '';
        /**
         Message the logger was given, apart from the level and the record's own time the console sink
         prints before it in two brackets: that time is a clock reading whose millisecond field may hold
         429, so the wording is read after them, as `quota-routing.unit.test.ts` reads a logged record.
         */
        const levelEnd = line.indexOf('] ',);
        const body = line.slice(line.indexOf('] ', levelEnd + 2,) + 2,);
        expect(line,).toContain(labelOf(HEAD,),);
        expect(line,).toContain(String(FAILED_REQUEST_HOLD_MS,),);
        // The wording separates this failure from a rate limit and from a server error.
        expect(body,).not.toContain('429',);
        expect(line,).not.toContain('HTTP',);
      },
    },),

    //endregion Before any output

    //region After output

    ...([
      ['a tool call alone, as two of the five rounds recorded', 'toolCall',],
      ['thinking alone, as three of the five rounds recorded', 'thinking',],
      ['prose the writer began with', 'text',],
    ] as const).map(function afterOutput([name, exposed,],) {
      return it({
        name: `ends at the member after ${name}, in a wording Pi's own retry repeats`,
        fn: async function afterOutputFailure() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, options: member, }) {
              return calls.length === FIRST_ATTEMPT
                ? completionFailureStream({
                  model,
                  context: TRANSCRIPT,
                  ...(member === undefined ? {} : { options: member, }),
                  exposed,
                },)
                : immediate({ model, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          // A second member's events cannot follow a partial answer without leaving it in the
          // transcript beside them, so no other member is asked.
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
          expect(countOf(events, 'start',),).toBe(1,);
          expect(events.at(-1,)
            ?.type,)
            .toBe('error',);
          expect(result.stopReason,).toBe('error',);
          expect(recordLabel(result,),).toBe(labelOf(HEAD,),);
          // Pi's own retry repeats it, leaves the attempt out of the next request, and the hold above
          // makes that request start at the member after this one.
          expect(isRetryableAssistantError(result,),).toBe(true,);
          expect(result.errorMessage,).toContain(labelOf(HEAD,),);
          expect(result.errorMessage,).toContain(COMPLETION_FAILURE_TEXT,);
        },
      },);
    },),
    it({
      name: 'ends the reviewer pool the same way after output',
      fn: async function reviewerAfterOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? completionFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'thinking',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(REVIEWER_HEAD,),],);
        expect(recordLabel(result,),).toBe(labelOf(REVIEWER_HEAD,),);
        expect(isRetryableAssistantError(result,),).toBe(true,);
      },
    },),

    //endregion After output

    //region Every member failing

    it({
      name: 'names each member and what it answered when every member fails this way',
      fn: async function everyMemberFailed() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: COMPLETION_FAILURE_TEXT, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        expect(result.stopReason,).toBe('error',);
        for (const target of WRITER_TARGETS)
          expect(result.errorMessage,).toContain(labelOf(target,),);
        // What each member answered survives in the failure, so a person reads why the run ended.
        expect(result.errorMessage,).toContain(COMPLETION_FAILURE_TEXT,);
        // Every member able to hold the request has just said it could not complete it, so Pi's retry
        // would ask the same members again and the failure carries no wording its classifier reads.
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),

    //endregion Every member failing

    //region The hold

    it({
      name: 'holds the member that answered it so the next request starts after it',
      fn: async function holdAfterAFailure(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? completionFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'none',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.provider,).toBe(SECOND.provider,);
        // The next request arrives inside the hold, so the head is not asked again.
        clock.now += FAILED_REQUEST_HOLD_MS / 2;
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(SECOND,),
        ],);
        expect(second.result.provider,).toBe(SECOND.provider,);
        // The hold is not a demotion: once it passes, the head is asked again.
        clock.now += FAILED_REQUEST_HOLD_MS;
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(SECOND,),
          labelOf(HEAD,),
        ],);
      },
    },),

    //endregion The hold
  ],
},);
