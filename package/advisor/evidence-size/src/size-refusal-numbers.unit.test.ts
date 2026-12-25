/**
 Unit tests for reading the sizes a refusal for size states.

 Every refusal text here is one a provider documented for itself, copied from
 the example list `@earendil-works/pi-ai` 1.7.0 keeps at
 `dist/utils/overflow.js`, plus the one refusal this account's pools recorded
 (`doc/captures.md`, "Synthetic's size refusal, quoted form").

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { sizeRefusalNumbers, } from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The refusal this account's pools recorded on 2026-11-29, verbatim: 28 characters.

 Capture: `doc/captures.md`, "Synthetic's size refusal, quoted form", from four runs that ended on
 it; the quoted shape is the `openai` SDK's `APIError.makeMessage` printing a JSON-string body.
 Pi's overflow list reads none of its words.
 */
const RECORDED_SIZE_REFUSAL = '400 "Context limit exceeded"';

/**
 The Claude Code API refusal for an oversized request, verbatim from shape two of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`,
 captured 2026-12-20 for 2,219,715 characters of serialized conversation.
 */
const RECORDED_API_SIZE_REFUSAL = 'Prompt is too long · the request is ~751246 tokens (limit 200000) but this conversation is only ~555416 tokens — the rest is system prompt, tool definitions, and attachment content. A single-exchange conversation cannot be compacted; reduce attached files/tools or start with less context.';

/**
 A 400 in the recorded refusal's quoted shape whose text names no size.

 Made up: no provider on this machine answers this text, and it stands for the boundary where a
 refusal for size states nothing this reader may use (`src/size-refusal-fixture.ts`
 `UNRECOGNIZED_REFUSAL`, the pool's own made-up control).
 */
const REFUSAL_NAMING_NO_SIZE = '400 "Request rejected"';

/**
 One documented refusal text with the sizes it states, or none.
 */
type NumberedRefusalCase = {
  /**
   Names the producer pi's list attributes this shape to.
   */
  readonly name: string;
  /**
   Refusal text as the producer documents it.
   */
  readonly text: string;
  /**
   Limit the text states, absent when it states none.
   */
  readonly limitTokens?: number;
  /**
   Size the text says the request was sent at, absent when unstated.
   */
  readonly sentTokens?: number;
  /**
   Distance over a limit, stated with no limit of its own.
   */
  readonly excessTokens?: number;
};

/**
 Sizes the recorded refusals use, so a case names which number it means.
 */
const WINDOW = 262_144;
const OVERSIZE = 265_330;
const NARROW_WINDOW = 131_072;

/**
 Documented refusals that state sizes, one per shape this reader reads.
 */
