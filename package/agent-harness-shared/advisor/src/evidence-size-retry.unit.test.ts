/**
 Unit tests for asking one model again with shorter evidence after a size refusal.

 Every provider answer here is a stand-in built by this file: no request leaves
 the machine, and no claim about a real provider's behaviour rests on them.
 The estimator is the shared text-only one, so a budget is read from an
 estimator rather than typed here.

 @module
 */

import type {
  Api,
  AssistantMessage,
  Context,
  Model,
} from '@earendil-works/pi-ai';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { estimateAdvisorInputTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import {
  type AdvisorConfig,
  type AdvisorContext,
  type AdvisorModelResolution,
  type AdvisorSizeRefusalReading,
  type AdvisorTranscriptSerialization,
  askAdvisorWithShrinkingEvidence,
  buildAdvisorUserMessageText,
  CONTEXT_TRUNCATION_MARKER,
  DEFAULT_CONFIG,
  truncateContext,
  type CompleteAdvisorModel,
  requestAdvisor,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 System prompt this case's requests carry beside the evidence.

 Stand-in text, not a producer's: it stands for the framing a review request
 costs, and the estimator charges for it as for any text.
 */
const SYSTEM_PROMPT = 'review carefully and cite the conversation';

/**
 Characters the model's window holds.
 */
const CONTEXT_WINDOW = 4_000;

/**
 Output tokens the model record publishes, which its window must also hold.
 */
const PUBLISHED_CAP = 500;

/**
 Provider timeout for these in-process cases.
 */
const TIMEOUT_MS = 5_000;

/**
 Output budget the request asks for, below the published cap so the request keeps it.
 */
const ADVISOR_OUTPUT_TOKENS = 100;

/**
 Evidence parts the serialized conversation holds in these cases.
 */
const EVIDENCE_PARTS = 4;

/**
 Characters each evidence part fills to.
 */
const EVIDENCE_PART_CHARS = 400;

/**
 Characters the serializer puts between two conversations parts.
 */
const EVIDENCE_PART_SEPARATOR_CHARS = '\n\n'.length;

/**
 Lengths of the evidence parts this file builds, the largest in the middle.
 */
const PART_CHARS: readonly number[] = [
  EVIDENCE_PART_CHARS,
  EVIDENCE_PART_CHARS * 3,
  EVIDENCE_PART_CHARS + 20,
  EVIDENCE_PART_CHARS - 20,
];

/**
 Largest part a cut keeping the head and the tail may remove.
 */
const LARGEST_MIDDLE_PART_CHARS = Math.max(...PART_CHARS.slice(1, -1,),);

/**
 A limit an answer states for a request this file sends, in tokens.

 Stand-in figure, not a producer's: it only has to sit below the prepared
 request's own estimate, so the case shows the cut the answer's number forced.
 */
const STATED_LIMIT_TOKENS = 200;

/**
 Sizes the recorded refusal states: none at all.

 Capture: `doc/captures.md`, "Synthetic's size refusal, quoted form".
 */
const RECORDED_SIZE_REFUSAL = '400 "Context limit exceeded"';

/**
 A refusal for size whose text states a limit, in the shape an OpenAI-compatible
 proxy writes (`@earendil-works/pi-ai` `dist/utils/overflow.js`).
 */
const STATED_LIMIT_REFUSAL = `400 "Requested token count exceeds the model's maximum context length of ${String(STATED_LIMIT_TOKENS,)} tokens"`;

/**
 A failure that is not a refusal for size: a credential the provider does not have.
 */
const NOT_A_SIZE_REFUSAL = '401 "Invalid API key"';

/**
 Build one serialized conversation part.
 
 @param label - bracketed label the serializer opens the part with
 
 @param chars - characters the part fills to
 
 @returns one serialized part
 */
function part(label: string, chars: number,): string {
  /**
   Label the serializer prints before the part's own text.
   */
  const opening = `${label}: `;
  return `${opening}${'y'.repeat(Math.max(0, chars - opening.length,),)}`;
}

/**
 Serialized conversation of equal parts, as the serializer joins them.
 
 @returns evidence whose parts are all worth removing
 */
function serializedEvidence(): string {
  return PART_CHARS.map(function evidencePart(chars) {
    return part('[Tool result]', chars,);
  },).join('\n\n',);
}

/**
 Build the prepared context a request starts from.
 
 @returns context cut to the model-derived evidence budget
 */
function preparedContext(): AdvisorContext {
  /**
   Serialized evidence before truncation.
   */
  const serializedText = serializedEvidence();
  return {
    text: serializedText,
    serializedText,
    maxContextChars: serializedText.length,
    originalChars: serializedText.length,
    finalChars: serializedText.length,
    truncated: false,
    includedMessageCount: EVIDENCE_PARTS,
    estimatedInputTokens: estimateRequestTokens(serializedText,),
  };
}

/**
 Count the whole request carrying one evidence text, as a host seam counts it.
 
 The shared text-only estimator is the figure DSH hands in, so this file's
 expected sizes are read from an estimator rather than typed.

 @param evidenceText - serialized evidence the request carries

 @returns estimated whole-request tokens
 */
function estimateRequestTokens(evidenceText: string,): number {
  return estimateAdvisorInputTokens({
    systemPrompt: SYSTEM_PROMPT,
    contextText: buildAdvisorUserMessageText({ contextText: evidenceText, },),
  },);
}

/**
 Count the evidence alone, which sizes a shortened cut.

 @param evidenceText - serialized evidence

 @returns estimated evidence tokens
 */
function estimateEvidenceTokens(evidenceText: string,): number {
  return estimateAdvisorInputTokens({
    systemPrompt: '',
    contextText: evidenceText,
  },);
}

/**
 Build a terminal provider answer with no review text.
 
 @param overrides - stop reason and error text for this answer
 
 @returns terminal assistant message
 */
function answer(
  overrides: Readonly<{
    stopReason: AssistantMessage['stopReason'];
    errorMessage?: string;
  }>,
): AssistantMessage {
  return {
    role: 'assistant',
    content: [],
    api: 'faux',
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
    stopReason: overrides.stopReason,
    ...(overrides.errorMessage === undefined ? {} : { errorMessage: overrides.errorMessage, }),
    timestamp: 0,
  };
}

/**
 A successful answer carrying review text.
 */
const SUCCESSFUL_ANSWER = {
  ...answer({ stopReason: 'stop', },),
  content: [{ type: 'text', text: 'advisor answer', },],
} satisfies AssistantMessage;

/**
 Read the user-message text one request carries.

 @param context - provider context the completion boundary was handed

 @returns every text block of the user message, joined
 */
function userTextOf(context: Context,): string {
  /**
   Text of the request's user message blocks.
   */
  const blocks: string[] = [];
  for (const message of context.messages) {
    if ((message.role !== 'user') || ((typeof message.content) === 'string'))
      continue;
    for (const block of message.content) {
      if (block.type === 'text')
        blocks[blocks.length] = block.text;
    }
  }
  return blocks.join('',);
}

/**
 Build the provider boundary this suite drives, recording each evidence text.
 
 @param responses - answers returned in call order
 
 @param askedEvidence - mutable sink for each request's evidence text
 
 @returns provider boundary over the stand-in answers
 */
function askSequence(
  {
    responses,
    askedEvidence,
  }: {
    readonly responses: readonly AssistantMessage[];
    readonly askedEvidence: string[];
  },
) {
  /**
   Answers not yet returned.
   */
  const remaining = [...responses,];
  return async function ask(advisorContext: AdvisorContext,): Promise<AssistantMessage> {
    askedEvidence.push(advisorContext.text,);
    /**
     Answer selected for this request.
     */
    const response = remaining.shift();
    if (response === undefined)
      throw new Error('the provider was asked more times than this case scripted',);
    return response;
  };
}

/**
 Fixture Advisor config.
 */
const advisorConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  timeoutMs: TIMEOUT_MS,
  maxAdvisorOutputTokens: ADVISOR_OUTPUT_TOKENS,
  source: {
    globalPath: '/home/test/.pi/agent/extensions/pi-advisor.json',
    projectPath: '/repo/.pi/extensions/pi-advisor.json',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/**
 Fixture model record whose own cap and window size the request.
 */
const fixtureModel: Model<Api> = {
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
  contextWindow: CONTEXT_WINDOW,
  maxTokens: PUBLISHED_CAP,
};

/**
 Model-resolution port serving auth to the in-process request.
 */
const modelResolution = {
  async getApiKeyAndHeaders() {
    return {
      ok: true,
      apiKey: 'test-key',
    };
  },
} as unknown as AdvisorModelResolution;

/**
 Transcript seam whose estimate the retry sizes a shortened request with.
 */
const transcript: AdvisorTranscriptSerialization = {
  convertToLlm: (messages,) => messages as never,
  serializeConversation: () => '',
  estimateInputTokens({
    systemPrompt,
    contextText,
  }: {
    readonly systemPrompt: string;
    readonly contextText: string;
  },): number {
    return estimateAdvisorInputTokens({
      systemPrompt,
      contextText,
    },);
  },
};

/**
 The host reading this suite hands in, which owns the recorded wording pi's own
 detector misses (`isSizeRefusal` in the pool package does this in the plugin).
 */
function readsSizeRefusal(message: AssistantMessage,): boolean {
  return ((message.stopReason === 'error')
    && ((message.errorMessage ?? '').includes('Context limit exceeded',)));
}

/**
 The reading this suite hands the core, typed as the port the adapter fills.
 */
const sizeRefusalReading: AdvisorSizeRefusalReading = readsSizeRefusal;

//endregion Fixtures

await describe({
  name: askAdvisorWithShrinkingEvidence.name,
  children: [
    it({
      name: 'sends a request that fits once',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Terminal answer to the single request.
         */
        const response = await askAdvisorWithShrinkingEvidence({
          modelSlug: 'faux-provider/reviewer',
          advisorContext: preparedContext(),
          estimateRequestTokens,
          estimateEvidenceTokens,
          ask: askSequence({
            responses: [SUCCESSFUL_ANSWER,],
            askedEvidence,
          },),
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(1,);
      },
    },),
    it({
      name: 'asks once more with evidence the stated numbers allow',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Terminal answer after the second request.
         */
        const response = await askAdvisorWithShrinkingEvidence({
          modelSlug: 'faux-provider/reviewer',
          advisorContext: preparedContext(),
          estimateRequestTokens,
          estimateEvidenceTokens,
          ask: askSequence({
            responses: [
              answer({
                stopReason: 'error',
                errorMessage: STATED_LIMIT_REFUSAL,
              },),
              SUCCESSFUL_ANSWER,
            ],
            askedEvidence,
          },),
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(2,);
        /**
         Evidence the second request carried.
         */
        const retried = askedEvidence[1] ?? '';
        expect(retried.length,).toBeLessThan(askedEvidence[0]?.length ?? 0,);
        // Control: the request the provider refused was larger than the limit it states.
        expect(estimateRequestTokens(askedEvidence[0] ?? '',),).toBeGreaterThan(STATED_LIMIT_TOKENS,);
        expect(estimateRequestTokens(retried,),).toBeLessThanOrEqual(STATED_LIMIT_TOKENS,);
        // What was left out is said the way a cut transcript already is.
        expect(retried,).toContain(CONTEXT_TRUNCATION_MARKER,);
      },
    },),
    it({
      name: 'asks once more with one whole part removed when the answer states no size',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Terminal answer after the second request.
         */
        const response = await askAdvisorWithShrinkingEvidence({
          modelSlug: 'faux-provider/reviewer',
          readsSizeRefusal: sizeRefusalReading,
          advisorContext: preparedContext(),
          estimateRequestTokens,
          estimateEvidenceTokens,
          ask: askSequence({
            responses: [
              answer({
                stopReason: 'error',
                errorMessage: RECORDED_SIZE_REFUSAL,
              },),
              SUCCESSFUL_ANSWER,
            ],
            askedEvidence,
          },),
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(2,);
        /**
         Evidence the second request carried.
         */
        const retried = askedEvidence[1] ?? '';
        // The largest middle part and the separator it took went, and the marker says so.
        expect(askedEvidence[0]?.length ?? 0,).toBeGreaterThan(retried.length,);
        expect(
          (askedEvidence[0]?.length ?? 0) - retried.length,
        ).toBe(LARGEST_MIDDLE_PART_CHARS + EVIDENCE_PART_SEPARATOR_CHARS,);
        expect(retried,).toContain(CONTEXT_TRUNCATION_MARKER,);
      },
    },),
    it({
      name: 'ends when refusals go on and the evidence is gone',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Refusal every request meets, with no size to shorten by.
         */
        const refusal = answer({
          stopReason: 'error',
          errorMessage: RECORDED_SIZE_REFUSAL,
        },);
        /**
         Failure raised once the evidence holds nothing more.
         */
        let caught: unknown;
        try {
          await askAdvisorWithShrinkingEvidence({
            modelSlug: 'faux-provider/reviewer',
            readsSizeRefusal: sizeRefusalReading,
            advisorContext: preparedContext(),
            estimateRequestTokens,
            estimateEvidenceTokens,
            // The scripted provider refuses every request it is asked.
            ask(advisorContext) {
              askedEvidence.push(advisorContext.text,);
              return Promise.resolve(refusal,);
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('faux-provider/reviewer',);
        expect((caught as Error).message,).toContain('Context limit exceeded',);
        // The evidence ran out rather than the retries, so at least one request was made and every
        // one of them was refused.
        expect(askedEvidence.length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'does not ask again after a failure that is not for size',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Terminal answer that is no refusal for size.
         */
        const credentialFailure = answer({
          stopReason: 'error',
          errorMessage: NOT_A_SIZE_REFUSAL,
        },);
        /**
         Answer the caller receives unchanged.
         */
        const response = await askAdvisorWithShrinkingEvidence({
          modelSlug: 'faux-provider/reviewer',
          readsSizeRefusal: sizeRefusalReading,
          advisorContext: preparedContext(),
          estimateRequestTokens,
          estimateEvidenceTokens,
          ask: askSequence({
            responses: [credentialFailure,],
            askedEvidence,
          },),
        },);
        expect(response,).toBe(credentialFailure,);
        expect(askedEvidence,).toHaveLength(1,);
      },
    },),
    it({
      name: 'does not read a successful answer as a refusal',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Answer the caller receives unchanged.
         */
        const response = await askAdvisorWithShrinkingEvidence({
          modelSlug: 'faux-provider/reviewer',
          readsSizeRefusal: sizeRefusalReading,
          advisorContext: preparedContext(),
          estimateRequestTokens,
          estimateEvidenceTokens,
          ask: askSequence({
            responses: [SUCCESSFUL_ANSWER,],
            askedEvidence,
          },),
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(1,);
      },
    },),
  ],
},);

await describe({
  name: requestAdvisor.name,
  children: [
    it({
      name: 'reports each request it sends, with the sizes and the evidence that request carried',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Sizes the dispatch boundary reported before each request.
         */
        const reported: { readonly contextChars?: number; readonly truncated?: boolean }[] = [];
        /**
         Evidence the first request carries, before any refusal.
         */
        const advisorContext = preparedContext();
        /**
         Answers in call order: one refusal for size, then a review.
         */
        const responses = [
          answer({
            stopReason: 'error',
            errorMessage: RECORDED_SIZE_REFUSAL,
          },),
          SUCCESSFUL_ANSWER,
        ];
        /**
         Completion implementation over the scripted answers.
         */
        async function completeModel({
          context,
        }: {
          readonly context: Context;
        },): Promise<AssistantMessage> {
          /**
           User text this request carries.
           */
          const asked = userTextOf(context,);
          askedEvidence.push(asked,);
          /**
           Answer selected for this request.
           */
          const response = responses.shift();
          if (response === undefined)
            throw new Error('the provider was asked more times than this case scripted',);
          return response;
        }
        /**
         Terminal answer after the retry.
         */
        const response = await requestAdvisor({
          ctx: modelResolution,
          model: fixtureModel,
          config: {
            ...advisorConfig,
            maxContextChars: advisorContext.maxContextChars,
          },
          advisorContext,
          transcript,
          readsSizeRefusal: sizeRefusalReading,
          completeModel,
          onDispatch(metadata): void {
            reported.push(metadata,);
          },
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(2,);
        // The first request reported the prepared sizes; the retry reported its own smaller ones.
        expect(reported,).toHaveLength(2,);
        expect(reported[0]?.contextChars,).toBe(advisorContext.finalChars,);
        expect(reported[1]?.contextChars,).toBeLessThan(reported[0]?.contextChars ?? 0,);
        expect(reported[1]?.truncated,).toBe(true,);
        // The evidence the second request carried is the prepared conversation cut to the size the
        // retry reported, so the reported numbers are the ones the provider received.
        expect(askedEvidence[1],).toBe(
          buildAdvisorUserMessageText({
            contextText: truncateContext({
              text: advisorContext.serializedText,
              maxChars: reported[1]?.contextChars ?? 0,
            },).text,
          },),
        );
      },
    },),
  ],
},);

await describe({
  name: requestAdvisor.name,
  children: [
    it({
      name: 'reports each request it sends, with the sizes and the evidence that request carried',
      fn: async () => {
        /**
         Evidence each request carried.
         */
        const askedEvidence: string[] = [];
        /**
         Sizes the dispatch boundary reported before each request.
         */
        const reported: { readonly contextChars?: number; readonly truncated?: boolean }[] = [];
        /**
         Evidence the first request carries, before any refusal.
         */
        const advisorContext = preparedContext();
        /**
         Answers in call order: one refusal for size, then a review.
         */
        const responses = [
          answer({
            stopReason: 'error',
            errorMessage: RECORDED_SIZE_REFUSAL,
          },),
          SUCCESSFUL_ANSWER,
        ];
        /**
         Completion implementation over the scripted answers.
         */
        async function completeModel({
          context,
        }: {
          readonly context: Context;
        },): Promise<AssistantMessage> {
          /**
           User text this request carries.
           */
          const asked = userTextOf(context,);
          askedEvidence.push(asked,);
          /**
           Answer selected for this request.
           */
          const response = responses.shift();
          if (response === undefined)
            throw new Error('the provider was asked more times than this case scripted',);
          return response;
        }
        /**
         Terminal answer after the retry.
         */
        const response = await requestAdvisor({
          ctx: modelResolution,
          model: fixtureModel,
          config: {
            ...advisorConfig,
            maxContextChars: advisorContext.maxContextChars,
          },
          advisorContext,
          transcript,
          readsSizeRefusal: sizeRefusalReading,
          completeModel,
          onDispatch(metadata): void {
            reported.push(metadata,);
          },
        },);
        expect(response,).toBe(SUCCESSFUL_ANSWER,);
        expect(askedEvidence,).toHaveLength(2,);
        // The first request reported the prepared sizes; the retry reported its own smaller ones.
        expect(reported,).toHaveLength(2,);
        expect(reported[0]?.contextChars,).toBe(advisorContext.finalChars,);
        expect(reported[1]?.contextChars,).toBeLessThan(reported[0]?.contextChars ?? 0,);
        expect(reported[1]?.truncated,).toBe(true,);
        // The evidence the second request carried is the prepared conversation cut to the size the
        // retry reported, so the reported numbers are the ones the provider received.
        expect(askedEvidence[1],).toContain(CONTEXT_TRUNCATION_MARKER,);
        expect(askedEvidence[1],).toBe(
          buildAdvisorUserMessageText({
            contextText: truncateContext({
              text: advisorContext.serializedText,
              maxChars: reported[1]?.contextChars ?? 0,
            },).text,
          },),
        );
      },
    },),
    it({
      name: 'settles each request it sends before the next one replaces it',
      fn: async () => {
        /**
         Settlements in the order the requests reported them.
         */
        const settled: { readonly stopReason?: string; readonly diagnostic?: string }[] = [];
        /**
         Answers in call order: one refusal for size, then a review.
         */
        const responses = [
          answer({
            stopReason: 'error',
            errorMessage: RECORDED_SIZE_REFUSAL,
          },),
          SUCCESSFUL_ANSWER,
        ];
        /**
         Completion implementation over the scripted answers.
         */
        async function completeModel(): Promise<AssistantMessage> {
          /**
           Answer selected for this request.
           */
          const response = responses.shift();
          if (response === undefined)
            throw new Error('the provider was asked more times than this case scripted',);
          return response;
        }
        /**
         Evidence the first request carries, before any refusal.
         */
        const advisorContext = preparedContext();
        await requestAdvisor({
          ctx: modelResolution,
          model: fixtureModel,
          config: {
            ...advisorConfig,
            maxContextChars: advisorContext.maxContextChars,
          },
          advisorContext,
          transcript,
          readsSizeRefusal: sizeRefusalReading,
          completeModel,
          onRequestSettled(outcome): void {
            settled.push(outcome,);
          },
        },);
        // The refusal is settled before the retry is built, so its diagnostic and
        // terminal state survive the request that replaced it.
        expect(settled,).toHaveLength(2,);
        expect(settled[0]?.stopReason,).toBe('error',);
        expect(settled[0]?.diagnostic,).toBe(RECORDED_SIZE_REFUSAL,);
        expect(settled[1]?.stopReason,).toBe(SUCCESSFUL_ANSWER.stopReason,);
        expect(settled[1]?.diagnostic,).toBeUndefined();
      },
    },),
  ],
},);
