/**
 Unit tests for the pi adapter's run context.

 The size-refusal reading is checked against the refusals the pool package
 records, so the advisor asks pi's routes the question the package that owns
 those wordings already answers.

 @module
 */

import {
  isContextOverflow,
  type AssistantMessage,
} from '@earendil-works/pi-ai';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  SIZE_REFUSAL,
  UNRECOGNIZED_REFUSAL,
} from '@monochromatic-dev/pi-plugin-rate-limit-fallback/ts/size-refusal-fixture.ts';
import {
  toAdvisorRunContext,
  type PiAdvisorRunContextSource,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The wrapper sentence an installed openai adapter prints for a provider failure
 (`@earendil-works/pi-ai` `dist/utils/error-body.js`, `formatProviderError`).
 */
const OPENAI_ERROR_PREFIX = 'OpenAI API error (400): ';

/**
 Build a failed provider answer carrying one error text.

 @param errorMessage - failure text as the adapter reported it

 @returns terminal failed assistant message
 */
function failedMessage(errorMessage: string,): AssistantMessage {
  return {
    role: 'assistant',
    content: [],
    api: 'openai-completions',
    provider: 'faux-provider',
    model: 'reviewer',
    usage: {
      input: 0,
      output: 0,
      cacheRead: 0,
      cacheWrite: 0,
      totalTokens: 0,
      cost: {
        input: 0,
        output: 0,
        cacheRead: 0,
        cacheWrite: 0,
        total: 0,
      },
    },
    stopReason: 'error',
    errorMessage,
    timestamp: 0,
  };
}

/**
 Minimal pi extension context stand-in carrying the fields the adapter reads.

 Stand-in, not a live host: the run context reads only the registry, the
 session snapshot, and the working directory, so a case that inspects the
 adapter's wiring needs no Pi session.
 */
const piContextStandIn = {
  modelRegistry: {},
  sessionManager: {
    buildContextEntries(): readonly never[] {
      return [];
    },
  },
  cwd: '/repo',
} as unknown as PiAdvisorRunContextSource;

/**
 A successful answer, which no reading may call a refusal.
 */
const ANSWERED: AssistantMessage = {
  ...failedMessage('',),
  content: [{ type: 'text', text: 'advisor answer', },],
  stopReason: 'stop',
};

//endregion Fixtures

await describe({
  name: toAdvisorRunContext.name,
  children: [
    it({
      name: 'reads a size refusal through the pool package that owns the wording',
      fn: async () => {
        /**
         Run context the pi adapter assembles.
         */
        const ctx = toAdvisorRunContext(piContextStandIn,);
        // The recorded refusal carries the wording pi's own overflow list misses, so reading it
        // means the adapter reached the pool package rather than pi's detector alone.
        /**
         The recorded refusal, as the provider's own adapter reports it.
         */
        const recorded = failedMessage(SIZE_REFUSAL,);
        /**
         The same refusal inside the wrapper sentence an installed adapter prints.
         */
        const wrapped = failedMessage(`${OPENAI_ERROR_PREFIX}${SIZE_REFUSAL}`,);
        expect(ctx.readsSizeRefusal?.(recorded,),).toBe(true,);
        expect(ctx.readsSizeRefusal?.(wrapped,),).toBe(true,);
      },
    },),
    it({
      name: 'does not read a failure whose text names no size',
      fn: async () => {
        /**
         Run context the pi adapter assembles.
         */
        const ctx = toAdvisorRunContext(piContextStandIn,);
        /**
         A 400 whose text names no size.
         */
        const unnamed = failedMessage(UNRECOGNIZED_REFUSAL,);
        expect(ctx.readsSizeRefusal?.(unnamed,),).toBe(false,);
        expect(ctx.readsSizeRefusal?.(ANSWERED,),).toBe(false,);
        // Control: pi's own detector reads this one as no refusal either, so the port adds none here.
        expect(isContextOverflow(unnamed,),).toBe(false,);
      },
    },),
    it({
      name: 'keeps the transcript seam the core sizes every request with',
      fn: async () => {
        /**
         Run context the pi adapter assembles.
         */
        const ctx = toAdvisorRunContext(piContextStandIn,);
        // The estimator is pi's own, so a request's framing is counted the way pi counts it.
        expect(ctx.transcript
          .estimateInputTokens({
            systemPrompt: '',
            contextText: '',
          },),).toBeGreaterThanOrEqual(0,);
        expect(ctx.transcript
          .buildContextEntries(),).toStrictEqual([],);
      },
    },),
  ],
},);
