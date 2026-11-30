/**
 Built-artifact tests for goal reviewer selection and fallback transport.
 
 @module
 */

import type {
  Api,
  AssistantMessageEvent,
  Model,
} from '@earendil-works/pi-ai';
import type { ExtensionContext, } from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { ScriptedStructuredReviewTransport, } from '@monochromatic-dev/pi-shared-model-review/ts';

import {
  buildBudgetedGoalReviewPrompt,
  rankPromptedReviewers,
  resolveGoalReviewerPool,
  runGoalReviewerPool,
  type GoalReviewerCandidate,
  type PromptedReviewer,
} from '../dist/final/node/index.mjs';

/**
 Build fully shaped reviewer model.
 
 @param provider - provider identity
 
 @param id - model identity
 
 @param inputCost - input price score
 
 @param outputCost - output price score
 
 @returns Pi model fixture
 */
function reviewerModel(
  {
    provider,
    id,
    inputCost,
    outputCost,
    maxTokens = 16_384,
    contextWindow = 128_000,
  }: {
    readonly provider: string;
    readonly id: string;
    readonly inputCost: number;
    readonly outputCost: number;
    readonly maxTokens?: number;
    readonly contextWindow?: number;
  },
): Model<Api> {
  return {
    id,
    name: id,
    api: 'openai-completions',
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
    contextWindow,
    maxTokens,
  };
}

/**
 Build authenticated reviewer candidate fixture.
 
 @param model - reviewer model
 
 @returns candidate with deterministic prompt and auth
 */
function reviewerCandidate(model: Model<Api>,): GoalReviewerCandidate {
  return {
    model,
    auth: { apiKey: 'key', },
    systemPrompt: 'Review independently.',
    userContent: 'Evidence.',
    transcriptTruncated: false,
    maxOutputTokens: model.maxTokens,
  };
}

/**
 Build async event stream from fixed reviewer events.
 
 @param entries - ordered reviewer events
 
 @returns async event stream
 */
async function* reviewerEvents(
  entries: readonly AssistantMessageEvent[],
): AsyncIterable<AssistantMessageEvent> {
  for (const entry of entries)
    yield entry;
}

/**
 Build private goal verdict stream.
 
 @param approved - strict approval value
 
 @param rationale - private rationale
 
 @param remainingWork - task-only denial guidance
 
 @returns one-event reviewer stream
 */
function goalVerdictStream(
  {
    approved,
    rationale,
    remainingWork,
  }: {
    readonly approved: boolean;
    readonly rationale: string;
    readonly remainingWork: string;
  },
): AsyncIterable<AssistantMessageEvent> {
  return reviewerEvents([{
    type: 'toolcall_end',
    contentIndex: 0,
    toolCall: {
      type: 'toolCall',
      id: 'goal-review',
      name: 'submit_goal_review',
      arguments: {
        approved,
        rationale,
        remaining_work: remainingWork,
      },
    },
    partial: {} as never,
  },],);
}

/**
 Build unexpected-tool reviewer failure.
 
 @param id - failure identity
 
 @returns one-event reviewer stream
 */
function goalFailureStream(id: string,): AsyncIterable<AssistantMessageEvent> {
  return reviewerEvents([{
    type: 'toolcall_end',
    contentIndex: 0,
    toolCall: {
      type: 'toolCall',
      id,
      name: `unexpected_${id}`,
      arguments: {},
    },
    partial: {} as never,
  },],);
}

/**
 Build deterministic reviewer transport data.
 
 @param responses - ordered response streams
 
 @returns mutable script state
 */
function goalReviewTransport(
  responses: readonly AsyncIterable<AssistantMessageEvent>[],
): ScriptedStructuredReviewTransport {
  return {
    nextResponseIndex: 0,
    responses,
    requests: [],
  };
}

