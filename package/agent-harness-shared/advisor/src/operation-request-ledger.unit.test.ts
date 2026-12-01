/**
 Every provider request reaches the operation ledger, including a re-request after a size refusal.

 The control this file carries is issue 408's first acceptance criterion: one
 immutable ledger entry is finalized for every provider and model dispatch, and
 the aggregate counts each request's available usage once.

 The provider here is a stand-in built by this file: `fauxProvider` from
 `@earendil-works/pi-ai`, whose terminal messages are scripted below. No request
 leaves the machine. The refusal text is pi-ai's own OpenAI-compatible overflow
 wording, taken from `@earendil-works/pi-ai` `dist/utils/overflow.js`, because
 that is the reading a refusal has to survive.

 @module
 */

import {
  fauxAssistantMessage,
  fauxProvider,
} from '@earendil-works/pi-ai';
import type { SessionEntry, } from '@earendil-works/pi-coding-agent';
import * as v from 'valibot';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type AdvisorConfig,
  type AdvisorRunContext,
  DEFAULT_CONFIG,
  runAdvisor,
} from '../dist/final/node/index.mjs';
import { testAdvisorTranscriptSerialization, } from './transcript-test-fixture.ts';

//region Fixtures

/**
 Characters of retained evidence one request carries before anything is cut.

 Stand-in figure, not a producer's: it only has to be large enough that the
 refusal's stated limit leaves room for a shorter request.
 */
const EVIDENCE_CHARS = 4_000;

/**
 Token limit the refusal states for the model, in pi-ai's overflow wording.

 Stand-in figure, not a producer's: it sits below the estimator's count of the
 prepared request, so the retry has to carry shorter evidence, and above the
 request's own framing, so a shorter request is possible at all.
 */
const STATED_LIMIT_TOKENS = 200;

/**
 Output tokens the fixture config asks for, which the endpoint also publishes.
 */
const OUTPUT_TOKENS = 100;

/**
 Refusal this fixture's provider answers the first request with.
 */
const SIZE_REFUSAL = `400 "Requested token count exceeds the model's maximum context length of ${String(STATED_LIMIT_TOKENS,)} tokens"`;

/**
 Review this fixture's provider answers the second request with.
 */
const RETRY_REVIEW = 'review after the size refusal';

/**
 Retained conversation entry the prepared request is built from.
 */
const retainedEvidence: SessionEntry = {
  type: 'message',
  id: 'issue-408-retained-entry',
  parentId: null,
  timestamp: '2026-11-30T00:00:00.000Z',
  message: {
    role: 'user',
    content: `retained task evidence ${'e'.repeat(EVIDENCE_CHARS,)}`,
    timestamp: 0,
  },
};

/**
 Runtime config for this fixture, independent of the user's real home.
 */
const advisorConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  timeoutMs: 5_000,
  maxAdvisorOutputTokens: OUTPUT_TOKENS,
  source: {
    globalPath: '/fixture/global',
    projectPath: '/fixture/project',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/**
 Host run context whose endpoint publishes a window large enough to prepare a review.

 The window is only a budget input here; the refusal's stated limit is what
 forces the shorter retry.
 */
function hostFixture() {
  /**
   Provider whose two scripted answers are the refusal and the review.
   */
  const providerFixture = fauxProvider({
    api: 'faux-408',
    provider: 'fixture-408',
    models: [{
      id: 'reviewer',
      reasoning: false,
      maxTokens: OUTPUT_TOKENS,
      contextWindow: 100_000,
    },],
  },);
  providerFixture.setResponses([
    fauxAssistantMessage('', {
      stopReason: 'error',
      errorMessage: SIZE_REFUSAL,
    },),
    fauxAssistantMessage(RETRY_REVIEW,),
  ],);
  /**
   Context wired the way the pi adapter wires its own.
   */
  const ctx = {
    cwd: '/fixture',
    scopedModels: providerFixture.models,
    modelRegistry: {
      getAll() {
        return providerFixture.models;
      },
      async getApiKeyAndHeaders() {
        return {
          ok: true,
          apiKey: 'fixture-key',
        };
      },
      getProvider() {
        return providerFixture.provider;
      },
    },
    transcript: {
      ...testAdvisorTranscriptSerialization,
      buildContextEntries() {
        return [retainedEvidence,];
      },
    },
  } as unknown as AdvisorRunContext;
  return {
    providerFixture,
    ctx,
  };
}

//endregion Fixtures

//region Ledger projections

/**
 One request entry, as the ledger publishes it.
 */
const RequestViewSchema = v.object({
  request: v.number(),
  attemptId: v.number(),
  contextChars: v.number(),
  estimatedInputTokens: v.number(),
  truncated: v.boolean(),
  dispatchedAtMs: v.number(),
  endedAtMs: v.exactOptional(v.number(),),
  stopReason: v.exactOptional(v.string(),),
  diagnostic: v.exactOptional(v.string(),),
  usageIncomplete: v.boolean(),
  usage: v.exactOptional(v.object({
    totalTokens: v.number(),
    input: v.number(),
    output: v.number(),
  },),),
},);

/**
 One attempt entry, as the ledger publishes it.
 */
const AttemptViewSchema = v.object({
  id: v.number(),
  model: v.string(),
  attempt: v.number(),
  state: v.string(),
  requests: v.array(RequestViewSchema,),
  usage: v.object({
    totalTokens: v.number(),
    input: v.number(),
    output: v.number(),
  },),
},);

/**
 Operation projection this control reads.
 */
const OperationViewSchema = v.object({
  attempts: v.array(AttemptViewSchema,),
  requests: v.array(RequestViewSchema,),
  usage: v.object({
    totalTokens: v.number(),
    input: v.number(),
    output: v.number(),
  },),
},);

/**
 Read the ledger this operation published.

 @param operation - snapshot a successful or failed run returned

 @returns validated attempts and aggregate usage
 */
function readOperation(operation: unknown,) {
  return v.parse(
    OperationViewSchema,
    operation,
  );
}

//endregion Ledger projections

await describe({
  name: 'provider request ledger',
  children: [
    it({
      name: 'finalizes one entry for the refused request and one for the request that replaced it',
      fn: async function testSizeRefusalRequests() {
        /**
         Fixture host and its scripted provider.
         */
        const { providerFixture, ctx, } = hostFixture();
        /**
         Completed operation, whose ledger is the subject of this control.
         */
        const result = await runAdvisor({
          ctx,
          config: advisorConfig,
          requestedSlug: 'fixture-408/reviewer',
        },);

        // Positive control: the provider really was asked twice, so the entries
        // below have two dispatches to account for.
        expect(providerFixture.state.callCount,).toBe(2,);
        expect(result.text,).toBe(RETRY_REVIEW,);
        /**
         Ledger this operation published.
         */
        const operation = readOperation(result.details.operation,);
        expect(operation.attempts,).toHaveLength(1,);
        // Every request entry is published once, across attempts as well as inside them.
        expect(operation.requests,).toHaveLength(2,);
        /**
         Requests the one logical attempt recorded.
         */
        const requests = operation.attempts[0]?.requests;
        expect(requests,).toHaveLength(2,);
        /**
         Refused request and the request that replaced it.
         */
        const [refused, accepted,] = requests ?? [];
        if ((refused === undefined) || (accepted === undefined))
          throw new Error('the ledger recorded fewer provider requests than the provider was asked',);
        expect(refused.request,).toBe(1,);
        expect(accepted.request,).toBe(2,);
        expect(refused.attemptId,).toBe(accepted.attemptId,);
        // The refused request carried the prepared evidence; the retry carried less of it.
        expect(refused.contextChars,).toBeGreaterThan(accepted.contextChars,);
        expect(refused.truncated,).toBe(false,);
        expect(accepted.truncated,).toBe(true,);
        // Each request keeps its own terminal state and diagnostic.
        expect(refused.stopReason,).toBe('error',);
        expect(refused.diagnostic,).toContain(SIZE_REFUSAL,);
        expect(refused.endedAtMs,).toBeDefined();
        expect(accepted.stopReason,).toBe('stop',);
        expect(accepted.diagnostic,).toBeUndefined();
        expect(accepted.endedAtMs,).toBeDefined();
        // Both requests are billed, so the aggregate holds both, each once.
        expect(refused.usage,).toBeDefined();
        expect(accepted.usage,).toBeDefined();
        /**
         Tokens the two requests reported.
         */
        const requestTokens = (refused.usage?.totalTokens ?? 0) + (accepted.usage?.totalTokens ?? 0);
        expect(operation.usage.totalTokens,).toBe(requestTokens,);
        expect(operation.attempts[0]?.usage.totalTokens,).toBe(requestTokens,);
        expect(operation.usage.input,).toBe((refused.usage?.input ?? 0) + (accepted.usage?.input ?? 0),);
        expect(operation.usage.output,).toBe((refused.usage?.output ?? 0) + (accepted.usage?.output ?? 0),);
      },
    },),
  ],
},);
