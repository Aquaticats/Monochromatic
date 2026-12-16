/**
 A member's answer that it did not begin responding in time is the member's own failure: the request
 goes on before any output, and a longer answer that merely quotes the sentence is not taken for it.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import {
  isRetryableAssistantError,
  type AssistantMessageEvent,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, {
  answersWithSentence,
  FAILED_REQUEST_HOLD_MS,
  isNoResponseInTimeFailure,
  NO_RESPONSE_IN_TIME_SENTENCE,
  TRANSIENT_PROVIDER_SENTENCES,
} from '../dist/final/node/index.mjs';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  NO_RESPONSE_IN_TIME_TEXT,
  noResponseInTimeStream,
} from './no-response-in-time-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/**
 Writer head and the member after it.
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
 Clock reading the log case holds while it runs, whose millisecond field is `429`, so the time the
 console sink prints before the pool's message carries those digits.

 Made up: no capture; the boundary is that a logged time may carry the digits of a rate limit's
 status while the pool's own wording names none.
 */
const MOVE_LOG_TIME = Date.UTC(2_026, 11, 4, 21, 34, 9, 429,);

/**
 An answer about this round's own work that quotes the recorded sentence inside it.

 Made up: no run recorded a member answering this, and the boundary is that the sentence is in it
 while the answer itself is about the work the writer was given.
 */