await describe({
  name: resolveGoalReviewerPool.name,
  children: [
    it({
      name: 'excludes primary and ranks authenticated expected cost',
      fn: async () => {
        const primary = reviewerModel({
          provider: 'primary',
          id: 'model',
          inputCost: 100,
          outputCost: 100,
        },);
        const lower = reviewerModel({
          provider: 'review',
          id: 'lower',
          inputCost: 1,
          outputCost: 1,
        },);
        const higher = reviewerModel({
          provider: 'review',
          id: 'higher',
          inputCost: 2,
          outputCost: 2,
        },);
        /** Effective live-scope and auth context. */
        const context = {
          cwd: process.cwd(),
          model: primary,
          getScopedModels() {
            return [{ model: primary, }, { model: lower, }, { model: higher, },];
          },
          modelRegistry: {
            getAvailable() {
              return [primary, lower, higher,];
            },
            async getApiKeyAndHeaders() {
              return {
                ok: true,
                apiKey: 'key',
                headers: { 'x-delete': null, },
              };
            },
          },
        } as unknown as ExtensionContext;
        /** Ranked authenticated pool. */
        const pool = await resolveGoalReviewerPool({
          context,
          evidence: {
            objective: 'Objective',
            transcriptChunks: ['Evidence',],
          },
        },);
        expect(pool.candidates.map(function identity(candidate: GoalReviewerCandidate,) {
          return `${candidate.model.provider}/${candidate.model.id}`;
        },),).toEqual(['review/higher', 'review/lower',],);
        expect(pool.candidates[0]?.auth.headers,).toEqual({ 'x-delete': null, },);
        expect(rankPromptedReviewers(pool.candidates.map(function prompted(candidate,) {
          return {
            model: candidate.model,
            canonicalSlug: `${candidate.model.provider}/${candidate.model.id}`,
            systemPrompt: candidate.systemPrompt,
            userContent: candidate.userContent,
            transcriptTruncated: candidate.transcriptTruncated,
            estimatedInputTokens: 100,
            maxOutputTokens: candidate.maxOutputTokens,
          } satisfies PromptedReviewer;
        },),)[0]?.canonicalSlug,).toBe('review/higher',);
      },
    },),
    it({
      name: 'passes over a candidate whose own cap cannot size a review',
      fn: async () => {
        /** Candidate publishing no output cap at all. */
        const uncapped = reviewerModel({
          provider: 'review',
          id: 'uncapped',
          inputCost: 9,
          outputCost: 9,
          maxTokens: 0,
        },);
        /** Candidate whose cap fills its whole window. */
        const filled = reviewerModel({
          provider: 'review',
          id: 'filled',
          inputCost: 8,
          outputCost: 8,
          maxTokens: 128_000,
          contextWindow: 128_000,
        },);
        /** Candidate whose cap leaves room beside the framing allowance. */
        const sizeable = reviewerModel({
          provider: 'review',
          id: 'sizeable',
          inputCost: 1,
          outputCost: 1,
        },);
        /** Active primary model outside the reviewer scope. */
        const primary = reviewerModel({
          provider: 'primary',
          id: 'model',
          inputCost: 100,
          outputCost: 100,
        },);
        /** Effective live-scope and auth context over three candidates. */
        const context = {
          cwd: process.cwd(),
          model: primary,
          getScopedModels() {
            return [{ model: uncapped, }, { model: filled, }, { model: sizeable, },];
          },
          modelRegistry: {
            getAvailable() {
              return [uncapped, filled, sizeable,];
            },
            async getApiKeyAndHeaders() {
              return { ok: true, apiKey: 'key', };
            },
          },
        } as unknown as ExtensionContext;
        /** Pool holding only the candidate that can be sized. */
        const pool = await resolveGoalReviewerPool({
          context,
          evidence: {
            objective: 'Objective',
            transcriptChunks: ['Evidence',],
          },
        },);
        expect(pool.candidates.map(function identity(candidate: GoalReviewerCandidate,) {
          return `${candidate.model.provider}/${candidate.model.id}`;
        },),).toEqual(['review/sizeable',],);
        expect(pool.diagnostics,).toHaveLength(2,);
        expect(pool.diagnostics,).toContain('review/uncapped: Reviewer model publishes no usable output cap',);
        expect(pool.diagnostics.join('\n',),).toContain('review/filled: Reviewer context of 128000 tokens leaves no room',);
      },
    },),
    it({
      name: 'requests each candidate its own published cap',
      fn: async () => {
        /** Candidate publishing one cap. */
        const narrow = reviewerModel({
          provider: 'review',
          id: 'narrow',
          inputCost: 1,
          outputCost: 1,
          maxTokens: 1_024,
        },);
        /** Candidate publishing a larger cap. */
        const wide = reviewerModel({
          provider: 'review',
          id: 'wide',
          inputCost: 1,
          outputCost: 1,
          maxTokens: 4_096,
        },);
        /** Active primary model outside the reviewer scope. */
        const primary = reviewerModel({
          provider: 'primary',
          id: 'model',
          inputCost: 100,
          outputCost: 100,
        },);
        /** Effective live-scope and auth context over both candidates. */
        const context = {
          cwd: process.cwd(),
          model: primary,
          getScopedModels() {
            return [{ model: narrow, }, { model: wide, },];
          },
          modelRegistry: {
            getAvailable() {
              return [narrow, wide,];
            },
            async getApiKeyAndHeaders() {
              return { ok: true, apiKey: 'key', };
            },
          },
        } as unknown as ExtensionContext;
        /** Pool carrying each candidate's own reserve. */
        const pool = await resolveGoalReviewerPool({
          context,
          evidence: {
            objective: 'Objective',
            transcriptChunks: ['Evidence',],
          },
        },);
        expect(pool.candidates.map(function reserve(candidate: GoalReviewerCandidate,) {
          return [candidate.model.id, candidate.maxOutputTokens,];
        },),).toEqual([['wide', 4_096,], ['narrow', 1_024,],],);
      },
    }),
  ],
},);