const STATED_SIZE_CASES: readonly NumberedRefusalCase[] = [
  {
    name: 'Anthropic states the size sent and the maximum',
    text: 'prompt is too long: 213462 tokens > 200000 maximum',
    sentTokens: 213_462,
    limitTokens: 200_000,
  },
  {
    name: 'an OpenAI-compatible proxy states both sizes in parentheses',
    text: `Input length (${String(OVERSIZE,)}) exceeds model's maximum context length (${String(WINDOW,)}).`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'OpenRouter states the maximum first and what was requested after it',
    text: `This endpoint's maximum context length is ${String(NARROW_WINDOW,)} tokens. However, you requested about 537812 tokens`,
    limitTokens: NARROW_WINDOW,
    sentTokens: 537_812,
  },
  {
    name: 'OpenRouter and Poolside state the input length before the maximum allowed',
    text: `Input length ${String(OVERSIZE,)} exceeds the maximum allowed input length of ${String(WINDOW,)} tokens.`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'Together AI states the input size and the context length',
    text: `The input (${String(OVERSIZE,)} tokens) is longer than the model's context length (${String(WINDOW,)} tokens).`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'GitHub Copilot states the prompt count and the limit',
    text: `prompt token count of ${String(OVERSIZE,)} exceeds the limit of ${String(WINDOW,)}`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'Kimi For Coding states the model token limit and what was requested',
    text: `Your request exceeded model token limit: ${String(WINDOW,)} (requested: ${String(OVERSIZE,)})`,
    limitTokens: WINDOW,
    sentTokens: OVERSIZE,
  },
  {
    name: 'DS4 states the prompt size and the configured context size',
    text: `Prompt has ${String(OVERSIZE,)} tokens, but the configured context size is ${String(WINDOW,)} tokens`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'Mistral states the prompt size and the maximum context length',
    text: `Prompt contains ${String(OVERSIZE,)} tokens while the request is too large for model with ${String(WINDOW,)} maximum context length`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'Mistral takes the first prompt size and the last maximum of one line',
    text: `Prompt contains ${String(OVERSIZE,)} tokens, prompt contains 1 token, too large for model with 1 maximum context length, too large for model with ${String(WINDOW,)} maximum context length`,
    sentTokens: OVERSIZE,
    limitTokens: WINDOW,
  },
  {
    name: 'Mistral halves on two lines are not one statement',
    text: `Prompt contains ${String(OVERSIZE,)} tokens\ntoo large for model with ${String(WINDOW,)} maximum context length`,
  },
  {
    name: 'Google states the input token count and the maximum allowed',
    text: 'The input token count (1196265) exceeds the maximum number of tokens allowed (1048575)',
    sentTokens: 1_196_265,
    limitTokens: 1_048_575,
  },
  {
    name: 'xAI states the maximum prompt length and what the request contains',
    text: `This model's maximum prompt length is ${String(NARROW_WINDOW,)} but the request contains 537812 tokens`,
    limitTokens: NARROW_WINDOW,
    sentTokens: 537_812,
  },
  {
    name: 'a proxy states a comma-grouped maximum context length',
    text: 'Requested token count exceeds the model\'s maximum context length of 1,048,576 tokens',
    limitTokens: 1_048_576,
  },
  {
    name: 'an OpenRouter body groups thousands with commas, which pi\'s list does not read',
    text: 'This endpoint\'s maximum context length is 1,048,576 tokens. However, you requested about 1,200,000 tokens',
    limitTokens: 1_048_576,
    sentTokens: 1_200_000,
  },
  {
    name: 'DashScope and the Qwen Token Plan state a limit with no size sent',
    text: `Range of input length should be [1, ${String(WINDOW,)}]`,
    limitTokens: WINDOW,
  },
  {
    name: 'Ollama states how far over the request was, with no limit',
    text: 'prompt too long; exceeded max context length by 1024 tokens',
    excessTokens: 1_024,
  },
];

//endregion Fixtures

await describe({
  name: sizeRefusalNumbers.name,
  children: [
    //region Shapes that state sizes

    ...STATED_SIZE_CASES.map(function numberedShape(testCase: NumberedRefusalCase,) {
      return it({
        name: `reads the sizes ${testCase.name}`,
        fn: async () => {
          expect(sizeRefusalNumbers(testCase.text,),).toStrictEqual({
            ...(testCase.limitTokens === undefined ? {} : { limitTokens: testCase.limitTokens, }),
            ...(testCase.sentTokens === undefined ? {} : { sentTokens: testCase.sentTokens, }),
            ...(testCase.excessTokens === undefined ? {} : { excessTokens: testCase.excessTokens, }),
          },);
        },
      },);
    },),

    it({
      name: 'reads the request size and limit from the recorded Claude Code API refusal',
      fn: async () => {
        expect(sizeRefusalNumbers(RECORDED_API_SIZE_REFUSAL,),).toStrictEqual({
          sentTokens: 751_246,
          limitTokens: 200_000,
        },);
      },
    },),

    //endregion Shapes that state sizes

    //region Shapes that state none

    it({
      name: 'reads no size from the recorded refusal, which names none',
      fn: async () => {
        expect(sizeRefusalNumbers(RECORDED_SIZE_REFUSAL,),).toStrictEqual({},);
      },
    },),
    it({
      name: 'reads no size from a refusal whose text names no size',
      fn: async () => {
        expect(sizeRefusalNumbers(REFUSAL_NAMING_NO_SIZE,),).toStrictEqual({},);
      },
    },),
    it({
      name: 'reads no size from text that is no refusal at all',
      fn: async () => {
        expect(sizeRefusalNumbers('',),).toStrictEqual({},);
        expect(sizeRefusalNumbers('advisor answer with 12 tokens mentioned',),).toStrictEqual({},);
      },
    },),

    //endregion Shapes that state none
  ],
},);
