/**
 A member's answer that its quota or balance is spent moves the request on with the same transcript,
 the member is passed over for a while, and a request every member answers that way names each member
 and what it answered.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  createAssistantMessageEventStream,
  lazyStream,
  type Api,
  type AssistantMessageEvent,
  type AssistantMessageEventStream,
  type Model,
} from '@earendil-works/pi-ai';
import { streamSimple as streamCompletions, } from '@earendil-works/pi-ai/api/openai-completions';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, {
  FAILED_REQUEST_HOLD_MS,
  isSpentQuotaStatus,
} from '../dist/final/node/index.mjs';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  SPENT_QUOTA,
  SPENT_QUOTA_BODY_ERROR,
  SPENT_QUOTA_STATUS,
  STATUS_MENTIONED_NOT_STATED,
} from './spent-quota-fixture.ts';
import {
  assistant,
  collect,
  finish,
  fixture,
  immediate,
  MEMBER_KEY,
  type MemberCall,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

//region The members these cases ask

/**
 Writer head, the member every request starts at.
 */
const [HEAD, SECOND, THIRD,] = WRITER_TARGETS;

/**
 Reviewer head and the member after it.
 */
const [REVIEWER_HEAD, REVIEWER_SECOND,] = REVIEWER_TARGETS;

/**
 First attempt a pool makes, the one the spending member gets.
 */
const FIRST_ATTEMPT = 1;

/**
 A failure whose text names no status, so only the status the adapter exposed can decide it.

 Made up: boundary is the status the response hook exposed (`doc/captures.md`, "Made-up texts").
 */
const NO_STATUS_IN_TEXT = 'Provider returned an error';

/**
 Retry-After the answer carries, in seconds, shorter than the hold the pool sets itself.

 Made up: the recorded answer carries no timing, so the boundary is the path a refusal with a named
 time takes (`doc/captures.md`, "Made-up texts").
 */
const NAMED_HOLD_SECONDS = 5;

//endregion The members these cases ask

//region A member answering through the installed adapter

/**
 The body the recorded member's answer was composed from: an object whose `error` is a JSON string.

 Measured for `doc/captures.md` under "Synthetic's spent-balance answer, quoted form": this body at
 status 402 is what the installed adapter composes the recorded 113 characters from.
 */
const RECORDED_BODY: string = JSON.stringify({ error: SPENT_QUOTA_BODY_ERROR, },);

/**
 Answer one member's request through the installed Completions adapter, over a transport that sends
 the recorded status and body.

 The adapter composes the terminal text from the status and the body, so a case built this way asks
 the pool what the recorded answer becomes instead of handing it a text this suite decided.

 @param call - member request the stand-in host is answering

 @param composed - collects the text the adapter composed for each answer it produced

 @returns the adapter's own stream, which the pool consumes as it consumes any member's

 @example
 ```ts
 throughTheAdapter({ call, composed });
 ```
 */
function throughTheAdapter({
  call,
  composed,
}: {
  readonly call: MemberCall;
  readonly composed: Promise<string>[];
},): AssistantMessageEventStream {
  const stream = streamCompletions(
    // The recorded member's own API is `openai-completions`, which both runs' session files state on
    // every answer that member gave; naming it here is what tells Pi's adapter which wire form to
    // speak.
    { ...call.model, api: 'openai-completions', },
    call.context,
    {
      ...call.options,
      maxRetries: 0,
      apiKey: MEMBER_KEY,
      fetch() {
        return Promise.resolve(new Response(RECORDED_BODY, {
          status: SPENT_QUOTA_STATUS,
          headers: { 'content-type': 'application/json', },
        },),);
      },
    },
  );
  composed.push((async function composedText() {
    /**
     The member's terminal result, whose error text the adapter wrote.
     */
    const message = await stream.result();
    return message.errorMessage ?? '';
  })());
  return stream;
}

//endregion A member answering through the installed adapter

//region Dispatch through a pool

/**
 Count one event type in what the caller saw.

 @param events - normalized events the caller read

 @param type - event type to count

 @returns how many of that type the caller saw
 */
function countOf(
  events: readonly AssistantMessageEvent[],
  type: AssistantMessageEvent['type'],
): number {
  return events.filter(event => event.type === type,).length;
}

/**
 One member's stream that reports the recorded status through the response hook before it fails.

 The status arrives the way an adapter that exposed a failed response reports it, and the failure's
 own text names none, so only that status can decide what the pool does.

 @param model - physical member the stream answers as

 @param options - member request options the scripted stream reports through

 @returns the member's own stream

 @example
 ```ts
 exposedStatusStream({ model, options });
 ```
 */
