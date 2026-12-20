/**
 An empty successful answer is asked again only when the endpoint can be asked
 differently, and every recovery is named in the operation ledger.

 The controls this file carries are issue 412's third, seventh and eighth
 acceptance criteria: a successful no-text response retries once on the same
 model with lower supported reasoning effort, attempt diagnostics identify the
 recovery reason and the changed reasoning level without exposing reasoning
 text, and the recovery and terminal branches are covered under one shared
 deadline.

 The providers here are stand-ins built by this file: `fauxProvider` from
 `@earendil-works/pi-ai`, whose terminal messages are scripted below. No request
 leaves the machine, and no claim about a real provider's behaviour rests on
 them.

 @module
 */

import {
  fauxAssistantMessage,
  fauxProvider,
  type AssistantMessage,
  type FauxResponseFactory,
  type SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import type { SessionEntry, } from '@earendil-works/pi-coding-agent';
import * as v from 'valibot';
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
  completeAdvisor,
  type CompleteAdvisorModel,
  DEFAULT_CONFIG,
  runAdvisor,
} from '../dist/final/node/index.mjs';
import { testAdvisorTranscriptSerialization, } from './transcript-test-fixture.ts';

//region Constants

/**
 Output tokens the fixture config asks for, which every endpoint also publishes.
 */
const OUTPUT_TOKENS = 100;

/**
 Window every fixture endpoint publishes, wide enough to size a review request.
 */
const CONTEXT_WINDOW = 100_000;

/**
 Total operation deadline these fixtures configure, in milliseconds.
 */
const TIMEOUT_MS = 5_000;

/**
 Characters of retained evidence one request carries.
 */
const EVIDENCE_CHARS = 400;

/**
 Level pi's ladder gives a reasoning model at its highest, which Advisor asks
 first.
 */
const HIGHEST_LEVEL = 'high';

/**
 The level one step below that one, which an empty answer falls to.

 Read from pi's own ladder order (`EXTENDED_THINKING_LEVELS` in
 `@earendil-works/pi-ai` `dist/models.js`) rather than typed beside the level.
 */
const LOWER_LEVEL = 'medium';

/**
 Label recorded for a request that asked for no reasoning level.

 Stand-in string, not a producer's: a reasoning endpoint in these cases always
 asks at a level, so this label can only appear if a request asked at none.
 */
const NO_REASONING_ASKED = 'none';

/**
 Review text the recovery request answers with.
 */
const RECOVERY_REVIEW = 'review after the empty answer';

/**
 Review text a second candidate answers with, used where the first endpoint
 cannot be asked differently.
 */
const SECOND_REVIEW = 'review from the other endpoint';

/**
 Token limit a size refusal states, in pi-ai's OpenAI-compatible overflow
 wording (`dist/utils/overflow.js`), so the refusal is recognized for size.
 */
const STATED_LIMIT_TOKENS = 20;

/**
 Refusal this fixture's provider answers the first request with, which asks for
 shorter evidence rather than a different reasoning level.
 */
const SIZE_REFUSAL = `400 "Requested token count exceeds the model's maximum context length of ${String(STATED_LIMIT_TOKENS,)} tokens"`;

/**
 Recovery reasons the ledger may name, in the words the records use.
 */
const INITIAL_RECOVERY = 'initial';
const NO_TEXT_RECOVERY = 'no-text-lower-reasoning';
const SIZE_RECOVERY = 'size-refusal';

//endregion Constants

//region Fixtures

/**
 Retained conversation entry every prepared request is built from.
 */
const retainedEvidence: SessionEntry = {
  type: 'message',
  id: 'issue-412-retained-entry',
  parentId: null,
  timestamp: '2026-12-01T00:00:00.000Z',
  message: {
    role: 'user',
    content: `retained task evidence ${'e'.repeat(EVIDENCE_CHARS,)}`,
    timestamp: 0,
  },
};

/**
 Runtime config for these fixtures, independent of the user's real home.
 */
const advisorConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  timeoutMs: TIMEOUT_MS,
  maxAdvisorOutputTokens: OUTPUT_TOKENS,
  source: {
    globalPath: '/fixture/global',
    projectPath: '/fixture/project',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/**
 One scripted terminal answer, as a fixture provider returns it.
 */
type AnswerScript = {
  /**
   Review text; the empty string is a successful answer with nothing visible.
   */
  readonly text?: string;
  /**
   Terminal state, which is a successful one unless a case names another.
   */
  readonly stopReason?: 'stop' | 'length' | 'error';
  /**
   Provider diagnostic for a failed terminal state.
   */
  readonly errorMessage?: string;
};

/**
 One fixture endpoint and the answers it gives in call order.
 */
type ProviderScript = {
  /**
   Registered provider identity.
   */
  readonly provider: string;
  /**
   API identity the registered provider answers.
   */
  readonly api: string;
  /**
   Model id this endpoint publishes, with its reasoning capability and cost.
   */
  readonly models: readonly {
    readonly id: string;
    readonly reasoning: boolean;
    readonly inputCost: number;
  }[];
  /**
   Answers in call order.
   */
  readonly answers: readonly AnswerScript[];
};

/**
 One provider request, as the stand-in endpoint received it.
 */
type RecordedRequest = {
  /**
   Endpoint the request addressed.
   */
  readonly model: string;
  /**
   Stream options the provider implementation was handed.
   */
  readonly options: SimpleStreamOptions;
};

/**
 Host fixture exposing every endpoint and every request it received.
 */
type HostFixture = {
  /**
   Requests in dispatch order, across all endpoints.
   */
  readonly requests: readonly RecordedRequest[];
  /**
   Calls one endpoint received.
   */
  readonly callsFor: (model: string) => number;
  /**
   Host run context wired the way the pi adapter wires its own.
   */
  readonly ctx: AdvisorRunContext;
};

/**
 Build a host whose endpoints answer the scripts this case gives.

 Every answer is recorded with the stream options it received, so the reasoning
 level and the shared deadline of a request are read from what the provider
 implementation was handed, not from a copy.
 
 @param scripts - endpoint identities and their answers in call order
 
 @returns host context and the requests its endpoints received
 */
function hostFixture(scripts: readonly ProviderScript[],): HostFixture {
  /**
   Requests every endpoint received, in dispatch order.
   */
  const requests: RecordedRequest[] = [];
  /**
   Every registered endpoint and the models it publishes.
   */
  const providers = scripts.map(function registerEndpoint(script: ProviderScript) {
    /**
     Endpoint this script answers through.
     */
    const handle = fauxProvider({
      api: script.api,
      provider: script.provider,
      models: script.models.map(function publishModel(model) {
        return {
          id: model.id,
          reasoning: model.reasoning,
          maxTokens: OUTPUT_TOKENS,
          contextWindow: CONTEXT_WINDOW,
          cost: {
            input: model.inputCost,
            output: model.inputCost,
            cacheRead: 0,
            cacheWrite: 0,
          },
        };
      },),
    },);
    /**
     One response step per scripted answer, plus one that names an over-ask.

     `fauxProvider` takes one step per request, so a case that asks an endpoint
     more times than it scripted would otherwise see a request the fixture never
     recorded. The last step records its request and fails in the fixture's own
     words, which keeps a wrong count visible in the ledger too.
     */
    handle.setResponses([
      ...script.answers.map(function scriptedAnswer(answer: AnswerScript,): FauxResponseFactory {
        return function scriptedResponse(_context, options, _state, model,) {
          requests.push({
            model: `${script.provider}/${model.id}`,
            options: options ?? {},
          },);
          return fauxAssistantMessage(answer.text ?? '', {
            ...(answer.stopReason === undefined ? {} : { stopReason: answer.stopReason, }),
            ...(answer.errorMessage === undefined ? {} : { errorMessage: answer.errorMessage, }),
          },);
        };
      },),
      function overAsked(_context, options, _state, model,) {
        requests.push({
          model: `${script.provider}/${model.id}`,
          options: options ?? {},
        },);
        throw new Error(`fixture endpoint ${script.provider} was asked more times than this case scripted`,);
      },
    ],);
    return handle;
  },);
  /**
   Every published model across the endpoints.
   */
  const models = providers.flatMap(function endpointModels(handle) {
    return [...handle.models,];
  },);
  return {
    requests,
    callsFor: (model: string,): number => requests.filter(request => request.model === model,)
      .length,
    ctx: {
      cwd: '/fixture',
      scopedModels: models,
      modelRegistry: {
        getAll() {
          return models;
        },
        async getApiKeyAndHeaders() {
          return {
            ok: true,
            apiKey: 'fixture-key',
          };
        },
        getProvider(providerId: string,) {
          return providers.find(handle => handle.provider.id === providerId,)
            ?.provider;
        },
      },
      transcript: {
        ...testAdvisorTranscriptSerialization,
        buildContextEntries() {
          return [retainedEvidence,];
        },
      },
    } as unknown as AdvisorRunContext,
  };
}

/**
 One request entry, as the ledger publishes it.
 */
const RequestViewSchema = v.object({
  request: v.number(),
  model: v.string(),
  recovery: v.string(),
  reasoning: v.exactOptional(v.string(),),
  stopReason: v.exactOptional(v.string(),),
  diagnostic: v.exactOptional(v.string(),),
},);

/**
 One attempt entry, as the ledger publishes it.
 */
const AttemptViewSchema = v.object({
  id: v.number(),
  model: v.string(),
  attempt: v.number(),
  recovery: v.string(),
  state: v.string(),
  reasoning: v.exactOptional(v.string(),),
  requests: v.array(RequestViewSchema,),
},);

/**
 Operation projection these controls read, taken from the details one run published.
 */
const OperationViewSchema = v.object({
  attempts: v.array(AttemptViewSchema,),
  requests: v.array(RequestViewSchema,),
},);

/**
 Read the ledger one run published.

 A case asserts what the provider received before reading this, so a missing
 record is reported beside a passing behaviour rather than instead of it.

 @param operation - details field of a successful run

 @returns validated attempt and request records
 */
function readOperation(operation: unknown,) {
  return v.parse(
    OperationViewSchema,
    operation,
  );
}

/**
 Capture the error a run throws.

 @param action - run expected to fail

 @returns caught Error instance
 */
async function captureError(action: () => Promise<unknown>,): Promise<Error> {
  try {
    await action();
  }
  catch (error) {
    if (Error.isError(error,))
      return error;
    throw new Error(`expected Error, received ${String(error,)}`, { cause: error, },);
  }
  throw new Error('expected the run to fail',);
}

/**
 Model-resolution port serving auth to one in-process request.

 The exact-model boundary reads auth and the provider registry only, so the
 remaining registry reads are unreachable here and are named as such.

 @param apiKey - key the port resolves for the request

 @returns model-resolution port fixture
 */
function modelResolutionFor(apiKey: string,): AdvisorModelResolution {
  return {
    async getApiKeyAndHeaders() {
      return {
        ok: true,
        apiKey,
      };
    },
  } as unknown as AdvisorModelResolution;
}

//endregion Fixtures

//region A default call

await describe({
  name: runAdvisor.name,
  children: [
    it({
      name: 'asks the same model again one reasoning step lower after an empty answer',
      fn: async function testLowerReasoningRecovery() {
        /**
         Host whose one endpoint answers nothing, then a review.
         */
        const fixture = hostFixture([{
          provider: 'first',
          api: 'faux-412-first',
          models: [{ id: 'alpha', reasoning: true, inputCost: 10, },],
          answers: [{ text: '', }, { text: RECOVERY_REVIEW, },],
        },],);

        /**
         Completed run, whose review and ledger are the subject of this control.
         */
        const result = await runAdvisor({
          ctx: fixture.ctx,
          config: advisorConfig,
        },);

        // Positive control: the recovery request really was sent.
        expect(fixture.requests,).toHaveLength(2,);
        expect(result.text,).toBe(RECOVERY_REVIEW,);
        // The second request asks for a strictly lower supported level.
        expect(fixture.requests.map(request => request.options.reasoning),).toEqual([
          HIGHEST_LEVEL,
          LOWER_LEVEL,
        ],);
        // Every attempt of one operation shares the caller's deadline.
        expect(fixture.requests[1]?.options.timeoutMs,).toBeLessThanOrEqual(
          fixture.requests[0]?.options.timeoutMs ?? 0,
        );
        /**
         Ledger this operation published.
         */
        const operation = readOperation(result.details.operation,);
        // The ledger names why each request was sent and the level it asked at.
        expect(operation.attempts.map(attempt => attempt.recovery),).toEqual([
          INITIAL_RECOVERY,
          NO_TEXT_RECOVERY,
        ],);
        expect(operation.attempts.map(attempt => attempt.reasoning),).toEqual([
          HIGHEST_LEVEL,
          LOWER_LEVEL,
        ],);
        expect(operation.requests.map(request => request.recovery),).toEqual([
          INITIAL_RECOVERY,
          NO_TEXT_RECOVERY,
        ],);
        expect(operation.requests.map(request => request.reasoning),).toEqual([
          HIGHEST_LEVEL,
          LOWER_LEVEL,
        ],);
      },
    },),
    it({
      name: 'makes no second request when the model advertises no lower reasoning level',
      fn: async function testNoLowerLevel() {
        /**
         Host whose one endpoint has no extended reasoning and answers nothing.
         */
        const fixture = hostFixture([{
          provider: 'first',
          api: 'faux-412-plain',
          models: [{ id: 'alpha', reasoning: false, inputCost: 10, },],
          answers: [{ text: '', },],
        },],);

        /**
         Failure this run ended with.
         */
        const caught = await captureError(async function run(): Promise<unknown> {
          return await runAdvisor({
            ctx: fixture.ctx,
            config: advisorConfig,
          },);
        },);

        // One request, because a second would repeat the first.
        expect(fixture.requests,).toHaveLength(1,);
        expect(caught,).toBeInstanceOf(AdvisorOperationError,);
        // The reason names the empty answer that ended the endpoint.
        expect(caught.message,).toContain('no visible text',);
      },
    },),
    it({
      name: 'moves to the next candidate instead of repeating an endpoint with no lower level',
      fn: async function testNextCandidateAfterNoLowerLevel() {
        /**
         Host whose first-ranked endpoint answers nothing and whose second answers a review.
         */
        const fixture = hostFixture([
          {
            provider: 'first',
            api: 'faux-412-plain',
            models: [{ id: 'alpha', reasoning: false, inputCost: 10, },],
            answers: [{ text: '', },],
          },
          {
            provider: 'other',
            api: 'faux-412-review',
            models: [{ id: 'beta', reasoning: false, inputCost: 1, },],
            answers: [{ text: SECOND_REVIEW, },],
          },
        ],);

        const result = await runAdvisor({
          ctx: fixture.ctx,
          config: advisorConfig,
        },);

        expect(fixture.callsFor('first/alpha',),).toBe(1,);
        expect(fixture.callsFor('other/beta',),).toBe(1,);
        // Two requests in all: the endpoint that answered nothing was not asked
        // the identical question again.
        expect(fixture.requests,).toHaveLength(2,);
        expect(result.text,).toBe(SECOND_REVIEW,);
        /**
         Ledger this operation published.
         */
        const operation = readOperation(result.details.operation,);
        expect(operation.attempts.map(attempt => attempt.recovery),).toEqual([
          INITIAL_RECOVERY,
          INITIAL_RECOVERY,
        ],);
      },
    },),
    it({
      name: 'keeps an explicit request on its own model when it cannot be asked differently',
      fn: async function testExplicitRequestStays() {
        /**
         Host whose first-ranked endpoint answers nothing and whose second would answer a review.
         */
        const fixture = hostFixture([
          {
            provider: 'first',
            api: 'faux-412-plain',
            models: [{ id: 'alpha', reasoning: false, inputCost: 10, },],
            answers: [{ text: '', },],
          },
          {
            provider: 'other',
            api: 'faux-412-review',
            models: [{ id: 'beta', reasoning: false, inputCost: 1, },],
            answers: [{ text: SECOND_REVIEW, },],
          },
        ],);

        /**
         Failure the explicit request ended with.
         */
        const caught = await captureError(async function run(): Promise<unknown> {
          return await runAdvisor({
            ctx: fixture.ctx,
            config: advisorConfig,
            requestedSlug: 'first/alpha',
          },);
        },);

        expect(fixture.callsFor('first/alpha',),).toBe(1,);
        // Exact requests never switch models, whatever the failure.
        expect(fixture.callsFor('other/beta',),).toBe(0,);
        expect(caught,).toBeInstanceOf(AdvisorOperationError,);
      },
    },),
    it({
      name: 'records a re-request for size without changing the reasoning level',
      fn: async function testSizeRefusalKeepsLevel() {
        /**
         Host whose endpoint refuses the first request for its size, then answers.
         */
        const fixture = hostFixture([{
          provider: 'first',
          api: 'faux-412-size',
          models: [{ id: 'alpha', reasoning: true, inputCost: 10, },],
          answers: [
            { stopReason: 'error', errorMessage: SIZE_REFUSAL, },
            { text: RECOVERY_REVIEW, },
          ],
        },],);

        const result = await runAdvisor({
          ctx: fixture.ctx,
          config: advisorConfig,
        },);

        expect(fixture.requests,).toHaveLength(2,);
        expect(result.text,).toBe(RECOVERY_REVIEW,);
        /**
         Ledger this operation published.
         */
        const operation = readOperation(result.details.operation,);
        // Both requests of one attempt were sent at one level: the evidence
        // changed, not the policy.
        expect(operation.requests.map(request => request.reasoning),).toEqual([
          HIGHEST_LEVEL,
          HIGHEST_LEVEL,
        ],);
        // And the ledger says which of them replaced a refused one.
        expect(operation.requests.map(request => request.recovery),).toEqual([
          INITIAL_RECOVERY,
          SIZE_RECOVERY,
        ],);
        expect(operation.attempts.map(attempt => attempt.recovery),).toEqual([
          INITIAL_RECOVERY,
        ],);
      },
    },),
  ],
},);

//endregion A default call

//region The exact-model boundary

await describe({
  name: completeAdvisor.name,
  children: [
    it({
      name: 'asks one reasoning step lower after an empty answer',
      fn: async function testExactLowerReasoning() {
        /**
         Reasoning level each request asked for, or the label for a request
         that asked for none.
         */
        const levels: string[] = [];
        /**
         Answers in call order: an empty successful answer, then a review.
         */
        const answers = [fauxAssistantMessage('',), fauxAssistantMessage(RECOVERY_REVIEW,),];
        /**
         Stand-in provider recording the level it was asked at.
         
         @param attempt - provider options this request carries
         
         @returns terminal answer
         */
        async function completeModel(attempt: Parameters<CompleteAdvisorModel>[0],): Promise<AssistantMessage> {
          levels.push(attempt.providerOptions?.reasoning ?? NO_REASONING_ASKED,);
          /**
           Answer selected for this request.
           */
          const answer = answers.shift();
          if (answer === undefined)
            throw new Error('the provider was asked more times than this case scripted',);
          return answer;
        }

        const response = await completeAdvisor({
          ctx: modelResolutionFor('fixture-key',),
          model: {
            id: 'alpha',
            name: 'Alpha',
            api: 'faux',
            provider: 'first',
            baseUrl: 'https://example.invalid',
            reasoning: true,
            input: ['text',],
            cost: {
              input: 1,
              output: 1,
              cacheRead: 0,
              cacheWrite: 0,
            },
            contextWindow: CONTEXT_WINDOW,
            maxTokens: OUTPUT_TOKENS,
          },
          config: advisorConfig,
          advisorContext: {
            text: 'serialized evidence',
            serializedText: 'serialized evidence',
            maxContextChars: 1_000,
            originalChars: 19,
            finalChars: 19,
            truncated: false,
            includedMessageCount: 1,
            estimatedInputTokens: 10,
          },
          completeModel,
        },);

        expect(levels,).toEqual([HIGHEST_LEVEL, LOWER_LEVEL,],);
        expect(response.content,).toEqual([{ type: 'text', text: RECOVERY_REVIEW, },],);
      },
    },),
    it({
      name: 'makes no second request when the model advertises no lower level',
      fn: async function testExactNoLowerLevel() {
        /**
         Cell holding the requests the stand-in provider received.
         */
        const calls = { count: 0, };
        /**
         Stand-in provider answering successfully with nothing visible.
         
         @returns terminal answer carrying no text
         */
        async function completeModel(): Promise<AssistantMessage> {
          calls.count += 1;
          return fauxAssistantMessage('',);
        }

        /**
         Failure this call ended with.
         */
        const caught = await captureError(async function complete(): Promise<unknown> {
          return await completeAdvisor({
            ctx: modelResolutionFor('fixture-key',),
            model: {
              id: 'plain',
              name: 'Plain',
              api: 'faux',
              provider: 'first',
              baseUrl: 'https://example.invalid',
              reasoning: false,
              input: ['text',],
              cost: {
                input: 1,
                output: 1,
                cacheRead: 0,
                cacheWrite: 0,
              },
              contextWindow: CONTEXT_WINDOW,
              maxTokens: OUTPUT_TOKENS,
            },
            config: advisorConfig,
            advisorContext: {
              text: 'serialized evidence',
              serializedText: 'serialized evidence',
              maxContextChars: 1_000,
              originalChars: 19,
              finalChars: 19,
              truncated: false,
              includedMessageCount: 1,
              estimatedInputTokens: 10,
            },
            completeModel,
          },);
        },);

        // One request, because a second would repeat the first.
        expect(calls.count,).toBe(1,);
        expect(caught.message,).toContain('no reasoning level below',);
      },
    },),
  ],
},);

//endregion The exact-model boundary
