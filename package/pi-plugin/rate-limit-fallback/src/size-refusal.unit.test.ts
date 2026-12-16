/**
 A member's refusal for the size of the request is handed to the next member that can hold it, the
 member's own refusal teaches the pool what it holds, and a request no member can hold fails in the
 one wording Pi answers by compacting and asking the turn again.
 @module
 */

import {
  isContextOverflow,
  normalizeContext,
  type Api,
  type AssistantMessageEventStream,
  type Model,
  type TranscriptContext,
} from '@earendil-works/pi-ai';
import { streamSimple as streamCompletions, } from '@earendil-works/pi-ai/api/openai-completions';
import { clampMaxTokensToContext, } from '@earendil-works/pi-ai/api/simple-options';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, {
  estimateRequestTokens,
  isSizeRefusal,
  OVERFLOW_WORDING,
} from '../dist/final/node/index.mjs';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  MEMBER_LIMITS,
  memberLimitsOf,
  paddingAboveWindow,
  paddingBelowWindow,
  paddingNearWindow,
} from './member-limits-fixture.ts';
import {
  SIZE_REFUSAL,
  SIZE_REFUSAL_BODY_ERROR,
  SIZE_REFUSAL_STATUS,
  UNRECOGNIZED_REFUSAL,
  UNRECOGNIZED_REFUSAL_BODY_ERROR,
} from './size-refusal-fixture.ts';
import {
  assistant,
  collect,
  fixture,
  immediate,
  MEMBER_KEY,
  type MemberCall,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';

/**
 Wording a control substitutes for the overflow phrase: it still reports the size, but states no
 overflow, so Pi's installed detector must not read the result as one.
 */
const NOT_AN_OVERFLOW_WORDING = 'is larger than the limit of';

//region The members these cases ask

/**
 Writer members in the pool's order: the head, the member after it, and the member with the largest
 window.
 */
const [HEAD, SECOND, THIRD, LAST,] = WRITER_TARGETS;

/**
 Contract of the head's window and output limit, read from the fixture that records them.
 */
const HEAD_LIMITS = memberLimitsOf(HEAD,);

/**
 Contract of the second member's window and output limit.
 */
const SECOND_LIMITS = memberLimitsOf(SECOND,);

/**
 Window and output limit the last member reports, the pool's largest window.
 */
const LAST_LIMITS = memberLimitsOf(LAST,);

/**
 Size at which a stand-in member refuses a request: its own output limit, the room its answer needs.

 The record's inference is that a member's answer counts against the same window its input does, so a
 member modelled this way refuses a request below the window it publishes. Deriving the threshold from
 the member's own reported output limit keeps it a statement about that member rather than a number
 this suite picked.
 */
const HEAD_REFUSAL_TOKENS: number = HEAD_LIMITS.maxTokens;

/**
 One member with the window and output limit the fixture records for it.

 @param target - catalog record naming the member

 @returns that record carrying the member's own reported limits
 */
function withOwnLimits(target: Model<Api>,): Model<Api> {
  return {
    ...target,
    ...memberLimitsOf(target,),
  };
}

/**
 Every member with the window and output limit the fixture records for it.
 */
const MEMBER_MODELS: readonly Model<Api>[] = WRITER_TARGETS.map(function each(target,) {
  return withOwnLimits(target,);
},);

/**
 System message every case's transcript opens with.

 Made up: it stands for no program's output.
 */
const FIXTURE_SYSTEM_TEXT = 'Fixture system instruction';

//endregion The members these cases ask

//region Requests of a chosen size

/**
 One request carrying the given padding.

 @param padding - user text whose length sets the request's estimated size

 @returns normalized transcript, as Pi hands it to a provider

 @example
 ```ts
 requestCarrying(paddingNearWindow(SECOND_LIMITS.contextWindow));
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
 A request the head publishes room for but refuses, because the room its answer needs is gone.

 Sized below the head's own window and above the size the stand-in refuses at, which is the case the
 record measured on a real member.
 */
const REFUSED_REQUEST: TranscriptContext = requestCarrying(paddingNearWindow(SECOND_LIMITS.contextWindow,),);

/**
 A request the head neither refuses nor is passed over for, below the size it refused.
 */
const SMALLER_REQUEST: TranscriptContext = requestCarrying(paddingBelowWindow(HEAD_REFUSAL_TOKENS,),);

/**
 A request larger than every member's window, so no member is asked at all.
 */
const UNHOLDABLE_REQUEST: TranscriptContext = requestCarrying(paddingAboveWindow(LAST_LIMITS.contextWindow,),);

//endregion Requests of a chosen size

//region Stand-in members

/**
 Answer everywhere, refusing at the members this case names with the recorded size refusal.

 @param refusesAtHead - whether the pool's head refuses a request that outgrows its answer's room

 @returns member behaviour the stand-in host plays

 @example
 ```ts
 refusingAbove({ refusesAtHead: true });
 ```
 */
function refusingAbove({ refusesAtHead, }: { readonly refusesAtHead: boolean },) {
  return function play({ model, context, }: MemberCall,) {
    /**
     Input tokens this request is estimated to carry, by the shipped estimator.
     */
    const tokens = estimateRequestTokens(context,);
    /**
     Whether this member is the one this case scripts to refuse, and the request outgrew its room.
     */
    const refuses = refusesAtHead && (labelOf(model,) === labelOf(HEAD,)) && (tokens > HEAD_REFUSAL_TOKENS);
    return immediate({
      model,
      ...(refuses ? { errorMessage: SIZE_REFUSAL, } : {}),
    },);
  };
}

/**
 Refuse the recorded size refusal at every member whose answer's room the request outgrows.

 @param call - member request the stand-in host is answering

 @returns the member's own stream
 */
function refusingEverywhere({ model, context, }: MemberCall,) {
  /**
   Input tokens this request is estimated to carry, by the shipped estimator.
   */
  const tokens = estimateRequestTokens(context,);
  return immediate({
    model,
    ...(tokens > memberLimitsOf(model,).maxTokens ? { errorMessage: SIZE_REFUSAL, } : {}),
  },);
}

//endregion Stand-in members

//region A member answering through the installed adapter

/**
 One member's refusal as its provider sends it: an HTTP status and a JSON body.

 @param errorText - text the body's `error` field carries

 @returns the response the installed adapter reads

 @example
 ```ts
 refusalBody(SIZE_REFUSAL_BODY_ERROR);
 ```
 */
function refusalBody(errorText: string,): Response {
  return Response.json({ error: errorText, }, { status: SIZE_REFUSAL_STATUS, },);
}

/**
 Answer one member's request through the installed Completions adapter, over a transport that sends
 the given body.

The adapter composes the terminal text from the status and the body, so a case built this way asks
 the pool what a real answer becomes instead of handing it a text this suite decided.

 @param call - member request the stand-in host is answering

 @param errorText - text the refusal body's `error` field carries

 @param composed - collects the text the adapter composed for each answer it produced

 @returns the adapter's own stream, which the pool consumes as it consumes any member's

 @example
 ```ts
 throughTheAdapter({ call, errorText: SIZE_REFUSAL_BODY_ERROR, composed });
 ```
 */
function throughTheAdapter({
  call,
  errorText,
  composed,
}: {
  readonly call: MemberCall;
  readonly errorText: string;
  readonly composed: Promise<string>[];
},): AssistantMessageEventStream {
  const stream = streamCompletions(
    // The recorded member's own API is `openai-completions`, which the runs' session file states on
    // every answer it gave; naming it here is what tells Pi's adapter which wire form to speak.
    { ...call.model, api: 'openai-completions', },
    call.context,
    {
      ...call.options,
      maxRetries: 0,
      apiKey: MEMBER_KEY,
      fetch() {
        return Promise.resolve(refusalBody(errorText,),);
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

//region Dispatch through the writer pool

/**
 Dispatch one request through the writer pool of a stand-in host.

 @param options - request to send and how the stand-in members answer

 @returns member calls, the terminal result and the member labels in call order

 @example
 ```ts
 await dispatch({ request: REFUSED_REQUEST, play: refusingAbove({ refusesAtHead: true }) });
 ```
 */
async function dispatch({
  request,
  play,
}: {
  readonly request: TranscriptContext;
  play: Parameters<typeof fixture>[0]['play'];
},) {
  const { provider, calls, options, } = await fixture({
    extension,
    models: MEMBER_MODELS,
    play,
  },);
  const pool = poolModel({
    provider,
    id: 'writer-pool',
  },);
  /**
   Terminal result and the members the pool asked, in order.
   */
  const { result, } = await collect(provider.streamSimple(
    pool,
    request,
    {
      ...options,
      maxTokens: pool.maxTokens,
    },
  ),);
  return {
    result,
    asked: calls.map(call => labelOf(call.model,),),
  };
}

//endregion Dispatch through the writer pool

await describe({
  name: 'a member’s refusal for the size of the request',
  children: [
    //region What the pool reads as such a refusal

    it({
      name: 'reads the recorded member wording that Pi’s own overflow list misses',
      fn: async function recordedWording() {
        /**
         The refusal as the four recorded runs carry it.
         */
        const message = assistant({
          model: HEAD,
          errorMessage: SIZE_REFUSAL,
        },);
        expect(isSizeRefusal({ message, },),).toBe(true,);
        // Control: Pi's own list does not read this wording, which is why the pool reads it too.
        expect(isContextOverflow(message,),).toBe(false,);
      },
    },),
    it({
      name: 'reads a wording Pi’s own overflow list already knows',
      fn: async function piWording() {
        /**
         An OpenAI-compatible overflow body, a shape Pi's list documents.
         */
        const message = assistant({
          model: HEAD,
          errorMessage: '400 Context window exceeded',
        },);
        // Control: Pi's list reads this one, so the pool agrees with Pi on it rather than keeping a
        // second list of its own.
        expect(isContextOverflow(message,),).toBe(true,);
        expect(isSizeRefusal({ message, },),).toBe(true,);
      },
    },),
    it({
      name: 'does not read a wording neither list knows',
      fn: async function unknownWording() {
        /**
         A 400 in the adapter's quoted shape whose text names no size.
         */
        const message = assistant({
          model: HEAD,
          errorMessage: '400 "Request rejected"',
        },);
        expect(isSizeRefusal({ message, },),).toBe(false,);
        expect(isContextOverflow(message,),).toBe(false,);
      },
    },),
    it({
      name: 'does not read a successful answer as a size refusal',
      fn: async function answered() {
        expect(isSizeRefusal({ message: assistant({ model: HEAD, },), },),).toBe(false,);
      },
    },),

    //endregion What the pool reads as such a refusal

    //region Handing the refusal on

    it({
      name: 'asks the next member that can hold the request after the head refuses it for size',
      fn: async function handedOn() {
        /**
         Input tokens the refused request is estimated to carry.
         */
        const tokens = estimateRequestTokens(REFUSED_REQUEST,);
        // Controls on the case: the head publishes room for the request and still refuses it, which is
        // the record's own finding, and the member after it can hold it.
        expect(tokens,).toBeLessThan(HEAD_LIMITS.contextWindow,);
        expect(tokens,).toBeGreaterThan(HEAD_REFUSAL_TOKENS,);
        expect(tokens,).toBeLessThan(SECOND_LIMITS.contextWindow,);
        const { result, asked, } = await dispatch({
          request: REFUSED_REQUEST,
          play: refusingAbove({ refusesAtHead: true, },),
        },);
        expect(asked,).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.stopReason,).toBe('stop',);
        expect(result.model,).toBe(SECOND.id,);
      },
    },),
    it({
      name: 'asks the member after the one that refused, when the refusing member stands second in the pool',
      fn: async function refusedSecond() {
        const { provider, calls, options, } = await fixture({
          extension,
          // The first member is left out of the catalog: the recorded runs' session file holds no
          // answer from their head and no failed record naming it, and a member Pi's registry does not
          // resolve is the one way this pool passes one over without leaving either. That the recorded
          // head was absent for this reason is not proved by it, and the record does not say.
          models: MEMBER_MODELS.filter(model => model.id !== HEAD.id,),
          play({ model, context, }: MemberCall,) {
            const refuses = (labelOf(model,) === labelOf(SECOND,))
              && (estimateRequestTokens(context,) > SECOND_LIMITS.maxTokens);
            return immediate({
              model,
              ...(refuses ? { errorMessage: SIZE_REFUSAL, } : {}),
            },);
          },
        },);
        const pool = poolModel({
          provider,
          id: 'writer-pool',
        },);
        // The size the recorded runs' member refused: above its own output limit, below the window it
        // publishes, so the pool asks it and only its own answer can stop the request there.
        expect(estimateRequestTokens(REFUSED_REQUEST,),).toBeGreaterThan(SECOND_LIMITS.maxTokens,);
        expect(estimateRequestTokens(REFUSED_REQUEST,),).toBeLessThan(SECOND_LIMITS.contextWindow,);
        const { result, } = await collect(provider.streamSimple(
          pool,
          REFUSED_REQUEST,
          {
            ...options,
            maxTokens: pool.maxTokens,
          },
        ),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(SECOND,), labelOf(THIRD,),],);
        expect(result.stopReason,).toBe('stop',);
        expect(result.model,).toBe(THIRD.id,);
      },
    },),
    it({
      name: 'does not ask that member again at the size it refused, and asks it below that size',
      fn: async function learnedBound() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play: refusingAbove({ refusesAtHead: true, },),
        },);
        const pool = poolModel({
          provider,
          id: 'writer-pool',
        },);
        /**
         One session, one capacity map: the only thing that could remember the first refusal.
         */
        const first = await collect(provider.streamSimple(pool, REFUSED_REQUEST, options,),);
        expect(first.result.model,).toBe(SECOND.id,);
        // The same size again: the head refused it, so it is not asked for it again this session.
        const again = await collect(provider.streamSimple(pool, REFUSED_REQUEST, options,),);
        expect(again.result.model,).toBe(SECOND.id,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(SECOND,),
        ],);
        // A smaller request is still asked of that member, and the size it refused does not demote it.
        const smaller = await collect(provider.streamSimple(pool, SMALLER_REQUEST, options,),);
        expect(estimateRequestTokens(SMALLER_REQUEST,),).toBeLessThan(estimateRequestTokens(REFUSED_REQUEST,),);
        expect(smaller.result.model,).toBe(HEAD.id,);
        // The smaller request went to the head, so the bound covers a size and not the member.
        expect(calls.length,).toBe(4,);
        expect(calls[3] === undefined ? '' : labelOf(calls[3].model,),).toBe(labelOf(HEAD,),);
      },
    },),
    it({
      name: 'tightens the bound when a smaller request is refused after a larger one',
      fn: async function tighteningBound() {
        /**
         A larger request the head refuses, below its own published window.
         */
        const larger = requestCarrying(paddingNearWindow(SECOND_LIMITS.contextWindow,),);
        /**
         A smaller request the head refuses too.
         */
        const smaller = requestCarrying(paddingAboveWindow(HEAD_REFUSAL_TOKENS,),);
        // Controls on the two sizes: both outgrow the room the head's answer needs, the smaller is
        // really smaller, and the larger still fits the head's published window.
        expect(estimateRequestTokens(smaller,),).toBeGreaterThan(HEAD_REFUSAL_TOKENS,);
        expect(estimateRequestTokens(smaller,),).toBeLessThan(estimateRequestTokens(larger,),);
        expect(estimateRequestTokens(larger,),).toBeLessThan(HEAD_LIMITS.contextWindow,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play: refusingAbove({ refusesAtHead: true, },),
        },);
        const pool = poolModel({
          provider,
          id: 'writer-pool',
        },);
        // The first refusal is at the larger size, so the smaller request is still asked of the head.
        await collect(provider.streamSimple(pool, larger, options,),);
        await collect(provider.streamSimple(pool, smaller, options,),);
        // That second refusal moves the bound down, so the same smaller size is not asked again: a
        // refusal tightens what the member is asked for, and nothing widens it.
        await collect(provider.streamSimple(pool, smaller, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(HEAD,),
          labelOf(SECOND,),
          labelOf(SECOND,),
        ],);
      },
    },),

    //endregion Handing the refusal on

    //region The answer as the recorded member gave it

    it({
      name: 'hands on the 400 the recorded member sent, as the installed adapter composes it from that body',
      fn: async function recordedBody() {
        /**
         Text the installed adapter composed for each answer it produced.
         */
        const composed: Promise<string>[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play(call,) {
            return labelOf(call.model,)
              === labelOf(HEAD,)
              ? throughTheAdapter({
                call,
                errorText: SIZE_REFUSAL_BODY_ERROR,
                composed,
              },)
              : immediate({ model: call.model, },);
          },
        },);
        const pool = poolModel({
          provider,
          id: 'writer-pool',
        },);
        const { result, } = await collect(provider.streamSimple(
          pool,
          TRANSCRIPT,
          {
            ...options,
            maxTokens: pool.maxTokens,
          },
        ),);
        // The stand-in answered exactly what the recorded member answered: the installed adapter
        // composed the run's own text from the status and the body's shape this suite sent.
        expect(await composed[0],).toBe(SIZE_REFUSAL,);
        // Control: that text is one Pi's own overflow list does not read, so the pool's handoff is
        // what moves the request on rather than Pi's recovery.
        expect(isContextOverflow({
          ...assistant({
            model: HEAD,
            errorMessage: SIZE_REFUSAL,
          },),
        },),).toBe(false,);
        // The finding: the request was asked of the member after the refusing one, which answered it.
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.stopReason,).toBe('stop',);
        expect(result.model,).toBe(SECOND.id,);
      },
    },),
    it({
      name: 'hands the same answer on in the reviewer pool, whose router decides it',
      fn: async function reviewerPool() {
        /**
         Text the installed adapter composed for each answer it produced.
         */
        const composed: Promise<string>[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play(call,) {
            return labelOf(call.model,)
              === labelOf(HEAD,)
              ? throughTheAdapter({
                call,
                errorText: SIZE_REFUSAL_BODY_ERROR,
                composed,
              },)
              : immediate({ model: call.model, },);
          },
        },);
        const pool = poolModel({
          provider,
          id: 'reviewer-pool',
        },);
        const { result, } = await collect(provider.streamSimple(
          pool,
          TRANSCRIPT,
          {
            ...options,
            maxTokens: pool.maxTokens,
          },
        ),);
        expect(await composed[0],).toBe(SIZE_REFUSAL,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
        expect(result.stopReason,).toBe('stop',);
        expect(result.model,).toBe(SECOND.id,);
      },
    },),
    it({
      name: 'ends the request at the member when the same status and body carry words no reading knows',
      fn: async function unknownWordingThroughTheAdapter() {
        /**
         Text the installed adapter composed for each answer it produced.
         */
        const composed: Promise<string>[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: MEMBER_MODELS,
          play(call,) {
            return labelOf(call.model,)
              === labelOf(HEAD,)
              ? throughTheAdapter({
                call,
                errorText: UNRECOGNIZED_REFUSAL_BODY_ERROR,
                composed,
              },)
              : immediate({ model: call.model, },);
          },
        },);
        const pool = poolModel({
          provider,
          id: 'writer-pool',
        },);
        const { result, } = await collect(provider.streamSimple(
          pool,
          TRANSCRIPT,
          {
            ...options,
            maxTokens: pool.maxTokens,
          },
        ),);
        // This arm is what makes the case above able to move: the same status, the same body shape
        // and the same adapter, and only the wording differs.
        expect(await composed[0],).toBe(UNRECOGNIZED_REFUSAL,);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,),],);
        expect(result.stopReason,).toBe('error',);
        expect(result.errorMessage,).toBe(UNRECOGNIZED_REFUSAL,);
      },
    },),

    //endregion The answer as the recorded member gave it

    //region When no member can hold the request

    it({
      name: 'fails in a wording Pi answers by compacting when no member’s window holds the request',
      fn: async function noWindowHoldsIt() {
        const { result, asked, } = await dispatch({
          request: UNHOLDABLE_REQUEST,
          play: refusingAbove({ refusesAtHead: true, },),
        },);
        // No member was asked: the size is decided before anything is sent.
        expect(asked,).toEqual([],);
        expect(result.errorMessage,).toBeDefined();
        /**
         Message the pool raised as the request's failure.
         */
        const message = result.errorMessage ?? '';
        expect(message,).toContain('exceeds the context window',);
        for (const member of MEMBER_LIMITS) {
          // Every member is named with the window it reports, so the message says which members were
          // left out and by how much.
          expect(message,).toContain(`${member.provider}/${member.id}`,);
        }
        // The control that matters: Pi's own installed detector reads this failure as a context
        // overflow, which is what makes Pi compact the transcript and ask the turn again.
        expect(isContextOverflow(result,),).toBe(true,);
      },
    },),
    it({
      name: 'fails in that wording when every member refused the request for its size',
      fn: async function everyMemberRefusedIt() {
        const { result, asked, } = await dispatch({
          request: REFUSED_REQUEST,
          play: refusingEverywhere,
        },);
        // Invariant: the request is below every member's published window, so every member was asked
        // and every one of them refused it.
        expect(asked,).toEqual(WRITER_TARGETS.map(target => labelOf(target,),),);
        /**
         Message the pool raised instead of passing up the last member's refusal.
         */
        const message = result.errorMessage ?? '';
        expect(message,).toContain('refused this request for its size',);
        expect(message,).toContain(labelOf(LAST,),);
        expect(message,).toContain(`below the ${String(LAST_LIMITS.contextWindow,)} tokens it publishes`,);
        expect(isContextOverflow(result,),).toBe(true,);
      },
    },),
    it({
      name: 'turns red if Pi’s list stops reading the overflow wording the failure states',
      fn: async function wordingControl() {
        const { result, } = await dispatch({
          request: UNHOLDABLE_REQUEST,
          play: refusingAbove({ refusesAtHead: true, },),
        },);
        /**
         The raised message with its overflow wording replaced by one that states no overflow.
         */
        const withoutTheWording = (result.errorMessage ?? '')
          .replace(OVERFLOW_WORDING, NOT_AN_OVERFLOW_WORDING,);
        // The control: the same message, with only that wording changed, is no longer an overflow Pi
        // would recover from. A release that stops reading the phrase fails the assertion above and
        // this one together, which is why the wording cannot drift silently.
        expect(withoutTheWording,).not.toBe(result.errorMessage,);
        expect(isContextOverflow({
          ...result,
          errorMessage: withoutTheWording,
        },),).toBe(false,);
      },
    },),

    //endregion When no member can hold the request

    //region What the output limit would add to admission

    it({
      name: 'cannot exclude a member by adding the output limit Pi asks for, because Pi derives that limit from the same window',
      fn: async function outputLimitAddsNothing() {
        /**
         Input tokens the request is estimated to carry.
         */
        const input = estimateRequestTokens(SMALLER_REQUEST,);
        // Control: the input fits the second member's window, so this request is one admission must
        // keep asking.
        expect(input,).toBeLessThan(SECOND_LIMITS.contextWindow,);
        /**
         Output limit the request carries once Pi's own clamp has fitted it into that window.
         */
        const carried = clampMaxTokensToContext({
          ...SECOND,
          ...SECOND_LIMITS,
        }, SMALLER_REQUEST, SECOND_LIMITS.maxTokens,);
        expect(carried,).toBeLessThanOrEqual(SECOND_LIMITS.maxTokens,);
        // The finding: input plus the limit Pi asks for stays inside the window it was derived from,
        // so comparing that sum with the window admits exactly the members a comparison of the input
        // alone admits. Building it would add a second reading of one number and decide nothing.
        expect(input + carried,).toBeLessThanOrEqual(SECOND_LIMITS.contextWindow,);
        /**
         Output limit for a request whose input alone exceeds the window, the case where a sum could
         cross it.
         */
        const overgrown = clampMaxTokensToContext({
          ...LAST,
          ...LAST_LIMITS,
        }, UNHOLDABLE_REQUEST, LAST_LIMITS.maxTokens,);
        // The positive control: the comparison fires only once the input itself has crossed the
        // window, which the pool already refuses on its own.
        expect(estimateRequestTokens(UNHOLDABLE_REQUEST,),).toBeGreaterThan(LAST_LIMITS.contextWindow,);
        expect(overgrown,).toBe(1,);
      },
    },),

    //endregion What the output limit would add to admission
  ],
},);
