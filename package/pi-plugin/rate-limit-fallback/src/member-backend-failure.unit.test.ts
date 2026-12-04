/**
 A member's own backend failure is left to Pi's retry after output, and moves the request on before any.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  createAssistantMessageEventStream,
  isRetryableAssistantError,
  type AssistantMessageEvent,
  type AssistantMessageEventStream,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, {
  FAILED_REQUEST_HOLD_MS,
  isBackendFailure,
} from '../dist/final/node/index.mjs';
import {
  BACKEND_FAILURE_TEXT,
  backendFailureStream,
} from './backend-failure-fixture.ts';
import {
  labelOf,
  REVIEWER_TARGETS,
  WRITER_TARGETS,
} from './member-order-fixture.ts';
import { SIZE_REFUSAL, } from './size-refusal-fixture.ts';
import {
  assistant,
  collect,
  fixture,
  immediate,
  poolModel,
  TRANSCRIPT,
  type ModelIdentity,
} from './stand-in-pi-fixture.ts';

//region The members and the texts

/**
 Writer head, the member every request starts at, and the member after it.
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
 A 400 a provider documents as the request's own fault.

 Made up: no run folders on this machine hold a 400 that names a malformed request, so no claim about a
 provider's wording rests on it. Boundary: the status, which is how a provider states that the request
 is at fault, so a failure of that shape ends the request at the member that answered it.
 */
const REQUEST_FAULT_400 = '400 The request was malformed';

/**
 A 401 refusing the credential the member was given.

 Made up: no run folders on this machine hold a refused login, so no claim about a provider's wording
 rests on it. Boundary: the status, which is how a provider states that the request may not be served
 to this account, so it ends the request at the member that answered it.
 */
const REFUSED_LOGIN_401 = '401 Unauthorized: the credential was refused';

/**
 The 500 of 2026-11-30, which names the same backend behind a status.

 Capture: `doc/captures.md` under "A member's server error, quoted form".
 */
const SERVER_ERROR_500_QUOTED = '500 "Error from inference backend: 500 Internal server error"';

/**
 Prose the member wrote before it failed.

 Made up: no run recorded the frames that carried a mid-stream failure, only what had reached Pi, so no
 claim about a member's prose rests on this. Boundary: output exposed before the failure, which is what
 decides whether the request may be handed on.
 */
const PARTIAL_ANSWER = 'The failing test names the record, so I will read it first';

//endregion The members and the texts

//region Helpers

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

/**
 Answer a member gave before its stream failed with the text given, as the caller's own answer.

 Made up: the prose is this helper's own, and the boundary it carries is the exposed output, which is
 what decides between the two arms. The failure text is the caller's, so a control can hold a refusal
 the adapter would otherwise reformat.

 @param model - member that failed

 @param errorMessage - failure text the member reported

 @returns stream that exposes prose and then fails with that text
 */
function answeredThenFailed({
  model,
  errorMessage,
}: {
  readonly model: ModelIdentity;
  readonly errorMessage: string;
},): AssistantMessageEventStream {
  /**
   Stream the pool reads to its terminal event.
   */
  const stream = createAssistantMessageEventStream();
  /**
   Partial answer the member had written when it failed.
   */
  const message = {
    ...assistant({
      model,
      errorMessage,
    },),
    content: [
      {
        type: 'text' as const,
        text: PARTIAL_ANSWER,
      },
    ],
  };
  stream.push({
    type: 'start',
    partial: message,
  },);
  stream.push({
    type: 'text_start',
    contentIndex: 0,
    partial: message,
  },);
  stream.push({
    type: 'text_delta',
    contentIndex: 0,
    delta: PARTIAL_ANSWER,
    partial: message,
  },);
  stream.push({
    type: 'text_end',
    contentIndex: 0,
    content: PARTIAL_ANSWER,
    partial: message,
  },);
  stream.push({
    type: 'error',
    reason: 'error',
    error: message,
  },);
  stream.end(message,);
  return stream;
}

//endregion Helpers

