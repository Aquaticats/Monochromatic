/**
 A member's server error before any output moves the request on, and the member is held for a while.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  createAssistantMessageEventStream,
  lazyStream,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { FAILED_REQUEST_HOLD_MS, } from '../dist/final/node/index.mjs';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  GATEWAY_ERRORS_COMPOSED,
  REQUEST_FAULT_400,
  SERVER_ERROR_NAMING_A_TRANSPORT_CODE,
  SERVER_ERROR_500_COMPOSED,
  SERVER_ERROR_500_QUOTED,
} from './server-error-fixture.ts';
import {
  assistant,
  collect,
  finish,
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
 First attempt a pool makes, the one the failing member gets.
 */
const FIRST_ATTEMPT = 1;

/**
 HTTP status the adapter exposes in the case that reads a server error from the response.

 Made up as a value: the boundary is that an exposed status decides, and no capture of a 500 through
 the response hook exists on this machine. The status is one the pool moves on from
 (`doc/captures.md`, "Made-up texts").
 */
const EXPOSED_STATUS = 500;

/**
 A failure whose text names no status, so only the exposed one can move the request on.

 Made up: boundary is the status the response hook exposed
 (`doc/captures.md`, "Made-up texts").
 */
const NO_STATUS_IN_TEXT = 'Provider returned an error';

/**
 Every server error that moves a request on, named by its source class.
 */
const SERVER_ERRORS = {
  'the recorded 500, in the quoted form the three sessions hold': SERVER_ERROR_500_QUOTED,
  'a 500 a Completions adapter composed from a JSON body': SERVER_ERROR_500_COMPOSED,
  ...GATEWAY_ERRORS_COMPOSED,
} as const;

await describe({
  name: 'a member that answered a server error',
  // Every case here reads or replaces a process-wide clock or the console, so the cases run one at a
  // time rather than beside each other.
  concurrency: 1,
  children: [
    //region Before any output

    ...Object.entries(SERVER_ERRORS,)
      .map(function serverError([name, errorMessage,],) {
        return it({
          name: `moves on from ${name} before any output`,
          fn: async function serverErrorHandoff() {
            const { provider, calls, options, } = await fixture({
              extension,
              play({ model, }) {
                return calls.length === FIRST_ATTEMPT
                  ? immediate({ model, errorMessage, },)
                  : immediate({ model, },);
              },
            },);
            const model = poolModel({ provider, id: 'writer-pool', },);
            const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
            expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
            expect(result.provider,).toBe(SECOND.provider,);
            expect(result.model,).toBe(SECOND.id,);
            expect(result.stopReason,).toBe('stop',);
          },
        },);
      },),
    it({
      name: 'moves the reviewer pool on from the same server error',
      fn: async function reviewerPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SERVER_ERROR_500_QUOTED, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.provider,).toBe(SECOND.provider,);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'moves on from a server error whose body names a transport code',
      fn: async function serverErrorNamingATransportCode() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SERVER_ERROR_NAMING_A_TRANSPORT_CODE, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The member answered with a status, so the move is the server error's own and the request is
        // answered further along, exactly as for a status the text does not carry.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'moves on from a server error its adapter exposed without the text naming it',
      fn: async function exposedStatus() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            if (calls.length !== FIRST_ATTEMPT)
              return immediate({ model, },);
            return lazyStream(model, async function reply() {
              await member?.onResponse?.({
                status: EXPOSED_STATUS,
                headers: {},
              }, model,);
              return immediate({ model, errorMessage: NO_STATUS_IN_TEXT, },);
            },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.stopReason,).toBe('stop',);
      },
    },),

    //endregion Before any output

    //region What must not move on

    it({
      name: 'does not move on from a status a provider documents as the request\'s own fault',
      fn: async function requestFault() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: REQUEST_FAULT_400, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // A second member answers whenever a refusal moves on, so one call proves this ended here.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(REQUEST_FAULT_400,);
      },
    },),
    it({
      name: 'does not move on from a server error after output was exposed',
      fn: async function afterOutput() {
        /**
         Text the member exposed before it failed, so the caller already saw an answer.
         */
        const shown = 'Fixture answer cut short by a server error';
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            const stream = createAssistantMessageEventStream();
            /**
             Partial message whose text the member exposed before the server error.
             */
            const partial = assistant({ model, },);
            partial.content.push({ type: 'text', text: shown, },);
            stream.push({ type: 'start', partial, },);
            stream.push({ type: 'text_start', contentIndex: 0, partial, },);
            finish({ stream, message: assistant({ model, errorMessage: SERVER_ERROR_500_QUOTED, },), },);
            return stream;
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(events.map(event => event.type,),).toEqual(['start', 'text_start', 'error',],);
        expect(result.errorMessage,).toBe(SERVER_ERROR_500_QUOTED,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
      },
    },),
    it({
      name: 'returns the last server error as it arrived when every member answers the same way',
      fn: async function exhaustedPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: SERVER_ERROR_500_QUOTED, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        expect(result.stopReason,).toBe('error',);
        expect(result.provider,).toBe(WRITER_TARGETS.at(-1,)
          ?.provider,);
        expect(result.errorMessage,).toBe(SERVER_ERROR_500_QUOTED,);
      },
    },),

    //endregion What must not move on

    //region The hold

    it({
      name: 'holds the member that answered a server error so the next request skips it',
      fn: async function holdAfterAServerError(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SERVER_ERROR_500_QUOTED, },)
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
    it({
      name: 'asks the held members anyway when no other member can be tried',
      fn: async function heldPoolStillTries(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: SERVER_ERROR_500_QUOTED, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.stopReason,).toBe('error',);
        clock.now += FAILED_REQUEST_HOLD_MS / 2;
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(second.result.errorMessage,).toBe(SERVER_ERROR_500_QUOTED,);
        // Every registered member, in the pool's order, on each request: the count comes from the
        // fixture, not from a number written here.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          ...WRITER_TARGETS.map(target => labelOf(target,),),
          ...WRITER_TARGETS.map(target => labelOf(target,),),
        ],);
      },
    },),
    it({
      name: 'warns about the move in words of its own, naming the member and the status',
      fn: async function moveLog(ctx,) {
        const warn = ctx.sinon.stub(console, 'warn',);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: SERVER_ERROR_500_QUOTED, },)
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
          .filter(line => line.includes('answered HTTP',),);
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
        expect(line,).toContain(String(EXPOSED_STATUS,),);
        expect(line,).toContain(String(FAILED_REQUEST_HOLD_MS,),);
        // The wording separates a member's server error from a rate limit.
        expect(body,).not.toContain('429',);
      },
    },),

    //endregion The hold
  ],
},);