function exposedStatusStream({
  model,
  options,
}: {
  readonly model: Model<Api>;
  readonly options?: MemberCall['options'];
},): AssistantMessageEventStream {
  return lazyStream(model, async function reply() {
    await options?.onResponse?.({
      status: SPENT_QUOTA_STATUS,
      headers: {},
    }, model,);
    return immediate({ model, errorMessage: NO_STATUS_IN_TEXT, },);
  },);
}

//endregion Dispatch through a pool

await describe({
  name: 'a member whose quota is spent',
  // The reading cases need no ordering, but the hold cases replace a process-wide clock and the log
  // case captures the console, so every case runs one at a time.
  concurrency: 1,
  children: [
    //region The reading

    describe({
      name: isSpentQuotaStatus.name,
      children: [
        it({
          name: 'reads the status both runs recorded',
          fn: async () => {
            expect(isSpentQuotaStatus(SPENT_QUOTA_STATUS,),).toBe(true,);
          },
        },),
        it({
          name: 'does not read a rate limit, a server error, a capacity failure or a success',
          fn: async () => {
            for (const status of [
              200,
              400,
              401,
              403,
              404,
              413,
              422,
              429,
              500,
              502,
              503,
              504,
              520,
              523,
              526,
            ])
              expect(isSpentQuotaStatus(status,),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The reading

    //region Before any output

    it({
      name: 'moves on from the recorded answer before any output, as a rate limit does',
      fn: async function recordedAnswer() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The request is asked of the next member with the same transcript, and the spending member's
        // failure reaches no one.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(calls.every(call => call.context === TRANSCRIPT,),).toBe(true,);
        expect(countOf(events, 'start',),).toBe(1,);
        expect(countOf(events, 'error',),).toBe(0,);
        expect([result.provider, result.model, result.stopReason,],).toEqual([
          SECOND.provider,
          SECOND.id,
          'stop',
        ],);
      },
    },),
    it({
      name: 'moves the reviewer pool on from the same answer',
      fn: async function reviewerPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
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
      name: 'moves on from the answer the installed adapter composes from the recorded status and body',
      fn: async function recordedBody() {
        /**
         Text the installed adapter composed for each answer it produced.
         */
        const composed: Promise<string>[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          play(call,) {
            return labelOf(call.model,)
              === labelOf(HEAD,)
              ? throughTheAdapter({
                call,
                composed,
              },)
              : immediate({ model: call.model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The stand-in member answered exactly what both runs' member answered: the installed adapter
        // composed the run's own 113 characters from the status and the body's shape.
        expect(await composed[0],).toBe(SPENT_QUOTA,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect([result.provider, result.model, result.stopReason,],).toEqual([
          SECOND.provider,
          SECOND.id,
          'stop',
        ],);
      },
    },),
    it({
      name: 'moves on from a status its adapter exposed without the text naming it',
      fn: async function exposedStatus() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? exposedStatusStream({
                model,
                ...(member === undefined ? {} : { options: member, }),
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect([result.provider, result.model, result.stopReason,],).toEqual([
          SECOND.provider,
          SECOND.id,
          'stop',
        ],);
      },
    },),
    it({
      name: 'moves on from the recorded answer of a member that stands second in the pool',
      fn: async function secondMember() {
        const { provider, calls, options, } = await fixture({
          extension,
          // The head is left out of the catalog, so the second member is the first one asked.
          models: WRITER_TARGETS.filter(model => model.id !== HEAD.id,),
          play({ model, }) {
            return labelOf(model,)
              === labelOf(SECOND,)
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(SECOND,), labelOf(THIRD,),],);
        expect([result.provider, result.model, result.stopReason,],).toEqual([
          THIRD.provider,
          THIRD.id,
          'stop',
        ],);
      },
    },),

    //endregion Before any output

    //region What must not move on

    it({
      name: 'ends at the member when the same status arrives after output was exposed',
      fn: async function afterOutput() {
        /**
         Text the member exposed before it failed, so the caller already saw an answer.
         */
        const shown = 'Fixture answer cut short by a spent balance';
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            const stream = createAssistantMessageEventStream();
            /**
             Partial message whose text the member exposed before the refusal.
             */
            const partial = assistant({ model, },);
            partial.content.push({ type: 'text', text: shown, },);
            stream.push({ type: 'start', partial, },);
            stream.push({ type: 'text_start', contentIndex: 0, partial, },);
            finish({ stream, message: assistant({ model, errorMessage: SPENT_QUOTA, },), },);
            return stream;
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(events.map(event => event.type,),).toEqual(['start', 'text_start', 'error',],);
        expect(result.errorMessage,).toBe(SPENT_QUOTA,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
      },
    },),
    it({
      name: 'does not move on from a refusal that only mentions the spent status inside its body',
      fn: async function mentionedStatus() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: STATUS_MENTIONED_NOT_STATED, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // One call proves this ended at the head: a second member is asked whenever a refusal moves on.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(STATUS_MENTIONED_NOT_STATED,);
      },
    },),

    //endregion What must not move on

    //region The hold

    it({
      name: 'holds the spending member so the next request starts after it, and asks it again once the hold passes',
      fn: async function holdAfterSpending(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.provider,).toBe(SECOND.provider,);
        // The next request arrives inside the hold, so the spending member is not asked again.
        clock.now += FAILED_REQUEST_HOLD_MS / 2;
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(SECOND,),
        ],);
        expect(second.result.provider,).toBe(SECOND.provider,);
        // The hold is not a demotion: once it passes, the member is asked again.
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
    it({
      name: 'takes the hold from the time the answer names, when it names one',
      fn: async function namedHold(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            if (calls.length !== FIRST_ATTEMPT)
              return immediate({ model, },);
            const stream = createAssistantMessageEventStream();
            /**
             Member-attributed result sent on the fixture stream.
             */
            const message = assistant({ model, errorMessage: SPENT_QUOTA, },);
            stream.push({ type: 'start', partial: message, },);
            void (async function report() {
              await member?.onResponse?.({
                status: SPENT_QUOTA_STATUS,
                headers: { 'retry-after': String(NAMED_HOLD_SECONDS,), },
              }, model,);
              finish({ stream, message, },);
            })();
            return stream;
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The time the answer named ends well before the pool's own minute would, so the member is
        // asked again at that time rather than a minute later.
        clock.now += (NAMED_HOLD_SECONDS * 1_000) + 1;
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(HEAD,),
        ],);
      },
    },),
    it({
      name: 'warns about the move in words of its own, naming the member, the status and the hold',
      fn: async function moveLog(ctx,) {
        const warn = ctx.sinon.stub(console, 'warn',);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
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
          .filter(line => line.includes('quota or balance is spent'),);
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
        expect(line,).toContain(String(SPENT_QUOTA_STATUS,),);
        expect(line,).toContain(String(FAILED_REQUEST_HOLD_MS,),);
        // The wording separates a spent balance from a rate limit and from a server error.
        expect(body,).not.toContain('429',);
        expect(line,).not.toContain('HTTP 5',);
      },
    },),

    //endregion The hold

    //region Every member spent

    it({
      name: 'names each member and what it answered when every member answers that its quota is spent',
      fn: async function everyMemberSpent() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: SPENT_QUOTA, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Every member was asked once, in the pool's order, before any of them was held.
        expect(calls.map(call => labelOf(call.model,),),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        expect(result.stopReason,).toBe('error',);
        /**
         Message the run is left with, which a person reads instead of a member's raw refusal.
         */
        const message = result.errorMessage ?? '';
        expect(message,).toContain('There is no eligible writer-pool member:',);
        // Every member is named, and what it answered stands beside it.
        for (const target of WRITER_TARGETS)
          expect(message,).toContain(labelOf(target,),);
        expect(message,).toContain('its quota or balance is spent',);
        expect(message,).toContain(SPENT_QUOTA_BODY_ERROR,);
      },
    },),
    it({
      name: 'asks nobody on the next request while every member is held, and says so',
      fn: async function everyMemberHeld(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: SPENT_QUOTA, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls,).toHaveLength(WRITER_TARGETS.length,);
        clock.now += FAILED_REQUEST_HOLD_MS / 2;
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Nobody was asked: every member's own answer said its account cannot serve the request, and
        // asking one again inside the hold could only repeat that answer.
        expect(calls,).toHaveLength(WRITER_TARGETS.length,);
        expect(second.result.stopReason,).toBe('error',);
        expect(second.result.errorMessage,).toContain('There is no eligible writer-pool member:',);
        expect(second.result.errorMessage,).toContain(SPENT_QUOTA_BODY_ERROR,);
      },
    },),
    it({
      name: 'asks the members again once their holds have passed',
      fn: async function holdsEnd(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        /**
         Whether this request's members still answer that their quota is spent.
         */
        const spending = { firstRequest: true, };
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return spending.firstRequest
              ? immediate({ model, errorMessage: SPENT_QUOTA, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls,).toHaveLength(WRITER_TARGETS.length,);
        // After every hold has passed, the head is asked again and answers.
        spending.firstRequest = false;
        clock.now += FAILED_REQUEST_HOLD_MS + 1;
        const answered = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls,).toHaveLength(WRITER_TARGETS.length + 1,);
        expect([answered.result.provider, answered.result.model, answered.result.stopReason,],).toEqual([
          HEAD.provider,
          HEAD.id,
          'stop',
        ],);
      },
    },),

    //endregion Every member spent
  ],
},);
