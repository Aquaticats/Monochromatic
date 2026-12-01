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
import { estimateTextTokens, } from '@earendil-works/pi-ai/utils/estimate';
import {
  StructuredReviewProviderError,
  type ScriptedStructuredReviewTransport,
} from '@monochromatic-dev/pi-shared-model-review/ts';

import {
  buildBudgetedGoalReviewPrompt,
  GOAL_REVIEW_TOOL_NAME,
  rankPromptedReviewers,
  resolveGoalReviewerPool,
  ReviewerContextTooLargeError,
  runGoalReviewerAttempt,
  runGoalReviewerPool,
  TRUNCATION_MARKER,
  type BudgetedGoalReviewPrompt,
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
 
 @param prompt - requested prompt, or the one this model's own budget builds
 
 @returns candidate with deterministic prompt and auth
 */
function reviewerCandidate(
  model: Model<Api>,
  prompt: BudgetedGoalReviewPrompt = buildBudgetedGoalReviewPrompt({
    evidence: {
      objective: 'Verify fake reviewer transport',
      transcriptChunks: ['Assistant:\nEvidence.',],
    },
    model: {
      contextWindow: model.contextWindow,
      maxTokens: model.maxTokens,
    },
    humanInputAvailable: true,
  },),
): GoalReviewerCandidate {
  return {
    model,
    auth: { apiKey: 'key', },
    prompt,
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

/**
 Build one terminal provider refusal stream.

 @param errorMessage - refusal text the provider sent

 @returns one-event failing stream
 */
function refusalStream(errorMessage: string,): AsyncIterable<AssistantMessageEvent> {
  return reviewerEvents([{
    type: 'error',
    reason: 'error',
    error: { errorMessage, } as never,
  },],);
}

/**
 Build the refusal a provider sends for a request it counted as too large for its ceiling.

 The body's shape is the one Pi's overflow list documents and the one the recorded
 stand-in member answered with (`package/pi-plugin/rate-limit-fallback/doc/captures.md`
 and `doc/hybrid-native-virtual-model-prototype.md`). The two counts are this fixture's
 own boundary inputs: the size it stands for is the plugin's own count of the request
 it sent, and the ceiling lies below it by a named amount.

 @param sentTokens - size this plugin counted for the request it sent

 @param ceilingTokens - ceiling the refusal states

 @returns refusal text carrying both counts
 */
function numberedRefusal(
  {
    sentTokens,
    ceilingTokens,
  }: {
    readonly sentTokens: number;
    readonly ceilingTokens: number;
  },
): string {
  return `400: {"error":{"message":"Input length (${String(sentTokens,)}) exceeds model's maximum context length (${String(ceilingTokens,)})."}}`;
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
            prompt: candidate.prompt,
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
          return [candidate.model.id, candidate.prompt.maxOutputTokens,];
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
            candidates: [reviewerCandidate(model, presentPrompt,),],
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
            candidates: [reviewerCandidate(model, absentPrompt,),],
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

//region A provider refusing the reviewer request for its size

/** Window the refusal-control candidate publishes. */
const REFUSAL_CONTEXT_WINDOW = 20_000;

/** Output cap the refusal-control candidate publishes. */
const REFUSAL_MAX_OUTPUT_TOKENS = 1_000;

/**
 Evidence length that outgrows the candidate's own evidence room.

 The room is the window less the cap less the framing, so a request carrying this much
 evidence is the fit's own cut and a shorter room has to move it.
 */
const OVERSIZED_EVIDENCE_CHARACTERS = 100_000;

/**
 Tokens the made-up numbered refusal says the request overran its ceiling by.

 A boundary input for the control, not a figure any provider published: it is how much
 evidence room the refusal leaves once its ceiling is read.
 */
const REFUSAL_OVERRUN_TOKENS = 4_000;

/**
 Synthetic's refusal as four runs of 2026-11-29 carry it, verbatim from
 `package/pi-plugin/rate-limit-fallback/doc/captures.md`, "Synthetic's size refusal, quoted form".

 It names no count, so the figures' rule has nothing to read and the evidence's own
 entries decide the shortening.
 */
const NUMBERLESS_SIZE_REFUSAL = '400 "Context limit exceeded"';

/**
 A rate limit, which is a refusal for a different reason and is never retried by this path.
 */
const RATE_LIMIT_REFUSAL = '429: {"error":{"message":"rate limit exceeded"}}';

/**
 Label of the oldest evidence entry these controls watch leave the request.
 */
const OLDEST_ENTRY_LABEL = 'oldest finalized tool result';

/**
 Evidence entries a refusal shortens, oldest first.

 Each carries its own label, so a control can say which one a shorter request lost.
 */
const SHORTENED_EVIDENCE_CHUNKS = [
  `Finalized tool result bash:\n${OLDEST_ENTRY_LABEL}\n${'old '.repeat(220,)}`,
  `Finalized tool result bash:\nmiddle finalized tool result\n${'mid '.repeat(220,)}`,
  'Assistant:\nnewest finalized answer',
] as const;

/**
 Build the refusal-control model and the prompt its own budget produces.

 @param chunks - evidence entries the prompt carries

 @returns model and the prompt a first request would send
 */
function refusalFixture(
  { chunks, }: { readonly chunks: readonly string[]; },
): {
  readonly model: Model<Api>;
  readonly prompt: BudgetedGoalReviewPrompt;
} {
  const model = reviewerModel({
    provider: 'review',
    id: 'refusing',
    inputCost: 1,
    outputCost: 1,
    maxTokens: REFUSAL_MAX_OUTPUT_TOKENS,
    contextWindow: REFUSAL_CONTEXT_WINDOW,
  },);
  return {
    model,
    prompt: buildBudgetedGoalReviewPrompt({
      evidence: {
        objective: 'Verify fake reviewer transport',
        transcriptChunks: chunks,
      },
      model: {
        contextWindow: model.contextWindow,
        maxTokens: model.maxTokens,
      },
      humanInputAvailable: true,
    },),
  };
}

/**
 Read one claim the reviewer approved, for the controls that end on a verdict.

 @returns approved verdict with a private rationale
 */
function approvedVerdictStream(): AsyncIterable<AssistantMessageEvent> {
  return goalVerdictStream({
    approved: true,
    rationale: 'The evidence supports the objective.',
    remainingWork: '',
  },);
}

/**
 Estimate the input tokens of one request the scripted transport recorded.

 @param request - recorded request snapshot

 @returns estimated input tokens of that request

 @example
 ```ts
 recordedInputTokens({ requests: transport.requests, index: 0 });
 ```
 */
function recordedInputTokens(
  {
    requests,
    index,
  }: {
    readonly requests: ScriptedStructuredReviewTransport['requests'];
    readonly index: number;
  },
): number {
  /**
   Request the control recorded at that position.
   */
  const request = requests[index];
  if (request === undefined)
    throw new Error(`the refusal control recorded no request at index ${String(index,)}`,);
  return estimateTextTokens(
    `${request.context.systemPrompt}${request.context.messages[0]?.content ?? ''}`,
  );
}

await describe({
  name: 'a provider refusing the reviewer request for its size',
  children: [
    //region A request the provider takes

    it({
      name: 'sends a request that fits exactly once',
      fn: async () => {
        const { model, prompt, } = refusalFixture({ chunks: SHORTENED_EVIDENCE_CHUNKS, },);
        const transport = goalReviewTransport([approvedVerdictStream(),],);
        const review = await runGoalReviewerPool({
          pool: {
            candidates: [reviewerCandidate(model, prompt,),],
            diagnostics: [],
          },
          testTransport: transport,
        },);
        expect(review.verdict.approved,).toBe(true,);
        expect(transport.requests,).toHaveLength(1,);
        expect(transport.requests[0]?.context.messages[0]?.content,).toBe(prompt.userContent,);
      },
    },),

    //endregion A request the provider takes

    //region A refusal for size with figures

    it({
      name: 'asks again with one shorter request that fits the figures a refusal names',
      fn: async () => {
        const { model, prompt, } = refusalFixture({
          chunks: [`Assistant:\n${'x'.repeat(OVERSIZED_EVIDENCE_CHARACTERS,)}`,],
        },);
        /**
         Ceiling the made-up refusal states, below the size the plugin counted it sent.
         */
        const ceilingTokens = prompt.estimatedInputTokens - REFUSAL_OVERRUN_TOKENS;
        const transport = goalReviewTransport([
          refusalStream(numberedRefusal({
            sentTokens: prompt.estimatedInputTokens + 1,
            ceilingTokens,
          },),),
          approvedVerdictStream(),
        ],);
        const review = await runGoalReviewerPool({
          pool: {
            candidates: [reviewerCandidate(model, prompt,),],
            diagnostics: [],
          },
          testTransport: transport,
        },);
        /**
         Input tokens of the request the provider refused.
         */
        const refusedTokens = recordedInputTokens({
          requests: transport.requests,
          index: 0,
        },);
        /**
         Input tokens of the request the shortening asked again with.
         */
        const shorterTokens = recordedInputTokens({
          requests: transport.requests,
          index: 1,
        },);
        expect(review.verdict.approved,).toBe(true,);
        expect(transport.requests,).toHaveLength(2,);
        // The second request fits the ceiling the refusal itself stated.
        expect(shorterTokens,).toBeLessThanOrEqual(ceilingTokens,);
        // And it is shorter than the one refused, so asking again made progress.
        expect(shorterTokens,).toBeLessThan(refusedTokens,);
        // The figures, not the oldest entry, are what shrank it: the shorter request still
        // carries evidence beside the framing, where dropping the only entry would not.
        expect(shorterTokens,).toBeGreaterThan(prompt.framingTokens + prompt.maxOutputTokens,);
      },
    },),

    //endregion A refusal for size with figures

    //region A refusal for size with no figures

    it({
      name: 'asks again with the oldest evidence entry left out when a refusal names no figure',
      fn: async () => {
        const { model, prompt, } = refusalFixture({ chunks: SHORTENED_EVIDENCE_CHUNKS, },);
        const transport = goalReviewTransport([
          refusalStream(NUMBERLESS_SIZE_REFUSAL,),
          approvedVerdictStream(),
        ],);
        const review = await runGoalReviewerPool({
          pool: {
            candidates: [reviewerCandidate(model, prompt,),],
            diagnostics: [],
          },
          testTransport: transport,
        },);
        expect(review.verdict.approved,).toBe(true,);
        expect(review.transcriptTruncated,).toBe(true,);
        expect(transport.requests,).toHaveLength(2,);
        expect(transport.requests[0]?.context.messages[0]?.content,).toContain(
          OLDEST_ENTRY_LABEL,
        );
        // The oldest entry is gone, and the model is told a cut was made.
        expect(transport.requests[1]?.context.messages[0]?.content,).not.toContain(
          OLDEST_ENTRY_LABEL,
        );
        expect(transport.requests[1]?.context.messages[0]?.content,).toContain(TRUNCATION_MARKER,);
        /**
         Input tokens of the request the provider refused.
         */
        const refusedTokens = recordedInputTokens({
          requests: transport.requests,
          index: 0,
        },);
        /**
         Input tokens of the request the shortening asked again with.
         */
        const shorterTokens = recordedInputTokens({
          requests: transport.requests,
          index: 1,
        },);
        expect(shorterTokens,).toBeLessThan(refusedTokens,);
      },
    },),

    //endregion A refusal for size with no figures

    //region Refusals that go on

    it({
      name: 'ends when the evidence cannot be made shorter, naming the model and the provider answer',
      fn: async () => {
        const { model, prompt, } = refusalFixture({ chunks: SHORTENED_EVIDENCE_CHUNKS, },);
        /**
         One refusal per shortening, and the one that finds nothing left to shorten.
         */
        const refusals = Array.from(
          { length: SHORTENED_EVIDENCE_CHUNKS.length + 1, },
          function refusal() {
            return refusalStream(NUMBERLESS_SIZE_REFUSAL,);
          },
        );
        const transport = goalReviewTransport(refusals,);
        /** Failure that ended the attempt. */
        let caught: unknown;
        try {
          await runGoalReviewerAttempt({
            candidate: reviewerCandidate(model, prompt,),
            testTransport: transport,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ReviewerContextTooLargeError,);
        expect((caught as Error).message,).toContain('review/refusing',);
        expect((caught as Error).message,).toContain('Context limit exceeded',);
        expect((caught as Error).message,).toContain('no shorter',);
        // One request per shortening, and the attempt stopped rather than asking again.
        expect(transport.requests,).toHaveLength(SHORTENED_EVIDENCE_CHUNKS.length + 1,);
      },
    },),

    //endregion Refusals that go on

    //region A refusal for another reason

    it({
      name: 'does not retry a refusal that is not for size',
      fn: async () => {
        const { model, prompt, } = refusalFixture({ chunks: SHORTENED_EVIDENCE_CHUNKS, },);
        const transport = goalReviewTransport([refusalStream(RATE_LIMIT_REFUSAL,),],);
        /** Failure the provider's own refusal raised. */
        let caught: unknown;
        try {
          await runGoalReviewerAttempt({
            candidate: reviewerCandidate(model, prompt,),
            testTransport: transport,
          },);
        }
        catch (error) {
          caught = error;
        }
        // The provider's own failure reaches the caller unchanged, under its own name and text.
        expect((caught as Error).name,).toBe(StructuredReviewProviderError.name,);
        expect((caught as Error).message,).toContain('rate limit exceeded',);
        expect(transport.requests,).toHaveLength(1,);
        expect(transport.requests[0]?.context.messages[0]?.content,).toBe(prompt.userContent,);
      },
    },),

    //endregion A refusal for another reason
  ],
},);

//endregion A provider refusing the reviewer request for its size