await describe({
  name: runGoalReviewerPool.name,
  children: [
    it({
      name: 'uses valid denial and races distinct fallbacks after failure',
      fn: async () => {
        /** Expected-cost reviewer order. */
        const candidates = [
          reviewerCandidate(reviewerModel({
            provider: 'review',
            id: 'first',
            inputCost: 3,
            outputCost: 3,
          },),),
          reviewerCandidate(reviewerModel({
            provider: 'review',
            id: 'fallback-deny',
            inputCost: 2,
            outputCost: 2,
          },),),
          reviewerCandidate(reviewerModel({
            provider: 'other',
            id: 'fallback-fail',
            inputCost: 1,
            outputCost: 1,
          },),),
        ];
        /** Initial valid denial transport starts only first candidate. */
        const directTransport = goalReviewTransport([goalVerdictStream({
          approved: false,
          rationale: 'Evidence missing.',
          remainingWork: 'Run integration tests.',
        },),],);
        const direct = await runGoalReviewerPool({
          pool: { candidates, diagnostics: [], },
          testTransport: directTransport,
        },);
        expect(direct.verdict.remainingWork,).toBe('Run integration tests.',);
        expect(directTransport.requests,).toHaveLength(1,);
        /** Failed initial then two selected fallback transports. */
        const fallbackTransport = goalReviewTransport([
          goalFailureStream('initial',),
          goalVerdictStream({
            approved: false,
            rationale: 'Integration evidence missing.',
            remainingWork: 'Add integration evidence.',
          },),
          goalFailureStream('fallback-fail',),
        ],);
        const fallback = await runGoalReviewerPool({
          pool: { candidates, diagnostics: [], },
          testTransport: fallbackTransport,
        },);
        expect(fallback.verdict.remainingWork,).toBe('Add integration evidence.',);
        expect(fallback.reviewerIdentity,).toBe('review/fallback-deny',);
        expect(fallback.attemptedReviewerIdentities,).toEqual([
          'review/first',
          'review/fallback-deny',
          'other/fallback-fail',
        ],);
      },
    },),
    it({
      name: 'approves incident answer and denies evidence without final answer',
      fn: async () => {
        const model = reviewerModel({
          provider: 'review',
          id: 'incident',
          inputCost: 1,
          outputCost: 1,
        },);
        /** Candidate prompt containing finalized five-way answer. */
        const presentPrompt = buildBudgetedGoalReviewPrompt({
          evidence: {
            objective: 'Explain why 67 is prime in five ways',
            transcriptChunks: [
              'Assistant:\n67 is prime in these five ways:\n1. Trial division\n2. Sieve\n3. Wilson\n4. Lucas\n5. Residues',
            ],
          },
          model: {
            contextWindow: model.contextWindow,
            maxTokens: model.maxTokens,
          },
          humanInputAvailable: true,
        },);
        /** Candidate prompt containing only abandoned exploration. */
        const absentPrompt = buildBudgetedGoalReviewPrompt({
          evidence: {
            objective: 'Explain why 67 is prime in five ways',
            transcriptChunks: [
              'Finalized tool result advisor:\nUse an elliptic curve.',
              'Finalized tool result bash:\npoints 0',
            ],
          },
          model: {
            contextWindow: model.contextWindow,
            maxTokens: model.maxTokens,
          },
          humanInputAvailable: true,
        },);
        const present = await runGoalReviewerPool({
          pool: {
            candidates: [{
              ...reviewerCandidate(model,),
              systemPrompt: presentPrompt.systemPrompt,
              userContent: presentPrompt.userContent,
            },],
            diagnostics: [],
          },
          testTransport: goalReviewTransport([goalVerdictStream({
            approved: true,
            rationale: 'Five finalized explanations are present.',
            remainingWork: '',
          },),],),
        },);
        const absent = await runGoalReviewerPool({
          pool: {
            candidates: [{
              ...reviewerCandidate(model,),
              systemPrompt: absentPrompt.systemPrompt,
              userContent: absentPrompt.userContent,
            },],
            diagnostics: [],
          },
          testTransport: goalReviewTransport([goalVerdictStream({
            approved: false,
            rationale: 'Final answer absent.',
            remainingWork: 'Provide five finalized primality explanations.',
          },),],),
        },);
        expect(present.verdict.approved,).toBe(true,);
        expect(absent.verdict.approved,).toBe(false,);
        expect(presentPrompt.userContent,).toContain('67 is prime in these five ways',);
        expect(absentPrompt.userContent,).not.toContain('67 is prime in these five ways',);
      },
    },),
  ],
},);