const QUOTING_ANSWER = `${NO_RESPONSE_IN_TIME_TEXT} The handover for this round says a member `
  + 'answered that, and the writer was asked to read the handover before it changed anything.';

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
  name: 'a member that did not begin responding in time',
  // The hold case replaces a process-wide clock and the log case captures the console, so the cases
  // run one at a time.
  concurrency: 1,
  children: [
    //region The reading

    describe({
      name: isNoResponseInTimeFailure.name,
      children: [
        it({
          name: 'reads the sentence as the two runs recorded it',
          fn: async () => {
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'error',
                errorMessage: NO_RESPONSE_IN_TIME_TEXT,
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads it as the adapter reports a body whose error was an object',
          fn: async () => {
            // The recorded text carries no marks at all, and the adapter's message is the same text
            // when the frame's `error` is a bare JSON string, so a member that answered from a stream
            // shaped the other way reads the same.
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'error',
                errorMessage: `"${NO_RESPONSE_IN_TIME_TEXT}"`,
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads it with the whitespace an answer can carry around it',
          fn: async () => {
            // Made up: no capture, and the boundary is that an answer's own line ending around the
            // sentence is not another answer.
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'error',
                errorMessage: `\n  ${NO_RESPONSE_IN_TIME_TEXT}\n`,
              },
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not read the sentence inside a longer answer about the run’s own work',
          fn: async () => {
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'error',
                errorMessage: QUOTING_ANSWER,
              },
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read an answer that opens with a status, whatever it quotes',
          fn: async () => {
            // Made up: no capture; boundary is that a status a provider documents as the request's own
            // fault decides what the answer is, as it does for every sentence beside this one.
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'error',
                errorMessage: `400 ${NO_RESPONSE_IN_TIME_TEXT}`,
              },
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not read a successful message',
          fn: async () => {
            expect(isNoResponseInTimeFailure({
              message: {
                stopReason: 'stop',
                errorMessage: NO_RESPONSE_IN_TIME_TEXT,
              },
            },),).toBe(false,);
          },
        },),
      ],
    },),
    it({
      name: 'is the sentence the fixture quotes, in the list the pool reads',
      fn: async () => {
        // The fixture holds the capture with the capitals the provider wrote and the pool holds the
        // folded wording, so the two are held to each other rather than typed twice.
        expect(NO_RESPONSE_IN_TIME_SENTENCE.wording,).toBe(NO_RESPONSE_IN_TIME_TEXT.toLowerCase(),);
        expect(TRANSIENT_PROVIDER_SENTENCES,).toContain(NO_RESPONSE_IN_TIME_SENTENCE,);
        // Every sentence names the day a kept run first recorded it and where its capture is written.
        // The day is held to the one shape this package writes by round-tripping it: a value that is not
        // already `YYYY-MM-DD` does not come back from its own ISO string unchanged.
        for (const sentence of TRANSIENT_PROVIDER_SENTENCES) {
          expect(new Date(sentence.firstSeen,).toISOString(),).toContain(`${sentence.firstSeen}T`,);
          expect(sentence.capture,).toContain('doc/captures.md',);
        }
      },
    },),
    it({
      name: 'reads each sentence the way its own entry says',
      fn: async () => {
        // The two entries that are read anywhere still read a text that carries them, and the entry read
        // as the whole answer does not: the reading is the entry's, not one rule for the list.
        expect(answersWithSentence({
          text: `a gateway relayed: ${NO_RESPONSE_IN_TIME_TEXT}`,
          sentence: NO_RESPONSE_IN_TIME_SENTENCE,
        },),).toBe(false,);
        for (const sentence of TRANSIENT_PROVIDER_SENTENCES) {
          if (sentence.reading !== 'anywhere in the answer')
            continue;
          expect(answersWithSentence({
            text: `a gateway relayed: ${sentence.wording}`,
            sentence,
          },),).toBe(true,);
        }
      },
    },),

    //endregion The reading

    //region Before any output

    it({
      name: 'does not end the request at the member that answered it, and the next member answers',
      fn: async function beforeOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? noResponseInTimeStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The request goes on with the same transcript, so the member after this one answers it.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(calls.every(call => call.context === TRANSCRIPT,),).toBe(true,);
        // The failing member's answer reaches no one, and the caller holds one start for one answer.
        expect(countOf(events, 'start',),).toBe(1,);
        expect(countOf(events, 'error',),).toBe(0,);
        expect([result.provider, result.model,],).toEqual([SECOND.provider, SECOND.id,],);
      },
    },),
    it({
      name: 'moves the reviewer pool on the same way',
      fn: async function reviewerPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? noResponseInTimeStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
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
        // The console sink prints the record's time before the message, so a clock whose millisecond
        // field is 429 makes the whole line carry those digits while the wording names no status.
        ctx.sinon.stub(Date, 'now',).callsFake(() => MOVE_LOG_TIME,);
        const warn = ctx.sinon.stub(console, 'warn',);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? noResponseInTimeStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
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
          .filter(line => line.includes('did not begin responding',),);
        expect(moves,).toHaveLength(1,);
        const line = moves.at(0,) ?? '';
        /**
         Message the logger was given, apart from the level and the record's own time the console sink
         prints before it in two brackets: this case's clock puts 429 in that time's millisecond field,
         so the wording is read after them.
         */
        const levelEnd = line.indexOf('] ',);
        const body = line.slice(line.indexOf('] ', levelEnd + 2,) + 2,);
        expect(line,).toContain(labelOf(HEAD,),);
        expect(line,).toContain(String(FAILED_REQUEST_HOLD_MS,),);
        // The wording separates this answer from a rate limit and from a server error.
        expect(body,).not.toContain('429',);
        expect(line,).not.toContain('HTTP',);
      },
    },),
    it({
      name: 'holds the member that answered it so the next request starts after it',
      fn: async function holdAfterTheAnswer(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? noResponseInTimeStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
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

    //endregion Before any output

    //region After output

    it({
      name: 'ends at the member after its answer had begun, in a wording Pi\'s own retry repeats',
      fn: async function afterOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return calls.length === FIRST_ATTEMPT
              ? noResponseInTimeStream({
                model,
                context: TRANSCRIPT,
                ...(member === undefined ? {} : { options: member, }),
                exposed: 'thinking',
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
        // Pi's own retry repeats the pool's wording and reads nothing in the member's own sentence,
        // which is why a run ended on that sentence before this rule existed.
        expect(isRetryableAssistantError(result,),).toBe(true,);
        expect(isRetryableAssistantError({
          ...result,
          errorMessage: NO_RESPONSE_IN_TIME_TEXT,
        },),).toBe(false,);
        // The member's own sentence is kept, so a person reads what it said.
        expect(result.errorMessage,).toContain(labelOf(HEAD,),);
        expect(result.errorMessage,).toContain(NO_RESPONSE_IN_TIME_TEXT,);
      },
    },),

    //endregion After output

    //region Every member answering it

    it({
      name: 'names each member and what it answered when every member answers it',
      fn: async function everyMemberAnswered() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return immediate({
              model,
              errorMessage: NO_RESPONSE_IN_TIME_TEXT,
            },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Every member is asked once, which is the number of tries a completion failure that never
        // goes away gets.
        expect(calls.map(call => labelOf(call.model,),),).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        expect(result.stopReason,).toBe('error',);
        // The reason is named, and what each member answered survives in it.
        expect(result.errorMessage,).toContain('No writer-pool member completed this request',);
        for (const target of WRITER_TARGETS)
          expect(result.errorMessage,).toContain(labelOf(target,),);
        expect(result.errorMessage,).toContain(NO_RESPONSE_IN_TIME_TEXT,);
        // Every member able to hold the request has just answered this, so Pi's retry would ask the
        // same members again and the failure carries no wording its classifier reads.
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),

    //endregion Every member answering it

    //region An answer that only quotes the sentence

    it({
      name: 'ends at the member whose longer answer quotes the sentence, asking no other member',
      fn: async function quotingAnswer() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({
                model,
                errorMessage: QUOTING_ANSWER,
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The answer is about the work, so it is the member's answer to this request and no later
        // member may answer the same transcript in its place.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(recordLabel(result,),).toBe(labelOf(HEAD,),);
        expect(result.errorMessage,).toBe(QUOTING_ANSWER,);
      },
    },),

    //endregion An answer that only quotes the sentence
  ],
},);
