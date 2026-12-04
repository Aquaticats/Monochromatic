/**
 A member's own backend failure is left to Pi's retry after output, and moves the request on before any.
 @module
 */

import {
  isRetryableAssistantError,
  type AssistantMessageEvent,
} from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension from '../dist/final/node/index.mjs';
import {
  BACKEND_FAILURE_TEXT,
  backendFailureStream,
} from './backend-failure-fixture.ts';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/**
 Writer head, the member every request starts at, and the member after it.
 */
const [HEAD, SECOND,] = WRITER_TARGETS;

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

await describe({
  name: 'a member whose own inference backend failed',
  // The cases share one process-wide pool hold, so they run one at a time.
  concurrency: 1,
  children: [
    it({
      name: 'hands Pi the recorded frame unchanged, which nothing retries',
      fn: async function unchangedToday() {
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
        // The installed adapter reports the recorded text byte for byte, so this control rests on the
        // capture rather than on a sentence the suite typed.
        expect(result.errorMessage,).toBe(BACKEND_FAILURE_TEXT,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(countOf(events, 'start',),).toBe(1,);
        expect(result.stopReason,).toBe('error',);
        // Nothing Pi's own retry classifier reads is in the member's sentence, so a run ends here.
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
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
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Part of an answer reached Pi, so no second member's events may follow it: the request ends at
        // the member that failed, in a wording Pi's own retry repeats.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(isRetryableAssistantError(result,),).toBe(true,);
        // The member's own sentence is kept, so a person reads what it said.
        expect(result.errorMessage,).toContain(labelOf(HEAD,),);
        expect(result.errorMessage,).toContain(BACKEND_FAILURE_TEXT,);
        // Pi's retry asks the request again with that attempt left out; the pool holds the member, so
        // the repeated request starts at the next one.
        const retried = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(retried.result.provider,).toBe(SECOND.provider,);
        expect(retried.result.model,).toBe(SECOND.id,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
      },
    },),
  ],
},);
