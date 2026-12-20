/**
 Unit tests for ordered `defaultReviewerModel` array selection and fallback.

 @module
 */

import {
  type Api,
  type Model,
  fauxAssistantMessage,
  fauxProvider,
} from '@earendil-works/pi-ai';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  AdvisorOperationError,
  type AdvisorConfig,
  type AdvisorModelResolution,
  type AdvisorRunContext,
  DEFAULT_CONFIG,
  type EffectiveModelScope,
  selectAdvisorModel,
  selectAdvisorRunContext,
  runAdvisor,
} from '../dist/final/node/index.mjs';
import { testAdvisorTranscriptSerialization, } from './transcript-test-fixture.ts';

//region Fixtures

/** Advisor output token budget used by array-selection tests. */
const ADVISOR_OUTPUT_TOKENS = 32;

/** Advisor input token estimate used by array-selection tests. */
const ADVISOR_INPUT_TOKENS = 16;

/** Fixture context budget. */
const CONTEXT_WINDOW = 4_096;

/** Fixture maximum output tokens. */
const MAX_TOKENS = 512;

/** Runtime Advisor config fixture without a configured reviewer. */
const advisorConfig: AdvisorConfig = {
  hedgingEnabled: false,
  collectionGraceMs: 30_000,
  enabled: true,
  timeoutMs: 1_000,
  maxAdvisorOutputTokens: ADVISOR_OUTPUT_TOKENS,
  includePriorAdvisorResults: true,
  source: {
    globalPath: '/tmp/global.json',
    projectPath: '/tmp/project.json',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/** Runtime config used by full provider-dispatch tests. */
const runConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  timeoutMs: 1_000,
  maxAdvisorOutputTokens: 100,
  source: {
    globalPath: '/fixture/global',
    projectPath: '/fixture/project',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/**
 Build a complete pi model fixture.

 @param provider - provider slug

 @param id - model id

 @param name - display name

 @param inputCost - input price per million tokens

 @param outputCost - output price per million tokens

 @param maxOutputTokens - advertised output capacity

 @returns pi model fixture
 */
function modelFixture(
  {
    provider,
    id,
    name,
    inputCost,
    outputCost,
    maxOutputTokens = MAX_TOKENS,
  }: {
    readonly provider: string;
    readonly id: string;
    readonly name: string;
    readonly inputCost: number;
    readonly outputCost: number;
    readonly maxOutputTokens?: number;
  },
): Model<Api> {
  return {
    id,
    name,
    api: 'faux',
    provider,
    baseUrl: 'https://example.invalid',
    reasoning: false,
    input: ['text',],
    cost: {
      input: inputCost,
      output: outputCost,
      cacheRead: 0,
      cacheWrite: 0,
    },
    contextWindow: CONTEXT_WINDOW,
    maxTokens: maxOutputTokens,
  } satisfies Model<Api>;
}

/** Cheap scoped model fixture. */
const cheapModel = modelFixture({
  provider: 'cheap',
  id: 'reviewer',
  name: 'Reviewer Cheap',
  inputCost: 1,
  outputCost: 2,
},);

/** Expensive scoped model fixture outside configured arrays in some tests. */
const expensiveModel = modelFixture({
  provider: 'expensive',
  id: 'reviewer',
  name: 'Reviewer Expensive',
  inputCost: 4,
  outputCost: 8,
},);

/** Third scoped model fixture outside configured arrays in some tests. */
const thirdModel = modelFixture({
  provider: 'third',
  id: 'reviewer',
  name: 'Reviewer Third',
  inputCost: 3,
  outputCost: 6,
},);

/** Model whose own record cannot size a review request. */
const unsizedModel = modelFixture({
  provider: 'unsized',
  id: 'reviewer',
  name: 'Reviewer Unsized',
  inputCost: 9,
  outputCost: 9,
  maxOutputTokens: 0,
},);

/** Effective scope whose cost ranking prefers models outside the tested arrays. */
const scope: EffectiveModelScope = {
  source: 'available',
  entries: [
    {
      model: cheapModel,
      canonicalSlug: 'cheap/reviewer',
    },
    {
      model: expensiveModel,
      canonicalSlug: 'expensive/reviewer',
    },
    {
      model: thirdModel,
      canonicalSlug: 'third/reviewer',
    },
  ],
};

/** Model-resolution port fixture exposing every scoped model. */
const modelRegistry = {
  getAll() {
    return [
      cheapModel,
      expensiveModel,
      thirdModel,
      unsizedModel,
    ];
  },
} as unknown as AdvisorModelResolution;

/**
 Capture a synchronous error from a selection action.

 @param action - action expected to throw

 @returns caught error value
 */
function captureError(
  action: () => unknown,
): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  throw new Error('expected action to throw',);
}

/**
 Capture an error from an asynchronous action.

 @param run - action expected to fail

 @returns caught error value
 */
async function failureOf(
  run: () => Promise<unknown>,
): Promise<unknown> {
  try {
    await run();
  }
  catch (error) {
    return error;
  }
  throw new Error('expected action to fail',);
}

/**
 Build provider and host fixtures with a live scope and three providers.

 @returns providers, mutable counters, and host context
 */
function hostFixture() {
  /** First configured provider fixture. */
  const first = fauxProvider({
    provider: 'first',
    api: 'faux-first',
    models: [{
      id: 'reviewer',
      maxTokens: runConfig.maxAdvisorOutputTokens,
      cost: {
        input: 10,
        output: 10,
        cacheRead: 0,
        cacheWrite: 0,
      },
    },],
  },);
  /** Second configured provider fixture. */
  const second = fauxProvider({
    provider: 'second',
    api: 'faux-second',
    models: [{
      id: 'reviewer',
      maxTokens: runConfig.maxAdvisorOutputTokens,
      cost: {
        input: 1,
        output: 1,
        cacheRead: 0,
        cacheWrite: 0,
      },
    },],
  },);
  /** Highest-cost provider that must stay unasked outside configured arrays. */
  const outside = fauxProvider({
    provider: 'outside',
    api: 'faux-outside',
    models: [{
      id: 'reviewer',
      maxTokens: runConfig.maxAdvisorOutputTokens,
      cost: {
        input: 100,
        output: 100,
        cacheRead: 0,
        cacheWrite: 0,
      },
    },],
  },);
  /** All models exposed by the live scope and registry. */
  const all = [
    ...first.models,
    ...second.models,
    ...outside.models,
  ];
  /** Host run context resolving every provider from one registry. */
  const ctx = {
    cwd: '/fixture',
    scopedModels: all,
    transcript: {
      ...testAdvisorTranscriptSerialization,
      buildContextEntries: () => [],
    },
    modelRegistry: {
      getAll: () => all,
      getAvailable: () => all,
      getProvider: (id: string) => id === 'first'
        ? first.provider
        : id === 'second'
          ? second.provider
          : id === 'outside'
            ? outside.provider
            : undefined,
      getApiKeyAndHeaders: async () => ({
        ok: true,
        apiKey: 'fixture',
      }),
      find: (provider: string, id: string) => all.find(model => (model.provider === provider) && (model.id === id)),
    },
  } as unknown as AdvisorRunContext;
  return {
    first,
    second,
    outside,
    ctx,
  };
}

/**
 Failure response whose diagnostic is terminal and does not block its provider.

 @param label - unique failure text identifying this provider
 @returns provider error response
 */
function providerFailure(label: string,) {
  return fauxAssistantMessage('', {
    stopReason: 'error',
    errorMessage: `400: ${label} refused the request`,
  },);
}

//endregion Fixtures

await describe({
  name: 'configured defaultReviewerModel array',
  children: [
    //region Ordered selection

    it({
      name: 'keeps array order and excludes ranking candidates outside the array',
      fn: async function testArrayOrderExcludesOutside() {
        /** Scope with an unsized model added so capacity is not involved here. */
        const configuredScope: EffectiveModelScope = {
          ...scope,
          entries: [
            ...scope.entries,
            {
              model: unsizedModel,
              canonicalSlug: 'unsized/reviewer',
            },
          ],
        };
        /** Configured array deliberately opposite the cost ranking. */
        const result = selectAdvisorModel({
          scope: configuredScope,
          config: {
            ...advisorConfig,
            defaultReviewerModel: [
              'cheap/reviewer',
              'third/reviewer',
            ],
          },
          estimatedInputTokens: ADVISOR_INPUT_TOKENS,
          modelRegistry,
        },);
        expect(result.selected
          .canonicalSlug,).toBe('cheap/reviewer',);
        expect(
          result.defaultSelection
            ?.ranking
            .map(function mapSlug(score,) {
              return score.slug;
            },),
        )
          .toEqual([
            'cheap/reviewer',
            'third/reviewer',
          ],);
        expect(result.defaultSelection
          ?.reason,).toContain('candidate order is fixed to the array: cheap/reviewer, third/reviewer',);
      },
    },),
    it({
      name: 'skips and names an unresolvable array entry',
      fn: async function testSkipsUnresolvableEntry() {
        const result = selectAdvisorModel({
          scope,
          config: {
            ...advisorConfig,
            defaultReviewerModel: [
              'missing/reviewer',
              'cheap/reviewer',
            ],
          },
          estimatedInputTokens: ADVISOR_INPUT_TOKENS,
          modelRegistry,
        },);
        expect(result.selected
          .canonicalSlug,).toBe('cheap/reviewer',);
        expect(
          result.defaultSelection
            ?.ranking
            .map(function mapSlug(score,) {
              return score.slug;
            },),
        )
          .toEqual(['cheap/reviewer',],);
        expect(result.defaultSelection
          ?.reason,).toContain('"missing/reviewer" skipped (does not resolve:',);
        expect(result.defaultSelection
          ?.reason,).toContain('candidate order is fixed to the array: cheap/reviewer;',);
      },
    },),
    it({
      name: 'fails naming every unresolvable array entry and reason',
      fn: async function testAllEntriesUnresolvable() {
        const caught = captureError(function selectAllMissing() {
          return selectAdvisorModel({
            scope,
            config: {
              ...advisorConfig,
              defaultReviewerModel: [
                'missing/one',
                'missing/two',
              ],
            },
            estimatedInputTokens: ADVISOR_INPUT_TOKENS,
            modelRegistry,
          },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('"missing/one"');
        expect((caught as Error).message,).toContain('"missing/two"');
        expect((caught as Error).message,).toContain('does not resolve:',);
      },
    },),
    it({
      name: 'keeps explicit requests exact even when an array excludes them',
      fn: async function testExplicitRequestWinsOverArray() {
        const result = selectAdvisorModel({
          scope,
          requestedSlug: 'expensive/reviewer',
          config: {
            ...advisorConfig,
            defaultReviewerModel: ['cheap/reviewer',],
          },
          estimatedInputTokens: ADVISOR_INPUT_TOKENS,
          modelRegistry,
        },);
        expect(result.selected
          .canonicalSlug,).toBe('expensive/reviewer',);
        expect(result.requestedSlug,).toBe('expensive/reviewer',);
        expect(result.defaultSelection,).toBe(undefined,);
      },
    },),

    //endregion Ordered selection

    //region Ordered context candidates

    it({
      name: 'builds context candidates only for array entries in array order',
      fn: async function testRunContextArrayOnly() {
        const result = selectAdvisorRunContext({
          branch: [],
          transcript: testAdvisorTranscriptSerialization,
          config: {
            ...advisorConfig,
            defaultReviewerModel: [
              'cheap/reviewer',
              'third/reviewer',
            ],
          },
          advisorSystemPrompt: 'review carefully',
          scope,
          modelRegistry,
        },);
        expect(result.selection.selected
          .canonicalSlug,).toBe('cheap/reviewer',);
        expect(
          result.candidates
            ?.map(function mapCandidate(candidate,) {
              return candidate.scopedModel
                .canonicalSlug;
            },),
        )
          .toEqual([
            'cheap/reviewer',
            'third/reviewer',
          ],);
      },
    },),
    it({
      name: 'skips and names a capacity-ineligible array entry',
      fn: async function testSkipsCapacityIneligibleEntry() {
        /** Scope containing the unsized model beside a usable one. */
        const mixedScope: EffectiveModelScope = {
          source: 'available',
          entries: [
            {
              model: unsizedModel,
              canonicalSlug: 'unsized/reviewer',
            },
            {
              model: cheapModel,
              canonicalSlug: 'cheap/reviewer',
            },
            {
              model: expensiveModel,
              canonicalSlug: 'expensive/reviewer',
            },
          ],
        };
        const result = selectAdvisorRunContext({
          branch: [],
          transcript: testAdvisorTranscriptSerialization,
          config: {
            ...advisorConfig,
            defaultReviewerModel: [
              'unsized/reviewer',
              'cheap/reviewer',
            ],
          },
          advisorSystemPrompt: 'review carefully',
          scope: mixedScope,
          modelRegistry,
        },);
        expect(result.selection.selected
          .canonicalSlug,).toBe('cheap/reviewer',);
        expect(
          result.candidates
            ?.map(function mapCandidate(candidate,) {
              return candidate.scopedModel
                .canonicalSlug;
            },),
        )
          .toEqual(['cheap/reviewer',],);
        expect(result.selection.defaultSelection
          ?.reason,).toContain('"unsized/reviewer" skipped (not capacity-eligible:',);
        expect(result.selection.defaultSelection
          ?.reason,).not.toContain('expensive/reviewer',);
      },
    },),
    it({
      name: 'fails with an empty array refusal before choosing a candidate',
      fn: async function testEmptyArrayFails() {
        const selectionCaught = captureError(function selectEmptyArray() {
          return selectAdvisorModel({
            scope,
            config: {
              ...advisorConfig,
              defaultReviewerModel: [],
            },
            estimatedInputTokens: ADVISOR_INPUT_TOKENS,
            modelRegistry,
          },);
        },);
        expect(selectionCaught,).toBeInstanceOf(Error,);
        expect((selectionCaught as Error).message,).toContain('empty array',);

        const contextCaught = captureError(function selectEmptyArrayContext() {
          return selectAdvisorRunContext({
            branch: [],
            transcript: testAdvisorTranscriptSerialization,
            config: {
              ...advisorConfig,
              defaultReviewerModel: [],
            },
            advisorSystemPrompt: 'review carefully',
            scope,
            modelRegistry,
          },);
        },);
        expect(contextCaught,).toBeInstanceOf(Error,);
        expect((contextCaught as Error).message,).toContain('empty array',);
      },
    },),

    //endregion Ordered context candidates

    //region Provider dispatch

    it({
      name: 'falls back only along array order and never asks outside models',
      fn: async function testRunArrayOrderAndOutside() {
        const fixture = hostFixture();
        fixture.second.setResponses([providerFailure('second',),],);
        fixture.first.setResponses([fauxAssistantMessage('first array review',),],);
        fixture.outside.setResponses([fauxAssistantMessage('outside must not answer',),],);
        const result = await runAdvisor({
          ctx: fixture.ctx,
          config: {
            ...runConfig,
            defaultReviewerModel: [
              'second/reviewer',
              'first/reviewer',
            ],
          },
        },);
        expect(result.text,).toBe('first array review',);
        expect(fixture.second.state.callCount,).toBe(1,);
        expect(fixture.first.state.callCount,).toBe(1,);
        expect(fixture.outside.state.callCount,).toBe(0,);
        expect(
          result.details.operation
            ?.attempts
            .map(function attemptModel(attempt,) {
              return attempt.model;
            },),
        )
          .toEqual([
            'second/reviewer',
            'first/reviewer',
          ],);
      },
    },),
    it({
      name: 'fails naming every array entry and reason when all fail',
      fn: async function testRunAllArrayEntriesFail() {
        const fixture = hostFixture();
        fixture.second.setResponses([providerFailure('second',),],);
        fixture.first.setResponses([providerFailure('first',),],);
        fixture.outside.setResponses([fauxAssistantMessage('outside must not answer',),],);
        const caught = await failureOf(async function runAllArrayEntries() {
          await runAdvisor({
            ctx: fixture.ctx,
            config: {
              ...runConfig,
              defaultReviewerModel: [
                'second/reviewer',
                'missing/reviewer',
                'first/reviewer',
              ],
            },
          },);
        },);
        expect(caught,).toBeInstanceOf(AdvisorOperationError,);
        const { message, } = caught as Error;
        expect(message,).toContain('second/reviewer');
        expect(message,).toContain('first/reviewer');
        expect(message,).toContain('"missing/reviewer" skipped (does not resolve:');
        expect(message,).toContain('second refused the request');
        expect(message,).toContain('first refused the request');
        expect(fixture.second.state.callCount,).toBe(1,);
        expect(fixture.first.state.callCount,).toBe(1,);
        expect(fixture.outside.state.callCount,).toBe(0,);
      },
    },),
    it({
      name: 'refuses an empty array before any provider dispatch',
      fn: async function testRunEmptyArrayNoDispatch() {
        const fixture = hostFixture();
        fixture.outside.setResponses([fauxAssistantMessage('outside must not answer',),],);
        const caught = await failureOf(async function runEmptyArray() {
          await runAdvisor({
            ctx: fixture.ctx,
            config: {
              ...runConfig,
              defaultReviewerModel: [],
            },
          },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('empty array',);
        expect(fixture.first.state.callCount,).toBe(0,);
        expect(fixture.second.state.callCount,).toBe(0,);
        expect(fixture.outside.state.callCount,).toBe(0,);
      },
    },),

    //endregion Provider dispatch
  ],
},);
