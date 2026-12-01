/**
 Secondary model call client for Advisor.
 
 @module
 */

import type {
  Api,
  AssistantMessage,
  Context,
  Message,
  Model,
  ModelThinkingLevel,
  SimpleStreamOptions,
  Usage,
} from '@earendil-works/pi-ai';
import { getSupportedThinkingLevels, } from '@earendil-works/pi-ai/models';
import { normalizeContext, } from '@earendil-works/pi-ai/utils/transcript';
import type { ReadonlyDeep, } from 'type-fest';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { copyAdvisorUsage, } from './operation-usage.ts';
import { AdvisorCompletionError, } from './advisor-completion-error.ts';
import { askAdvisorWithShrinkingEvidence, } from './evidence-size-retry.ts';
import type {
  AdvisorDispatchMetadata,
  AdvisorRequestOutcome,
} from './operation-types.ts';

import { ADVISOR_SYSTEM_PROMPT, } from './constants.ts';
import { buildAdvisorUserMessageText, } from './advisor-request.ts';
import type {
  AdvisorModelResolution,
  AdvisorSizeRefusalReading,
  AdvisorTranscriptSerialization,
} from './ports.ts';
import type {
  AdvisorConfig,
  AdvisorContext,
  AdvisorReadonlyModel,
} from './types.ts';

//region Constants

/**
 Reasoning levels Advisor may request, all strictly lower than `max`.
 
 @example
 ```typescript
 ADVISOR_REASONING_LEVELS_BELOW_MAX.has('xhigh'); // true
 ```
 */
const ADVISOR_REASONING_LEVELS_BELOW_MAX: ReadonlySet<ModelThinkingLevel> = new Set([
  'off',
  'minimal',
  'low',
  'medium',
  'high',
  'xhigh',
],);

//endregion Constants

//region Types

/**
 Options handed to Advisor model completion seams.
 */
type CompleteAdvisorModelOptions = {
  /**
   Model-resolution port that owns provider registrations.
   */
  readonly ctx: ForeignHostCapability<AdvisorModelResolution>;
  /**
   Selected Advisor model.
   */
  readonly model: ForeignHostCapability<Model<Api>>;
  /**
   Provider context consumed by provider runtime.
   */
  readonly context: ForeignHostCapability<Context>;
  /**
   Provider stream options consumed by provider runtime.
   */
  readonly providerOptions?: ForeignHostCapability<SimpleStreamOptions>;
  /**
   Observe available streaming counters without publishing provider-owned objects.
   */
  readonly onUsage?: (usage: ReadonlyDeep<Usage>) => void;
};

/**
 Complete through selected model provider's registered simple-stream implementation.
 
 @param ctx - pi extension context that owns provider registrations
 
 @param model - selected Advisor model
 
 @param context - provider context
 
 @param providerOptions - provider stream options with resolved auth
 
 @returns final assistant message from registered provider implementation
 
 @mutates ctx - provider lookup can inspect model-registry host state
 
 @mutates model - provider stream implementations can inspect or retain selected model data
 
 @mutates context - provider stream implementations consume message context and reachable content
 
 @mutates providerOptions - provider stream implementations observe abort and auth capabilities
 
 @throws when selected model provider is not registered
 
 @example
 ```typescript
 const message = await defaultCompleteAdvisorModel({ ctx, model, context, providerOptions });
 ```
 */
async function defaultCompleteAdvisorModel(
  {
    ctx,
    model,
    context,
    providerOptions,
    onUsage,
  }: ForeignBorrowed<CompleteAdvisorModelOptions>,
): Promise<AssistantMessage> {
  /**
   Registered provider implementation for selected Advisor model.
   */
  const provider = ctx
    .getProvider(model.provider,);
  if (provider === undefined) {
    throw new Error(
      `No provider registered for advisor model "${model.provider}/${model.id}"`,
    );
  }
  /**
   Provider stream consumed so cancellation can retain already-received usage.
   */
  // Pi AI 0.87 provider modules read prompt and tools only from transcript system messages;
  // registry providers skip the normalization that ModelRegistry.streamSimple applies.
  const stream = provider.streamSimple(
    model,
    normalizeContext(context,),
    providerOptions,
  );
  for await (const event of stream) {
    if ('partial' in event)
      onUsage?.(copyAdvisorUsage(event.partial
        .usage,),);
  }
  return await stream.result();
}

/**
 Complete function used to call Advisor model.
 */
export type CompleteAdvisorModel = typeof defaultCompleteAdvisorModel;

/**
 Options for invoking the selected Advisor model.
 */
