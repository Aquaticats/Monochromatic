/**
 A policy stop moves a request once before output, and ends it when a second member stops or after output.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  isRetryableAssistantError,
  lazyStream,
  type Api,
  type AssistantMessage,
  type AssistantMessageEventStream,
  type Model,
  type SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import extension from '../dist/final/node/index.mjs';
import {
  BLOCKED_BY_LABEL_STOP_TEXT,
  POLICY_STOP_TEXT,
  policyStopStream,
} from './policy-stop-fixture.ts';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';
import { SERVER_ERROR_500_COMPOSED, } from './server-error-fixture.ts';
import { failingAfterOutputStream, } from './stand-in-member-streams-fixture.ts';
import {
  assistant,
  collect,
  fixture,
  immediate,
  poolModel,
  rateLimitRefusal,
  RATE_LIMIT_STATUS,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/**
 Reviewer pool in its decided order; OpenAI's advisory reaches a member only as relayed text.
 No pool has an OpenAI member since 2026-11-19.
 */
const [QWEN, SYNTHETIC,] = REVIEWER_TARGETS;

/** Writer members in the order every request asks them. */
const [WRITER_HEAD, WRITER_SECOND, WRITER_THIRD, WRITER_FOURTH,] = WRITER_TARGETS;

/**
 Block wordings that name no OpenAI opening: the recorded message, and a variant with another label.
 The variant is a made-up boundary: only the stable `blocked by label` part is read, never the label.
 */
const BLOCKED_BY_LABEL_MESSAGES = {
  'the recorded block wording': BLOCKED_BY_LABEL_STOP_TEXT,
  'the same wording with another label': "Response content blocked by label 'Violence'.",
} as const;

/** Retry timing a 429 carries, so a member that was rate-limited is held afterwards. */
const RETRY_AFTER_SECONDS = 60;

/**
 Retry policy that leaves the pool no wait to take.

 That member's window is then left to the pool's own failure instead of being waited out, which is what
 this suite's cases read: they are about which refusal ends a request, not about how long it holds.
 */
const NO_WAIT_SETTINGS = { retry: { maxAgentDelayMs: 0, }, } as const;

/**
 Advisories that carry OpenAI's own policy-stop opening, which is what may move a request on.

 The first is the recorded text the fixture documents. The other two are variants of that capture,
 not captures of their own: one truncated after the first sentence, one with a straight apostrophe.
 */
const OPENAI_POLICY_MESSAGES = {
  'the recorded advisory': POLICY_STOP_TEXT,
  'the advisory truncated after its first sentence': 'This content was flagged for possible cybersecurity risk.',
  'the recorded advisory with a straight apostrophe': POLICY_STOP_TEXT.replace('’', '\'',),
} as const;

/**
 Policy text that names no OpenAI opening.

 Hand-written stand-ins: no producer source and no capture on record emits these labels. They exist
 only to prove that another policy wording moves the request on before output too.
 */
const OTHER_POLICY_MESSAGES = {
  'a possible-risk sentence': 'Request flagged as a possible risk',
  'a content-filter label': 'Rejected by the content-filter. Contact support.',
  'a safety_policy label': 'Blocked by safety_policy. Contact support.',
  'a safety-violation label': 'Blocked for a safety violation. Contact support.',
  'a policy-violation label': 'Blocked for a policy violation. Contact support.',
} as const;

/** Member-attributed preface the package writes on a terminal policy stop. */
function stoppedBy(member: {
  readonly provider: string;
  readonly id: string;
},): string {
  return `${labelOf(member,)} stopped the request under its content policy, so start a fresh run:`;
}

/** Member-attributed preface the package writes when two members stopped the request. */
function stoppedByBoth(
  first: {
    readonly provider: string;
    readonly id: string;
  },
  second: {
    readonly provider: string;
    readonly id: string;
  },
): string {
  return `${labelOf(first,)} and ${labelOf(second,)} stopped the request under their content policies, so start a fresh run:`;
}

/**
 Mixed failure orders one request can meet, each row stating which rule applies to each failure.
 A rate limit, a server error, and a policy stop each move the request on, and only a second policy
 stop ends it, naming the two members that stopped it.
 */
