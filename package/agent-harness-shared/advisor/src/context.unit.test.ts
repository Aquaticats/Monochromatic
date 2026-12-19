/**
 Unit tests for Advisor context serialization.
 
 @module
 */

import type {
  Api,
  Model,
} from '@earendil-works/pi-ai';
import type { SessionEntry, } from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type AdvisorConfig,
  type AdvisorTranscriptSerialization,
  ADVISOR_MESSAGE_TYPE,
  buildAdvisorContext,
  buildAdvisorUserMessageText,
  AdvisorOutputCapacityError,
  CONTEXT_TRUNCATION_MARKER,
  DEFAULT_CONFIG,
  maxContextCharsForAdvisorModel,
  truncateContext,
} from '../dist/final/node/index.mjs';
import { testAdvisorTranscriptSerialization, } from './transcript-test-fixture.ts';

//region Fixtures

/** Context truncation budget for tests. */
const TRUNCATION_BUDGET = 5;

/** Stable timestamp for fixture entries. */
const TIMESTAMP = '2026-05-15T00:00:00.000Z';

/** Small model context window used in budget tests. */
const SMALL_CONTEXT_WINDOW = 5_000;

/** Large model context window used in budget tests. */
const LARGE_CONTEXT_WINDOW = 10_000;

/** Fixture max output tokens. */
const MAX_TOKENS = 1_000;

/**
 Published output cap a stand-in model record carries in the reserve controls.
 */
const PUBLISHED_CAP = 65_536;

/**
 Characters the stand-in estimator counts as one token.

 Stand-in figure, not a producer's: the stand-in counts exactly this, and the tests that compare a
 budget against its estimate say so by multiplying the estimator's own count by it.
 */
const CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR = 2;

/**
 Stand-in token estimator counting two characters per token, standing for a host whose figure
 differs from the shared estimator's.

 This is a hand-written stand-in, not a capture of any program's output: it exists so the
 context budget can be shown to follow whichever estimator the host port supplies.

 @param text - probed text

 @returns estimated tokens at two characters each
 */
function twoCharacterEstimator(text: string,): number {
  return Math.ceil(text.length / CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR,);
}

/**
 Stand-in transcript port whose estimator counts two characters per token.

 @returns serialization seam sharing Pi's conversion with a narrower estimate
 */
function twoCharacterTranscript(): AdvisorTranscriptSerialization {
  return {
    ...testAdvisorTranscriptSerialization,
    estimateInputTokens({
      systemPrompt,
      contextText,
    },) {
      return twoCharacterEstimator(`${systemPrompt}${contextText}`,);
    },
  };
}

/** Focused Advisor question fixture. */
const FOCUS_QUESTION = 'Which assumption is weakest?';

/** Output token budget used in context-budget tests. */
const OUTPUT_TOKEN_BUDGET = 100;

/** Configured context cap used in context-budget tests. */
const CONFIGURED_CONTEXT_CAP = 10;