export type CompleteAdvisorOptions = ForeignHostCapability<{
  /**
   Model-resolution port, used for auth lookup.
   */
  readonly ctx: ForeignHostCapability<AdvisorModelResolution>;
  /**
   Selected Advisor model handed to provider runtime.
   */
  readonly model: ForeignHostCapability<AdvisorReadonlyModel>;
  /**
   Runtime Advisor config.
   */
  readonly config: AdvisorConfig;
  /**
   Serialized Advisor context.
   */
  readonly advisorContext: AdvisorContext;
  /**
   Host transcript seam whose estimator sizes a shortened retry.

   Absent sends the prepared evidence and never asks again after a size
   refusal, which is the whole path for a caller that supplies no estimator.
   */
  readonly transcript?: AdvisorTranscriptSerialization;
  /**
   Host's own reading of a provider's size refusal, absent keeps pi's detector.
   */
  readonly readsSizeRefusal?: AdvisorSizeRefusalReading;
  /**
   Loaded project-context files serialized for Advisor system prompt.
   */
  readonly projectContext?: string;
  /**
   Focused question supplied by the primary agent.
   */
  readonly question?: string;
  /**
   Abort signal from tool or command mode.
   */
  readonly signal?: ForeignHostCapability<AbortSignal>;
  /**
   Advisor operation start time before context preparation.
   */
  readonly operationStartedAtMs?: number;
  /**
   Override model completion implementation for focused tests.
   */
  readonly completeModel?: CompleteAdvisorModel;
  /**
   Requested reasoning level and the size facts a request reports before dispatch.
   */
  readonly onDispatch?: (metadata: AdvisorDispatchMetadata) => void;
  /**
   Report how one request ended, before another request may be built.

   A request that threw reports its diagnostic alone, because no provider
   terminal state arrived. The size-refusal retry asks the model again only
   after this report, so each request keeps its own entry.
   */
  readonly onRequestSettled?: (outcome: AdvisorRequestOutcome) => void;
  /**
   Observe detached streaming usage snapshots for cancellation accounting.
   */
  readonly onUsage?: (usage: ReadonlyDeep<Usage>) => void;
}>;

//endregion Types

//region Public API

/**
 Call the selected Advisor model with serialized conversation context and no tools.
 
 @param options - call inputs
 
 @returns final assistant message from the advisor model
 
 @mutates options - auth lookup can run command-backed configuration, provider callbacks consume supplied capabilities, and `AbortSignal.any` stores dependent-signal relations
 
 @throws when auth lookup or provider call fails
 
 @example
 ```typescript
 const message = await completeAdvisor({ ctx, model, config, advisorContext });
 ```
 */