await describe({
  name: 'a member whose own inference backend failed',
  // The hold case replaces a process-wide clock and the log case captures the console, so the cases
  // run one at a time.
  concurrency: 1,
  children: [
    //region The reading

    describe({
      name: isBackendFailure.name,
      children: [
        it({
          name: 'reads the recorded frame, quotes and all',
          fn: async () => {
            expect(isBackendFailure({
              message: {
                stopReason: 'error',
                errorMessage: BACKEND_FAILURE_TEXT,
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads the same sentence from a frame whose error was an object',
          fn: async () => {
            // Made up boundary: the installed adapter prints a frame whose `error` is an object without
            // the SDK's quotation marks, and no run recorded that shape; what is read is the words.
            expect(isBackendFailure({
              message: {
                stopReason: 'error',
                errorMessage: 'Error from inference backend: engine-core error: engine core reported fatal failure',
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not read the same backend behind a status',
          fn: async () => {
            // The recorded 500 names this backend too, and the status it opens with decides what it is.
            expect(isBackendFailure({
              message: {
                stopReason: 'error',
                errorMessage: SERVER_ERROR_500_QUOTED,
              },
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read it when the adapter exposed a status',
          fn: async () => {
            // Boundary: a response the adapter saw is the member's answer about this request.
            expect(isBackendFailure({
              message: {
                stopReason: 'error',
                errorMessage: BACKEND_FAILURE_TEXT,
              },
              status: 500,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read a request the provider documents as the request’s own fault',
          fn: async () => {
            expect(isBackendFailure({
              message: {
                stopReason: 'error',
                errorMessage: REQUEST_FAULT_400,
              },
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read a successful message',
          fn: async () => {
            expect(isBackendFailure({
              message: {
                stopReason: 'stop',
                errorMessage: BACKEND_FAILURE_TEXT,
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
              ? backendFailureStream({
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
              ? backendFailureStream({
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
              ? backendFailureStream({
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
          .filter(line => line.includes('inference backend failed',),);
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

    it({
      name: 'ends at the member in a wording Pi retries, and the retried request is answered by the next member',
      fn: async function retriedElsewhere() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? backendFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'toolCall',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Part of an answer reached Pi, so no second member's events may follow it: the request ends at
        // the member that failed, in a wording Pi's own retry repeats.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(countOf(events, 'start',),).toBe(1,);
        expect(events.at(-1,)
          ?.type,)
          .toBe('error',);
        expect(result.stopReason,).toBe('error',);
        expect(recordLabel(result,),).toBe(labelOf(HEAD,),);
        // The installed classifier reads that wording and reads nothing in the member's own sentence,
        // which is why the run ended before this rule existed.
        expect(isRetryableAssistantError(result,),).toBe(true,);
        expect(isRetryableAssistantError({
          ...result,
          errorMessage: BACKEND_FAILURE_TEXT,
        },),).toBe(false,);
        // The member's own sentence is kept, so a person reads what it said.
        expect(result.errorMessage,).toContain(labelOf(HEAD,),);
        expect(result.errorMessage,).toContain(BACKEND_FAILURE_TEXT,);
        // Pi's retry asks the request again with that attempt left out; the pool holds the member, so
        // the repeated request starts at the next one and this one answers it.
        const retried = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(retried.result.provider,).toBe(SECOND.provider,);
        expect(retried.result.model,).toBe(SECOND.id,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
      },
    },),
    it({
      name: 'ends the reviewer pool the same way after thinking',
      fn: async function reviewerAfterOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? backendFailureStream({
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

    //region A request the provider says is at fault, which is never moved on

    ...([
      ['a 400 a provider documents as the request’s own fault', REQUEST_FAULT_400,],
      ['a refused login', REFUSED_LOGIN_401,],
      ['the recorded refusal for the size of the request', SIZE_REFUSAL,],
    ] as const).map(function requestFault([name, text,],) {
      return it({
        name: `still ends at the member after output for ${name}`,
        fn: async function endsAfterOutput() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) { return answeredThenFailed({ model, errorMessage: text, },); },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          // No member after the head is asked, and Pi's retry repeats none of it: the wording goes up as
          // the member gave it, and nothing in it is a phrase Pi's classifier reads.
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
          expect(events.at(-1,)
            ?.type,)
            .toBe('error',);
          expect(result.errorMessage,).toBe(text,);
          expect(isRetryableAssistantError(result,),).toBe(false,);
        },
      },);
    },),
    ...([
      ['a 400 a provider documents as the request’s own fault', REQUEST_FAULT_400,],
      ['a refused login', REFUSED_LOGIN_401,],
    ] as const).map(function requestFaultBeforeOutput([name, text,],) {
      return it({
        name: `still ends at the member before any output for ${name}`,
        fn: async function endsBeforeOutput() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) { return immediate({ model, errorMessage: text, },); },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
          expect(result.errorMessage,).toBe(text,);
          expect(isRetryableAssistantError(result,),).toBe(false,);
        },
      },);
    },),

    //endregion A request the provider says is at fault, which is never moved on

    //region Every member failing

    it({
      name: 'names each member and what it answered when every member fails this way',
      fn: async function everyMemberFailed() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: BACKEND_FAILURE_TEXT, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        expect(result.stopReason,).toBe('error',);
        for (const target of WRITER_TARGETS)
          expect(result.errorMessage,).toContain(labelOf(target,),);
        // What each member answered survives in the failure, so a person reads why the run ended.
        expect(result.errorMessage,).toContain(BACKEND_FAILURE_TEXT,);
        // Every member able to hold the request has just said its backend failed, so Pi's retry would ask
        // the same members again and the failure carries no wording its classifier reads.
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),

    //endregion Every member failing

    //region The hold

    it({
      name: 'holds the member whose backend failed so the next request starts after it',
      fn: async function holdAfterAFailure(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? backendFailureStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'toolCall',
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(isRetryableAssistantError(first.result,),).toBe(true,);
        // The next request arrives inside the hold, so the head is not asked again.
        clock.now += FAILED_REQUEST_HOLD_MS / 2;
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
        ],);
        expect(second.result.provider,).toBe(SECOND.provider,);
        // The hold is not a demotion: once it passes, the head is asked again.
        clock.now += FAILED_REQUEST_HOLD_MS;
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(HEAD,),
        ],);
      },
    },),

    //endregion The hold
  ],
},);