/** Advisor config fixture with prior Advisor results omitted. */
const omitPriorAdvisorConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  includePriorAdvisorResults: false,
  source: {
    globalPath: '/fixture/homedir/.pi/agent/extensions/pi-advisor.json',
    projectPath: '/repo/.pi/extensions/pi-advisor.json',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/** Advisor config fixture with no configured context cap. */
const dynamicBudgetConfig: AdvisorConfig = {
  ...omitPriorAdvisorConfig,
  maxAdvisorOutputTokens: OUTPUT_TOKEN_BUDGET,
};

/** Advisor config fixture with configured context cap. */
const cappedBudgetConfig: AdvisorConfig = {
  ...dynamicBudgetConfig,
  maxContextChars: CONFIGURED_CONTEXT_CAP,
};

/** Advisor custom message from a previous manual `/advisor` run. */
const priorAdvisorMessage: SessionEntry = {
  type: 'custom_message',
  id: 'advisor-message',
  parentId: null,
  timestamp: TIMESTAMP,
  customType: ADVISOR_MESSAGE_TYPE,
  content: 'prior advisor text',
  display: true,
};

/** Non-Advisor custom message that should remain visible. */
const otherCustomMessage: SessionEntry = {
  type: 'custom_message',
  id: 'other-message',
  parentId: 'advisor-message',
  timestamp: TIMESTAMP,
  customType: 'other-extension',
  content: 'other extension text',
  display: true,
};

/**
 Build fixture Advisor model.
 
 @param contextWindow - token context window
 
 @returns fixture model
 */
function fixtureModel(
  contextWindow: number,
  maxTokens: number = MAX_TOKENS,
): Model<Api> {
  return {
    id: 'reviewer',
    name: 'Reviewer',
    api: 'faux',
    provider: 'faux-provider',
    baseUrl: 'https://example.invalid',
    reasoning: false,
    input: ['text',],
    cost: {
      input: 1,
      output: 1,
      cacheRead: 0,
      cacheWrite: 0,
    },
    contextWindow,
    maxTokens,
  } satisfies Model<Api>;
}

//endregion Fixtures

await describe({
  name: buildAdvisorContext.name,
  children: [
    it({
      name: 'omits prior Advisor custom messages when configured',
      fn: async () => {
        const context = buildAdvisorContext({
          branch: [
            priorAdvisorMessage,
            otherCustomMessage,
          ],
          transcript: testAdvisorTranscriptSerialization,
          config: omitPriorAdvisorConfig,
          advisorSystemPrompt: 'review carefully',
        },);
        expect(context.text,).not.toContain('prior advisor text',);
        expect(context.text,).toContain('other extension text',);
      },
    },),
    it({
      name: 'counts focused question in input token estimate',
      fn: async () => {
        const contextWithoutQuestion = buildAdvisorContext({
          branch: [otherCustomMessage,],
          transcript: testAdvisorTranscriptSerialization,
          config: omitPriorAdvisorConfig,
          advisorSystemPrompt: 'review carefully',
        },);
        const contextWithQuestion = buildAdvisorContext({
          branch: [otherCustomMessage,],
          transcript: testAdvisorTranscriptSerialization,
          config: omitPriorAdvisorConfig,
          advisorSystemPrompt: 'review carefully',
          question: FOCUS_QUESTION,
        },);
        expect(contextWithQuestion.estimatedInputTokens,).toBeGreaterThan(
          contextWithoutQuestion.estimatedInputTokens,
        );
      },
    },),
  ],
},);

await describe({
  name: truncateContext.name,
  children: [
    it({
      name: 'preserves head and tail when truncating with a marker-fitting budget',
      fn: async () => {
        /** Budget large enough to hold the omission marker and some head and tail. */
        const markerFittingBudget = CONTEXT_TRUNCATION_MARKER.length + TRUNCATION_BUDGET;
        const result = truncateContext({
          text: 'abcdefghij'.repeat(markerFittingBudget,),
          maxChars: markerFittingBudget,
        },);
        expect(result.truncated,).toBe(true,);
        expect(result.text,).toContain(CONTEXT_TRUNCATION_MARKER,);
        expect(result.text.length,).toBeLessThanOrEqual(markerFittingBudget,);
      },
    },),
    it({
      name: 'returns empty text when the budget cannot hold the omission marker',
      fn: async () => {
        const result = truncateContext({
          text: 'abcdefghij',
          maxChars: TRUNCATION_BUDGET,
        },);
        expect(result.truncated,).toBe(true,);
        expect(result.text,).toBe('',);
        expect(result.text.length,).toBeLessThanOrEqual(TRUNCATION_BUDGET,);
      },
    },),
  ],
},);

await describe({
  name: maxContextCharsForAdvisorModel.name,
  children: [
    it({
      name: 'derives a larger budget for a larger model context window',
      fn: async () => {
        const smallBudget = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(SMALL_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        const largeBudget = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        expect(largeBudget,).toBeGreaterThan(smallBudget,);
      },
    },),
    it({
      name: 'honors configured context cap below model-derived budget',
      fn: async () => {
        const budget = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: cappedBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        expect(budget,).toBe(CONFIGURED_CONTEXT_CAP,);
      },
    },),
    it({
      name: 'reserves context budget for focused question',
      fn: async () => {
        const budgetWithoutQuestion = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        const budgetWithQuestion = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
          question: FOCUS_QUESTION,
        },);
        expect(budgetWithQuestion,).toBeLessThan(budgetWithoutQuestion,);
      },
    },),
    //region Output reserve read from the model record

    it({
      name: 'derives a narrower budget for a larger published cap',
      fn: async () => {
        /** Budget for a candidate reserving a narrow cap. */
        const narrowReserve = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(PUBLISHED_CAP * 4, MAX_TOKENS,),
          advisorSystemPrompt: 'review carefully',
        },);
        /** Budget for the same window reserving a larger published cap. */
        const wideReserve = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(PUBLISHED_CAP * 4, PUBLISHED_CAP,),
          advisorSystemPrompt: 'review carefully',
        },);
        /**
         Room the larger cap removes, in characters at the shared estimator's figure.
         */
        const removedCharacters = narrowReserve
          - wideReserve;
        /**
         Tokens the larger cap reserves beyond the narrower one.
         */
        const removedTokens = PUBLISHED_CAP
          - MAX_TOKENS;
        expect(wideReserve,).toBeLessThan(narrowReserve,);
        expect(removedCharacters,).toBeGreaterThanOrEqual(removedTokens,);
      },
    },),
    it({
      name: 'follows whichever estimator the host port supplies',
      fn: async () => {
        /** Budget derived from the shared estimator. */
        const sharedEstimated = maxContextCharsForAdvisorModel({
          transcript: testAdvisorTranscriptSerialization,
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        /** Budget derived from a stand-in whose estimator is narrower. */
        const standInEstimated = maxContextCharsForAdvisorModel({
          transcript: twoCharacterTranscript(),
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        expect(standInEstimated,).toBeLessThan(sharedEstimated,);
        expect(sharedEstimated
          / standInEstimated,).toBeGreaterThan(1.9,);
        expect(sharedEstimated,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'refuses a record with no usable output cap',
      fn: async () => {
        for (const cap of [0, Number.NaN, Number.POSITIVE_INFINITY,]) {
          /** Failure raised for a record that cannot size a review. */
          let caught: unknown;
          try {
            maxContextCharsForAdvisorModel({
              transcript: testAdvisorTranscriptSerialization,
              config: dynamicBudgetConfig,
              model: fixtureModel(LARGE_CONTEXT_WINDOW, cap,),
              advisorSystemPrompt: 'review carefully',
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(AdvisorOutputCapacityError,);
          expect((caught as Error).message,).toContain('no usable output cap',);
        }
      },
    },),
    it({
      name: 'refuses a cap that leaves no room in its own window',
      fn: async () => {
        for (const cap of [LARGE_CONTEXT_WINDOW, LARGE_CONTEXT_WINDOW * 2,]) {
          /** Failure raised for a cap sharing all of its window. */
          let caught: unknown;
          try {
            maxContextCharsForAdvisorModel({
              transcript: testAdvisorTranscriptSerialization,
              config: dynamicBudgetConfig,
              model: fixtureModel(LARGE_CONTEXT_WINDOW, cap,),
              advisorSystemPrompt: 'review carefully',
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(AdvisorOutputCapacityError,);
          expect((caught as Error).message,).toContain('leaves no room',);
        }
      },
    },),

    //endregion Output reserve read from the model record

    //region Framing counted by the host estimator

    it({
      name: 'moves the evidence budget by the estimator count of longer framing',
      fn: async () => {
        /**
         Framing text the request carries beside the evidence.
         */
        const dedicatedInstructions = 'review the diff first and name every file it touches';
        /**
         Budget with the core's own framing alone.
         */
        const baseBudget = maxContextCharsForAdvisorModel({
          transcript: twoCharacterTranscript(),
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        /**
         Budget with the longer framing, which must come out of the evidence.
         */
        const longerFramingBudget = maxContextCharsForAdvisorModel({
          transcript: twoCharacterTranscript(),
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: `review carefully\n${dedicatedInstructions}`,
        },);
        /**
         Tokens the estimator charges for the added framing.
         */
        const addedFramingTokens = twoCharacterEstimator(dedicatedInstructions,);
        expect(longerFramingBudget,).toBeLessThan(baseBudget,);
        // No typed margin sits between the two: the budget falls by the estimator's own count of
        // the added framing, at the fixture estimator's characters per token. The search returns
        // the largest length the estimator fits, so the fall is that count within one step.
        expect(
          Math.abs(
            (baseBudget - longerFramingBudget)
              - (addedFramingTokens * CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR),
          ),
        ).toBeLessThanOrEqual(CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR,);
      },
    },),
    it({
      name: 'counts the focused question as framing the evidence must leave room for',
      fn: async () => {
        /**
         Budget without a question.
         */
        const withoutQuestion = maxContextCharsForAdvisorModel({
          transcript: twoCharacterTranscript(),
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
        },);
        /**
         Budget with one.
         */
        const withQuestion = maxContextCharsForAdvisorModel({
          transcript: twoCharacterTranscript(),
          config: dynamicBudgetConfig,
          model: fixtureModel(LARGE_CONTEXT_WINDOW,),
          advisorSystemPrompt: 'review carefully',
          question: FOCUS_QUESTION,
        },);
        /**
         Tokens the estimator charges for the framing the question adds.
         */
        const questionFramingTokens = twoCharacterEstimator(
          `review carefully${
            buildAdvisorUserMessageText({
              contextText: '',
              question: FOCUS_QUESTION,
            },)
          }`,
        ) - twoCharacterEstimator(
          `review carefully${
            buildAdvisorUserMessageText({ contextText: '', },)
          }`,
        );
        // The question's room comes out of the evidence, within one search step of its count.
        expect(
          Math.abs(
            (withoutQuestion - withQuestion)
              - (questionFramingTokens * CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR),
          ),
        ).toBeLessThanOrEqual(CHARACTERS_PER_TOKEN_IN_STAND_IN_ESTIMATOR,);
      },
    },),
    it({
      name: 'refuses a host that hands in no token estimate, naming the model',
      fn: async () => {
        /**
         Seam of a host whose estimator is absent, as an untyped adapter can supply.
         */
        const unestimatedTranscript = {
          ...testAdvisorTranscriptSerialization,
          estimateInputTokens: undefined,
        } as unknown as AdvisorTranscriptSerialization;
        /**
         Failure raised instead of falling back to a typed figure.
         */
        let caught: unknown;
        try {
          maxContextCharsForAdvisorModel({
            transcript: unestimatedTranscript,
            config: dynamicBudgetConfig,
            model: fixtureModel(LARGE_CONTEXT_WINDOW,),
            advisorSystemPrompt: 'review carefully',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(AdvisorOutputCapacityError,);
        expect((caught as Error).message,).toContain('faux-provider/reviewer',);
        expect((caught as Error).message,).toContain('hands in no token estimate',);
      },
    },),

    //endregion Framing counted by the host estimator
  ],
},);