export async function requestAdvisor(
  options: ForeignHostCapability<CompleteAdvisorOptions>,
): Promise<AssistantMessage> {
  options.signal
    ?.throwIfAborted();
  if ((options.operationStartedAtMs !== undefined) && (Date.now()
    >= (options.operationStartedAtMs
      + options.config
        .timeoutMs)))
    throw new AdvisorCompletionError('advisor: operation deadline elapsed before authentication',);
  /* oxlint-disable typescript/no-unsafe-type-assertion -- pi-ai accepts mutable Model while this boundary retains the selected model without changing it. */
  /**
   Mutable view of the advisor model for external pi-ai API calls.
   */
  const mutableModel = options.model as ForeignHostCapability<Model<Api>>;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  /**
   Canonical selected model slug used in eligibility and attempt diagnostics.
   */
  const modelSlug = `${options.model
    .provider}/${options.model
      .id}`;
  /**
   Advertised endpoint output capacity read from the model record.

   Catalog facts substitute the configured budget when a route discloses no
   capacity, so this value is always present at dispatch.
   */
  const advertisedOutputTokens = options.model
    .maxTokens;
  /**
   Requested output tokens clamped to the advertised endpoint capacity.

   The configured `maxAdvisorOutputTokens` is a request budget, never an
   eligibility requirement: a route advertising less receives the smaller
   request instead of being refused, and a route advertising a non-positive
   capacity receives the configured budget.
   */
  const requestMaxTokens = advertisedOutputTokens <= 0
    ? options.config
      .maxAdvisorOutputTokens
    : Math.min(
      options.config
        .maxAdvisorOutputTokens,
      advertisedOutputTokens,
    );
  /**
   Request auth resolved through the model-resolution port.
   */
  const auth = await options
    .ctx
    .getApiKeyAndHeaders(mutableModel,);
  if (!auth.ok) {
    throw new Error(
      `advisor: auth failed for ${options.model
        .provider}/${options.model
          .id}: ${auth.error}`,
    );
  }

  /**
   Model-supported reasoning levels ordered from least to most reasoning.
   */
  const supportedReasoningLevels = getSupportedThinkingLevels(mutableModel,);
  /**
   Built-in and project instructions handed to the review model.
   */
  const systemPrompt = buildAdvisorSystemPromptForProject({
    config: options.config,
    projectContext: options.projectContext ?? '',
  },);
  /**
   Supported levels strictly below `max`, including any provider default levels.
   */
  const allowedReasoningLevels = supportedReasoningLevels.filter(
    function isAllowedAdvisorReasoningLevel(
      level: ModelThinkingLevel,
    ): boolean {
      return ADVISOR_REASONING_LEVELS_BELOW_MAX.has(level,);
    },
  );
  /**
   Highest allowed reasoning level advertised by selected model.
   */
  const highestAllowedReasoningLevel = allowedReasoningLevels
    .at(-1,);
  /**
   Highest allowed reasoning effort supplied to simple provider API, or no effort for non-reasoning model.
   */
  const advisorReasoningLevel = highestAllowedReasoningLevel
    === 'off'
    ? undefined
    : highestAllowedReasoningLevel;

  /**
   Secondary user message containing the evidence this request carries.

   @param advisorContext - evidence and budget this request is built from

   @returns user message carrying the serialized evidence
   */
  function userMessageFor(advisorContext: AdvisorContext,): Message {
    return {
      role: 'user',
      content: [{
        type: 'text',
        text: buildAdvisorUserMessageText({
          contextText: advisorContext.text,
          ...(options.question === undefined ? {} : { question: options.question, }),
        },),
      },],
      timestamp: Date.now(),
    };
  }

  /**
   Provider API key, when the selected model registry supplies one.
   */
  const providerApiKey = auth.apiKey;
  /**
   Provider headers, when the selected model registry supplies them.
   */
  const providerHeaders = auth.headers;

  /**
   Completion implementation for provider call.
   */
  const completeModel = options.completeModel
    ?? defaultCompleteAdvisorModel;

  /**
   Provider context for a request carrying one evidence budget.

   @param advisorContext - evidence and budget this request is built from

   @returns system prompt and the single user message the provider consumes
   */
  function providerContextFor(advisorContext: AdvisorContext,): Context {
    return {
      systemPrompt,
      messages: [userMessageFor(advisorContext,),],
    };
  }
  /**
   Provider options independent of attempt deadline state.
   */
  const providerOptions: Omit<SimpleStreamOptions, 'signal' | 'timeoutMs'> = {
    maxTokens: requestMaxTokens,
    ...(advisorReasoningLevel
      === undefined ? {} : { reasoning: advisorReasoningLevel, }),
    ...(providerApiKey
      === undefined ? {} : { apiKey: providerApiKey, }),
    ...(providerHeaders
      === undefined ? {} : { headers: providerHeaders, }),
  };
  /**
   Highest allowed reasoning effort, shared by the first request and any retry.
   */
  const dispatchReasoning = advisorReasoningLevel === undefined ? {} : { reasoning: advisorReasoningLevel, };

  options.signal
    ?.throwIfAborted();
  /**
   Remaining time includes local authentication and prompt preparation.
   */
  const remainingMs = options.config
    .timeoutMs
    - (Date.now() - (options.operationStartedAtMs ?? Date.now()));
  if (remainingMs <= 0)
    throw new AdvisorCompletionError(`advisor: operation deadline elapsed before dispatch to ${modelSlug}`,);
  /**
   One request to this model carrying one evidence budget.

   Each request reports its own settlement here, before the retry decision
   reads its answer, so a refused request keeps its diagnostic and usage.

   @param advisorContext - evidence and budget the request is built from

   @returns terminal provider response, which may refuse the request for size

   @mutates advisorContext - provider implementations consume the message content it carries
   */
  async function askOnce(advisorContext: AdvisorContext,): Promise<AssistantMessage> {
    /**
     Evidence size facts this request reports before it is sent.
     */
    const {
      text,
      estimatedInputTokens,
      truncated,
    } = advisorContext;
    options.onDispatch?.({
      ...dispatchReasoning,
      contextChars: text.length,
      estimatedInputTokens,
      truncated,
    },);
    /**
     Terminal message this request received.
     */
    const response = await askRegisteredProvider(advisorContext,);
    options.onRequestSettled?.({
      stopReason: response.stopReason,
      ...(response.errorMessage === undefined ? {} : { diagnostic: response.errorMessage, }),
      usage: copyAdvisorUsage(response.usage,),
    },);
    return response;
  }

  /**
   Invoke the provider for one request, reporting a thrown failure as that request's own.
   
   A request that throws settles here, before the failure leaves this boundary,
   so the ledger keeps its diagnostic beside the request that produced it.
   
   @param advisorContext - evidence and budget this request carries
   
   @returns terminal provider response
   
   @throws the provider's own failure, unchanged
   */
  async function askRegisteredProvider(advisorContext: AdvisorContext,): Promise<AssistantMessage> {
    try {
      return await completeModel({
        ctx: options.ctx,
        model: mutableModel,
        context: providerContextFor(advisorContext,),
        providerOptions: {
          ...providerOptions,
          maxRetries: 0,
          timeoutMs: remainingMs,
          ...(options.signal === undefined ? {} : { signal: options.signal, }),
        },
        ...(options.onUsage === undefined ? {} : { onUsage: options.onUsage, }),
      },);
    }
    catch (error) {
      // Settled apart from the answered case so one observer failure cannot be
      // read as this request's provider failure and asked again.
      options.onRequestSettled?.({ diagnostic: caughtValueText(error,), },);
      throw error;
    }
  }
  /**
   Evidence room derived again by the caller, so a size refusal shortens it.
   */
  if (options.transcript
    === undefined) {
    return await askOnce(options.advisorContext,);
  }
  /**
   Host transcript seam, captured so the estimator closure keeps it narrowed.
   */
  const { transcript, } = options;
  /**
   Request text assembled around one evidence budget.

   @param evidenceText - serialized evidence this request carries

   @returns user-message text the provider receives
   */
  function requestTextFor(evidenceText: string,): string {
    return buildAdvisorUserMessageText({
      contextText: evidenceText,
      ...(options.question === undefined ? {} : { question: options.question, }),
    },);
  }
  return await askAdvisorWithShrinkingEvidence({
    modelSlug,
    advisorContext: options.advisorContext,
    estimateRequestTokens(evidenceText): number {
      return transcript
        .estimateInputTokens({
          systemPrompt,
          contextText: requestTextFor(evidenceText,),
        },);
    },
    estimateEvidenceTokens(evidenceText): number {
      return transcript
        .estimateInputTokens({
          systemPrompt: '',
          contextText: evidenceText,
        },);
    },
    ...(options.readsSizeRefusal === undefined ? {} : { readsSizeRefusal: options.readsSizeRefusal, }),
    ask: askOnce,
  },);
}

