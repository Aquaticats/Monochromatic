/**
 Text-estimate cases captured from the former Pi 1.5.0 wrapper.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { estimateAdvisorInputTokens, maximumTextCharactersForTokens, } from '../dist/final/node/index.mjs';

//region Captured estimates

/**
 First nonempty token bucket, including the empty request's separator.
 */
const SINGLE_TOKEN = 1;

/**
 First token bucket after crossing the text estimator's boundary.
 */
const NEXT_TOKEN = SINGLE_TOKEN + SINGLE_TOKEN;

/**
 Recorded inputs distinguish separator overhead, combined rounding, UTF-16
 code units, non-Latin text, and caller-supplied line breaks.
 */
const CAPTURED_ESTIMATES = [
  { name: 'empty request retains separator overhead', systemPrompt: '', contextText: '', expected: SINGLE_TOKEN, },
  { name: 'rounds the combined prompt and context once', systemPrompt: 'a', contextText: 'b', expected: SINGLE_TOKEN, },
  { name: 'rounds a partial next token upward', systemPrompt: 'a', contextText: 'bc', expected: NEXT_TOKEN, },
  { name: 'counts a surrogate pair as UTF-16 code units', systemPrompt: '🙂', contextText: '', expected: SINGLE_TOKEN, },
  { name: 'surrogate pair and added character cross the boundary', systemPrompt: '🙂', contextText: 'a', expected: NEXT_TOKEN, },
  { name: 'retains the non-Latin text heuristic', systemPrompt: '漢字', contextText: '仮名', expected: NEXT_TOKEN, },
  { name: 'counts input line breaks in addition to the separator', systemPrompt: 'a\n', contextText: '\nb', expected: NEXT_TOKEN, },
] as const;

//endregion Captured estimates

await describe({
  name: estimateAdvisorInputTokens.name,
  children: CAPTURED_ESTIMATES.map(function capturedEstimate(entry) {
    return it({
      name: entry.name,
      fn: async function testEstimateAdvisorInputTokens(): Promise<void> {
        expect(estimateAdvisorInputTokens({
          systemPrompt: entry.systemPrompt,
          contextText: entry.contextText,
        },),).toBe(entry.expected,);
      },
    },);
  },),
},);

//region Character budget read from an estimator

/**
 Budget every control asks the character search to fit.
 */
const CONTROL_TOKEN_BUDGET = 10;

/**
 Stand-in estimator counting three and a half characters per token, standing for pi's own
 estimator whose figure is 3.5.

 This is a hand-written stand-in, not a capture of any program's output: the helper under test
 reads whatever figure its estimator carries, and this one shows that figure alone moving the
 answer.

 @param text - probed text

 @returns estimated tokens at three and a half characters each
 */
function threeAndAHalfCharacterEstimator(text: string,): number {
  return Math.ceil(text.length / 3.5,);
}

/**
 Stand-in estimator counting two characters per token.

 @param text - probed text

 @returns estimated tokens at two characters each
 */
function twoCharacterEstimator(text: string,): number {
  return Math.ceil(text.length / 2,);
}

await describe({
  name: maximumTextCharactersForTokens.name,
  children: [
    it({
      name: 'reads the figure from the estimator rather than typing one',
      fn: async () => {
        /** Budget the estimator's own 3.5-character figure fits. */
        const piFigureBudget = maximumTextCharactersForTokens({
          estimateTokens: threeAndAHalfCharacterEstimator,
          tokens: CONTROL_TOKEN_BUDGET,
        },);
        /** Budget a 2-character estimator's figure fits in the same room. */
        const narrowFigureBudget = maximumTextCharactersForTokens({
          estimateTokens: twoCharacterEstimator,
          tokens: CONTROL_TOKEN_BUDGET,
        },);
        expect(piFigureBudget,).toBe(
          Math.floor(CONTROL_TOKEN_BUDGET * 3.5,),
        );
        expect(narrowFigureBudget,).toBe(CONTROL_TOKEN_BUDGET * 2,);
        expect(narrowFigureBudget,).toBeLessThan(piFigureBudget,);
      },
    },),
    it({
      name: 'fits the shared host estimator including its separator overhead',
      fn: async () => {
        /** Budget the shared host estimator's own figure fits. */
        const budget = maximumTextCharactersForTokens({
          estimateTokens: function sharedEstimator(text: string,): number {
            return estimateAdvisorInputTokens({
              systemPrompt: '',
              contextText: text,
            },);
          },
          tokens: CONTROL_TOKEN_BUDGET,
        },);
        expect(estimateAdvisorInputTokens({
          systemPrompt: '',
          contextText: 'x'.repeat(budget,),
        },),).toBeLessThanOrEqual(CONTROL_TOKEN_BUDGET,);
        expect(estimateAdvisorInputTokens({
          systemPrompt: '',
          contextText: 'x'.repeat(budget
            + 1,),
        },),).toBeGreaterThan(CONTROL_TOKEN_BUDGET,);
      },
    },),
    it({
      name: 'returns no room for a budget below one token',
      fn: async () => {
        for (const tokens of [0, -1, Number.NaN,]) {
          expect(maximumTextCharactersForTokens({
            estimateTokens: threeAndAHalfCharacterEstimator,
            tokens,
          },),).toBe(0,);
        }
      },
    },),
    it({
      name: 'returns a verified length when the estimator ignores text length',
      fn: async () => {
        /** Estimator whose count never moves with the probe length. */
        function flatEstimator(): number {
          return 0;
        }
        /** Last length the flat estimator accepted. */
        const budget = maximumTextCharactersForTokens({
          estimateTokens: flatEstimator,
          tokens: CONTROL_TOKEN_BUDGET,
        },);
        expect(budget,).toBeGreaterThan(0,);
        expect(flatEstimator(),).toBeLessThanOrEqual(CONTROL_TOKEN_BUDGET,);
      },
    }),
  ],
},);

//endregion Character budget read from an estimator