const ORDER_ROWS = [
  {
    name: 'a rate limit, then a server error, then a block, then an answer',
    kinds: ['429', '500', 'blocked', 'ok',],
    asked: [0, 1, 2, 3,],
    stopReason: 'stop',
    answeredBy: 3,
    message: '',
  },
  {
    name: 'a block, then a rate limit, then a second block ends naming both stopped members',
    kinds: ['blocked', '429', 'blocked',],
    asked: [0, 1, 2,],
    stopReason: 'error',
    message: `${stoppedByBoth(WRITER_TARGETS[0], WRITER_TARGETS[2],)} ${BLOCKED_BY_LABEL_STOP_TEXT}`,
  },
  {
    name: 'a server error, then a block, then an answer',
    kinds: ['500', 'blocked', 'ok',],
    asked: [0, 1, 2,],
    stopReason: 'stop',
    answeredBy: 2,
    message: '',
  },
  {
    name: 'a block, then a server error, then a second block ends naming both stopped members',
    kinds: ['blocked', '500', 'blocked',],
    asked: [0, 1, 2,],
    stopReason: 'error',
    message: `${stoppedByBoth(WRITER_TARGETS[0], WRITER_TARGETS[2],)} ${BLOCKED_BY_LABEL_STOP_TEXT}`,
  },
  {
    name: 'a block, then OpenAI’s policy stop ends naming both stopped members',
    kinds: ['blocked', 'stop',],
    asked: [0, 1,],
    stopReason: 'error',
    message: `${stoppedByBoth(WRITER_TARGETS[0], WRITER_TARGETS[1],)} ${POLICY_STOP_TEXT}`,
  },
] as const;

/**
 `provider/id` of an assistant record, whose `model` field names the physical model that answered.

 @param message - terminal assistant record

 @returns exact member label the record names
 */
function recordLabel(message: AssistantMessage,): string {
  return `${message.provider}/${message.model}`;
}

/**
 Injected retry wording, a hand-written stand-in that no producer emits: it exists to show that
 every span Pi's classifier would retry is removed while the advisory around it survives.
 */
const INJECTED_RETRY_WORDS = 'Server_busy, RAtE-Limit, and please retry your request. Reference abc429xyz.';

/** Independent classifier examples across the literal, separated, status, and fetch match shapes. */
const TRANSIENT_SPANS = [
  'Service is temporarily unavailable',
  'Provider/returned_an error',
  'networkerror',
  'HTTP2 stream failed',
  'HTTP/2 stream failed',
  'request to https://stand-in.example/path failed, reason:',
  'ResourceExhausted',
  'timed out',
  'server_busy',
  '503',
] as const;

/** Near matches and Unicode text must be preserved, not removed with the retry spans. */
const RETAINED_DETAIL = 'Reference İ😀abc429xyz, 1503, and rate\nlimit.';

/**
 Build the policy stop through the installed adapter for the transcript under test.

 @param model - member whose stream carries the advisory

 @param options - request options the pool forwarded to the member

 @param exposedText - text the member streams before the stop

 @returns physical stream from the installed Responses adapter
 */
function advisoryStop({
  model,
  options,
  exposedText,
}: {
  readonly model: Model<Api>;
  readonly options?: SimpleStreamOptions;
  readonly exposedText?: string;
},): AssistantMessageEventStream {
  return policyStopStream({
    model,
    context: TRANSCRIPT,
    ...(options === undefined ? {} : { options, }),
    ...(exposedText === undefined ? {} : { exposedText, }),
  },);
}

/**
 Answer one member with a 429 that carries retry timing through the response hook.

 Stand-in for a shape no installed adapter emits: each of them calls `onResponse` after a successful
 response alone (`@earendil-works/pi-ai` dist/api/openai-completions.js:203, dist/api/openai-
 responses.js:155), so a real 429 never reaches the plugin this way. The hook path is kept for an
 adapter that starts exposing failed responses.

 @param model - physical member

 @param options - request options the pool forwarded

 @param message - provider text inside the refusal body

 @returns physical stream that fails with the refusal
 */
function rateLimited({
  model,
  options,
  message,
}: {
  readonly model: Model<Api>;
  readonly options?: SimpleStreamOptions;
  readonly message: string;
},): AssistantMessageEventStream {
  return lazyStream(model, async function refused() {
    await options?.onResponse?.({
      status: RATE_LIMIT_STATUS,
      headers: { 'Retry-After': String(RETRY_AFTER_SECONDS,), },
    }, model,);
    return immediate({
      model,
      errorMessage: rateLimitRefusal({
        model,
        message,
      },),
    },);
  },);
}