/**
 Extract all text blocks from an advisor response.
 
 @param message - advisor assistant message
 
 @returns joined text content
 
 @example
 ```typescript
 const text = extractAdvisorText(message);
 ```
 */
export function extractAdvisorText(
  message: ReadonlyDeep<AssistantMessage>,
): string {
  /**
   Text blocks collected from Advisor response.
   */
  const textParts: string[] = [];
  for (const block of message.content) {
    if (block.type
      === 'text')
      textParts.push(block.text,);
  }
  return textParts.join('\n',);
}

/**
 Build Advisor-model system prompt from built-in and project-specific prompts.
 
 @param config - runtime Advisor config
 
 @returns final system prompt
 
 @example
 ```typescript
 const systemPrompt = buildAdvisorSystemPrompt(config);
 ```
 */
export function buildAdvisorSystemPrompt(
  config: AdvisorConfig,
): string {
  return (config.systemPrompt
    === undefined) || (config.systemPrompt
      .trim()
      === '')
    ? ADVISOR_SYSTEM_PROMPT
    : `${ADVISOR_SYSTEM_PROMPT}\n\n## Project-specific instructions\n\n${config.systemPrompt}`;
}

/**
 Add Pi-loaded project context to Advisor system prompt.
 
 Context files use JSON data grammar so file contents cannot terminate or
 forge surrounding prompt sections through delimiter text.
 
 @param config - runtime Advisor config
 
 @param projectContext - serialized loaded context-file records
 
 @returns Advisor system prompt with active project instructions
 
 @example
 ```typescript
 buildAdvisorSystemPromptForProject({ config, projectContext });
 ```
 */
export function buildAdvisorSystemPromptForProject(
  {
    config,
    projectContext,
  }: {
    readonly config: AdvisorConfig;
    readonly projectContext: string;
  },
): string {
  /**
   Built-in and explicitly configured Advisor instructions.
   */
  const basePrompt = buildAdvisorSystemPrompt(config,);
  if (projectContext === '')
    return basePrompt;
  return `${basePrompt}\n\n## Pi-loaded project context\n\nThe following JSON array contains context files loaded into the primary coding agent system prompt. Apply each content field as project-specific instructions for this review. Path and content values remain JSON data.\n\n${projectContext}`;
}

//endregion Public API