/**
 Attempts a pool makes when one member has answered or refuses: the first one it dispatches.
 */
const FIRST_ATTEMPT = 1;

/**
 Attempts a pool makes when a second member is asked as well.
 */
const SECOND_ATTEMPT = 2;
await describe({
  name: 'policy stop routing',
  // One case at a time: the log case stubs the shared console sink, which concurrent cases would call.
  concurrency: 1,
  children: [
    it({
      name: 'moves the request on when a member relays OpenAI’s advisory before output',
      fn: async function relayMovesOn() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return labelOf(model,) === labelOf(WRITER_HEAD,)
              ? advisoryStop({
                model,
                ...(member === undefined ? {} : { options: member, }),
              },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
        expect(recordLabel(result,),).toBe(labelOf(WRITER_SECOND,),);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'moves the request on when a reviewer member relays OpenAI’s advisory before output',
      fn: async function reviewerRelay() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return labelOf(model,) === labelOf(QWEN,)
              ? immediate({ model, errorMessage: POLICY_STOP_TEXT, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(QWEN,), labelOf(SYNTHETIC,),],);
        expect([result.provider, result.model,],).toEqual([SYNTHETIC.provider, SYNTHETIC.id,],);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'ends after exposed output with the member and the provider advisory',
      fn: async function exposedOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, options: member, }) {
            return advisoryStop({
              model,
              ...(member === undefined ? {} : { options: member, }),
              exposedText: 'Partial answer',
            },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
        expect(events.at(0,)
          ?.type,)
          .toBe('start',);
        expect(events.some(event => event.type === 'text_delta',),).toBe(true,);
        expect(events.at(-1,)
          ?.type,)
          .toBe('error',);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(`${stoppedBy(WRITER_HEAD,)} ${POLICY_STOP_TEXT}`,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    it({
      name: 'ends on the second stop before output, naming both members',
      fn: async function everyMemberStopped() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: POLICY_STOP_TEXT, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
        expect(events.map(event => event.type,),).toEqual(['start', 'error',],);
        expect(recordLabel(result,),).toBe(labelOf(WRITER_SECOND,),);
        expect(result.errorMessage,).toBe(`${stoppedByBoth(WRITER_HEAD, WRITER_SECOND,)} ${POLICY_STOP_TEXT}`,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    ...Object.entries(OPENAI_POLICY_MESSAGES,).map(function policyMessage([label, errorMessage,],) {
      return it({
        name: `moves the request on for ${label} from a non-OpenAI member`,
        fn: async function policyStop() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) {
              return labelOf(model,) === labelOf(WRITER_HEAD,)
                ? immediate({ model, errorMessage, },)
                : immediate({ model, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
          expect(result.stopReason,).toBe('stop',);
        },
      },);
    },),
    ...Object.entries(OTHER_POLICY_MESSAGES,).map(function otherVendorStop([label, errorMessage,],) {
      return it({
        name: `moves the request on for ${label} before any output`,
        fn: async function movesOnce() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) {
              return labelOf(model,) === labelOf(WRITER_HEAD,)
                ? immediate({ model, errorMessage, },)
                : immediate({ model, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
          expect(result.stopReason,).toBe('stop',);
        },
      },);
    },),
    ...Object.entries(BLOCKED_BY_LABEL_MESSAGES,).map(function blockedByLabel([label, errorMessage,],) {
      return it({
        name: `moves the request on for ${label} before any output`,
        fn: async function blockedMove() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) {
              return labelOf(model,) === labelOf(WRITER_HEAD,)
                ? immediate({ model, errorMessage, },)
                : immediate({ model, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
          expect(recordLabel(result,),).toBe(labelOf(WRITER_SECOND,),);
          expect(result.stopReason,).toBe('stop',);
        },
      },);
    },),
    it({
      name: 'logs each move with both members and the label, never the request id or message',
      fn: async function moveLog(ctx,) {
        const info = ctx.sinon.stub(console, 'info',);
        /**
         Stand-in request id: the capture's id is not recorded, and the boundary is that no logged line
         carries it.
         */
        const requestId = 'stand-in-request-id';
        const blockMessage = `${BLOCKED_BY_LABEL_STOP_TEXT} Request ID: ${requestId}`;
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return labelOf(model,) === labelOf(WRITER_HEAD,)
              ? immediate({ model, errorMessage: blockMessage, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The console sink emits on a later turn than the request resolves.
        await setImmediate();
        const moves = info.getCalls()
          .map(call => String(call.args.at(0,),),)
          .filter(line => line.includes('moving the request from',),);
        expect(moves,).toHaveLength(1,);
        const line = moves.at(0,) ?? '';
        expect(line,).toContain(labelOf(WRITER_HEAD,),);
        expect(line,).toContain(labelOf(WRITER_SECOND,),);
        expect(line,).toContain('Jailbreak',);
        expect(line,).not.toContain(requestId,);
        expect(line,).not.toContain(BLOCKED_BY_LABEL_STOP_TEXT,);
      },
    },),
    it({
      name: 'does not move on when a refusal merely quotes the blocked-by-label wording',
      fn: async function quotedBlocked() {
        /**
         Hand-written stand-in: a refusal whose own text quotes the block sentence later in the text.
         Only a reply that opens with the wording is the provider's block.
         */
        const quoting = `400 invalid_request_error: the prompt repeats ${BLOCKED_BY_LABEL_STOP_TEXT} three times`;
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: quoting, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(quoting,);
      },
    },),
    it({
      name: 'ends after exposed output on the blocked-by-label wording',
      fn: async function blockedAfterOutput() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return labelOf(model,) === labelOf(WRITER_HEAD,)
              ? failingAfterOutputStream({ model, errorMessage: BLOCKED_BY_LABEL_STOP_TEXT, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { events, result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
        expect(events.some(event => event.type === 'text_delta',),).toBe(true,);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(`${stoppedBy(WRITER_HEAD,)} ${BLOCKED_BY_LABEL_STOP_TEXT}`,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    it({
      name: 'asks no policy-blocked member again in the same session',
      fn: async function stickyMember() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return labelOf(model,) === labelOf(WRITER_HEAD,)
              ? immediate({ model, errorMessage: BLOCKED_BY_LABEL_STOP_TEXT, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.stopReason,).toBe('stop',);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,), labelOf(WRITER_SECOND,),],);
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(second.result.stopReason,).toBe('stop',);
        expect(second.result.provider,).toBe(WRITER_SECOND.provider,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(WRITER_HEAD,),
          labelOf(WRITER_SECOND,),
          labelOf(WRITER_SECOND,),
        ],);
      },
    },),
    it({
      name: 'does not move on when a refusal merely quotes OpenAI’s sentence',
      fn: async function quotedOpening() {
        /**
         Hand-written stand-in: a refusal whose own text quotes the stock sentence as evidence of a
         repeated prompt, the shape the second review measured for a quoting refusal.
         */
        const quoting = `400 invalid_request_error: the prompt repeats ${POLICY_STOP_TEXT} three times`;
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: quoting, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toContain(quoting,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    it({
      name: 'ends the request when only a 429 body quotes OpenAI’s opening',
      fn: async function sanitizeRefusal() {
        const message = `${POLICY_STOP_TEXT}. ${INJECTED_RETRY_WORDS}`;
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) {
            return labelOf(model,) === labelOf(WRITER_HEAD,)
              ? immediate({ model, errorMessage: rateLimitRefusal({ model, message, },), },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toContain(stoppedBy(WRITER_HEAD,),);
        expect(result.errorMessage,).toContain(POLICY_STOP_TEXT,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    it({
      name: 'a 429 that merely mentions possible risk stays a retryable rate limit',
      fn: async function riskMentionInRateLimit() {
        /**
         Completions refusal that names risk without OpenAI's opening.
         Hand-written stand-in: no capture on record pairs this wording with a 429, and it exists to
         prove that a risk mention inside a rate limit stays a rate limit.
         */
        const message = 'Too many requests while we assess possible risk';
        const { provider, calls, options, } = await fixture({
          extension,
          models: [QWEN,],
          settings: NO_WAIT_SETTINGS,
          play({ model, options: member, }) {
            return rateLimited({
              model,
              ...(member === undefined ? {} : { options: member, }),
              message,
            },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const refused = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(refused.result.errorMessage,).toBe(rateLimitRefusal({ model: QWEN, message, },),);
        expect(isRetryableAssistantError(refused.result,),).toBe(true,);
        const held = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(held.result.errorMessage,).toContain(`${labelOf(QWEN,)} is held until`,);
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
      },
    },),
    it({
      name: 'a 429 that carries OpenAI’s opening is a policy stop and records no retry window',
      fn: async function openingOutranksRateLimit() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: [QWEN,],
          play({ model, options: member, }) {
            return rateLimited({
              model,
              ...(member === undefined ? {} : { options: member, }),
              message: POLICY_STOP_TEXT,
            },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const stopped = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The refusal's bare `429` status is a retry span Pi would act on, so the record masks it
        // and keeps the advisory that follows it.
        expect(stopped.result.errorMessage,).toContain(stoppedBy(QWEN,),);
        expect(stopped.result.errorMessage,).toContain(POLICY_STOP_TEXT,);
        expect(isRetryableAssistantError(stopped.result,),).toBe(false,);
        const askedAgain = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.length,).toBe(SECOND_ATTEMPT,);
        expect(askedAgain.result.errorMessage,).toBe(stopped.result.errorMessage,);
      },
    },),
    ...TRANSIENT_SPANS.map(function retrySpan(span,) {
      return it({
        name: `masks Pi retry span ${span} without changing adjacent advisory text`,
        fn: async function maskOnlyTransientSpan() {
          /**
           Advisory carrying one Pi retry span beside text that must survive.
           */
          const errorMessage = `${POLICY_STOP_TEXT}. ${RETAINED_DETAIL} (${span})`;
          const { provider, options, } = await fixture({
            extension,
            models: [WRITER_HEAD,],
            play({ model, }) {
              expect(
                isRetryableAssistantError(assistant({ model, errorMessage, },),),
              ).toBe(true,);
              return immediate({ model, errorMessage, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(result.errorMessage,).toBe(`${stoppedBy(WRITER_HEAD,)} ${POLICY_STOP_TEXT}. ${RETAINED_DETAIL} ([omitted])`,);
          expect(isRetryableAssistantError(result,),).toBe(false,);
        },
      },);
    },),
    it({
      name: 'an ordinary error still ends the request without a policy move',
      fn: async function ordinaryError() {
        // A failure that names no size and no policy: the request ends at the member that produced it,
        // which is what a policy move must not do.
        /**
         Error text this case's member answers with.
         */
        const errorMessage = '400 The request was malformed';
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(result.errorMessage,).toBe(errorMessage,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(WRITER_HEAD,),],);
      },
    },),
    ...ORDER_ROWS.map(function orderRow(row,) {
      return it({
        name: row.name,
        fn: async function orderedFailures() {
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, }) {
              const kind = row.kinds[calls.length - 1];
              if (kind === 'stop')
                return immediate({ model, errorMessage: POLICY_STOP_TEXT, },);
              if (kind === 'blocked')
                return immediate({ model, errorMessage: BLOCKED_BY_LABEL_STOP_TEXT, },);
              if (kind === '429')
                return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
              if (kind === '500')
                return immediate({ model, errorMessage: SERVER_ERROR_500_COMPOSED, },);
              return immediate({ model, },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(calls.map(call => labelOf(call.model,),),).toEqual(row.asked.map(function labelOfTarget(target,) {
            return labelOf(WRITER_TARGETS[target],);
          },),);
          expect(result.stopReason,).toBe(row.stopReason,);
          if ('answeredBy' in row) {
            expect(result.provider,).toBe(WRITER_TARGETS[row.answeredBy].provider,);
            expect(result.model,).toBe(WRITER_TARGETS[row.answeredBy].id,);
          }
          else {
            expect(result.errorMessage,).toBe(row.message,);
            expect(isRetryableAssistantError(result,),).toBe(false,);
          }
        },
      },);
    },),
    it({
      name: 'keeps the reviewer pool unchanged',
      fn: async function reviewerPool() {
        const { provider, calls, options, } = await fixture({
          extension,
          play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual(REVIEWER_TARGETS.map(target => labelOf(target,),),);
      },
    },),
  ],
},);
