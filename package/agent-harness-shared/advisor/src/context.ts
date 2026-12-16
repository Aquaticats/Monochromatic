/**
 Builds serialized conversation context for Advisor calls.
 
 @module
 */

import type {
  Api,
  AssistantMessage,
  Model,
} from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { maximumTextCharactersForTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import {
  ADVISOR_MESSAGE_TYPE,
  ADVISOR_TOOL_NAME,
  CONTEXT_TRUNCATION_MARKER,
} from './constants.ts';
import { AdvisorOutputCapacityError, } from './context-capacity-error.ts';
import {
  latestUserPromptExcerpt,
  NO_USER_PROMPT,
} from './context-user.ts';
import { buildAdvisorUserMessageText, } from './advisor-request.ts';
import type {
  AdvisorAgentMessage,
  AdvisorSessionEntry,
  AdvisorTranscriptSerialization,
} from './ports.ts';
import type {
  AdvisorConfig,
  AdvisorContext,
  AdvisorReadonlyModel,
} from './types.ts';

//region Public API

/**
 Sentinel returned by {@link entryToMessage} / {@link filterMessage} when a session
 entry contributes no message to Advisor context (filtered Advisor artifact,
 current tool call, or empty content). A `unique symbol`; callers narrow with
 `=== MESSAGE_EXCLUDED`.
 */
const MESSAGE_EXCLUDED: unique symbol = Symbol('advisor/current message excluded from context',);

/**
 Options for building Advisor context.
 */
export type BuildAdvisorContextOptions = {
  /**
   Session branch entries from the host transcript port.
   */
  readonly branch: readonly ForeignBorrowed<AdvisorSessionEntry>[];
  /**
   Transcript serialization seam used for LLM conversion and token estimates.
   */
  readonly transcript: AdvisorTranscriptSerialization;
  /**
   Runtime Advisor configuration.
   */
  readonly config: AdvisorConfig;
  /**
   Advisor-model system prompt used for token estimate.
   */
  readonly advisorSystemPrompt: string;
  /**
   Focused question supplied by the primary agent.
   */
  readonly question?: string;
  /**
   Effective serialized-context character budget.
   */
  readonly maxContextChars?: number;
  /**
   Current tool call id to omit from serialized context.
   */
  readonly toolCallId?: string;
};

/**
 Options for deriving context budget from selected Advisor model.
 */
export type MaxContextCharsForAdvisorModelOptions = {
  /**
   Transcript serialization seam used for token reserve estimates.
   */
  readonly transcript: AdvisorTranscriptSerialization;
  /**
   Runtime Advisor configuration.
   */
  readonly config: AdvisorConfig;
  /**
   Selected Advisor model.
   */
  readonly model: AdvisorReadonlyModel;
  /**
   Advisor-model system prompt used for token reserve estimate.
   */
  readonly advisorSystemPrompt: string;
  /**
   Focused question supplied by the primary agent.
   */
  readonly question?: string;
};

/**
 Build deterministic serialized context for an Advisor call.
 
 @param options - branch, config, and current tool call metadata
 
 @returns serialized context and metadata
 
 @example
 ```typescript
 const context = buildAdvisorContext({ branch, config, advisorSystemPrompt });
 ```
 */
export function buildAdvisorContext(
  options: BuildAdvisorContextOptions,
): AdvisorContext {
  /**
   Agent messages included in the secondary Advisor request.
   */
  const messages: ForeignBorrowed<AdvisorAgentMessage>[] = [];
  for (const entry of options.branch) {
    /**
     Advisor-visible message converted from current session entry.
     */
    const message = entryToMessage({
      entry,
      includePriorAdvisorResults: options.config
        .includePriorAdvisorResults,
      ...(options.toolCallId
        === undefined
        ? {}
        : { currentToolCallId: options.toolCallId, }),
    },);
    if (message !== MESSAGE_EXCLUDED)
      messages[messages.length] = message;
  }

  /**
   LLM messages converted from included session messages.
   */
  const llmMessages = options
    .transcript
    .convertToLlm(messages,);
  /**
   Serialized conversation produced by the host transcript seam.
   */
  const serialized = options
    .transcript
    .serializeConversation(llmMessages,);
  /**
   Effective truncation budget supplied by model-aware caller or config cap.
   */
  const maxContextChars = options.maxContextChars
    ?? options
      .config
      .maxContextChars
    ?? Number
      .MAX_SAFE_INTEGER;
  /**
   Truncated serialized conversation and metadata.
   */
  const truncation = truncateContext({
    text: serialized,
    maxChars: maxContextChars,
  },);
  /**
   User-message text sent to Advisor after context truncation.
   */
  const advisorUserMessageText = buildAdvisorUserMessageText({
    contextText: truncation.text,
    ...(options.question === undefined ? {} : { question: options.question, }),
  },);
  /**
   Estimated request input tokens.
   */
  const estimatedInputTokens = options
    .transcript
    .estimateInputTokens({
      systemPrompt: options.advisorSystemPrompt,
      contextText: advisorUserMessageText,
    },);

  /**
   Latest user prompt excerpt, omitted when no user prompt exists.
   */
  const latestExcerpt = latestUserPromptExcerpt(options.branch,);

  return {
    text: truncation.text,
    serializedText: serialized,
    maxContextChars,
    originalChars: serialized.length,
    finalChars: truncation.text
      .length,
    truncated: truncation.truncated,
    includedMessageCount: messages.length,
    estimatedInputTokens,
    ...(latestExcerpt === NO_USER_PROMPT ? {} : { latestUserPromptExcerpt: latestExcerpt, }),
  };
}

/**
 Derive serialized-context character budget for selected Advisor model.

 The output reserve is the model record's own published output cap, and the
 room for the conversation is the model's window less that reserve less the
 host estimator's count of the framing this core itself puts around the
 conversation. Neither figure is typed here, and nothing is reserved for the
 provider's own share: a provider that refuses a request for its size is
 answered by shortening the evidence and asking again, which `evidence-size-retry.ts` does.

 @param options - config, selected model, and system prompt

 @returns effective context character budget after output and framing reserves

 @throws {@link AdvisorOutputCapacityError} when the record publishes no usable cap, the host hands in no usable estimate, or its cap leaves no room

 @example
 ```typescript
 maxContextCharsForAdvisorModel({ config, model, advisorSystemPrompt });
 ```
 */
export function maxContextCharsForAdvisorModel(
  options: MaxContextCharsForAdvisorModelOptions,
): number {
  /**
   Candidate identity named in capacity diagnostics.
   */
  const modelSlug = `${options.model
    .provider}/${options.model
      .id}`;
  /**
   Output tokens reserved for the review's answer, read from the model record.
   */
  const outputReserveTokens = options.model
    .maxTokens;
  if ((!Number.isFinite(outputReserveTokens,))
    || (outputReserveTokens
      < 1)) {
    throw new AdvisorOutputCapacityError(`${modelSlug}: model record publishes no usable output cap`,);
  }
  /**
   Non-context user-message text reserved before serialized conversation content.
   */
  const reservedUserMessageText = buildAdvisorUserMessageText({
    contextText: '',
    ...(options.question === undefined ? {} : { question: options.question, }),
  },);
  /**
   Whether the host handed in the estimator every size here is read from.
   */
  const hasHostEstimate = (typeof options.transcript
    .estimateInputTokens)
    === 'function';
  if (!hasHostEstimate) {
    throw new AdvisorOutputCapacityError(
      `${modelSlug}: the host transcript seam hands in no token estimate, so this request cannot be sized`,
    );
  }
  /**
   Host estimator's count of the request's framing, which is the request with no evidence.
   */
  const framingTokens = options
    .transcript
    .estimateInputTokens({
      systemPrompt: options.advisorSystemPrompt,
      contextText: reservedUserMessageText,
    },);
  if ((!Number.isFinite(framingTokens,))
    || (framingTokens
      < 0)) {
    throw new AdvisorOutputCapacityError(
      `${modelSlug}: the host transcript seam estimated the request framing at ${String(framingTokens,)}, which cannot size a review`,
    );
  }
  /**
   Input tokens left for serialized conversation content.
   */
  const availableContextTokens = options.model
    .contextWindow
    - outputReserveTokens
    - framingTokens;
  if (availableContextTokens
    < 1) {
    throw new AdvisorOutputCapacityError(
      `${modelSlug}: a ${String(options.model
        .contextWindow,)}-token window leaves no room beside its ${String(outputReserveTokens,)}-token output cap and ${String(framingTokens,)} tokens of request framing`,
    );
  }
  /**
   Model-derived serialized conversation character budget read from the host estimator.
   */
  const modelContextChars = maximumTextCharactersForTokens({
    estimateTokens: function estimateContextText(
      contextText: string,
    ): number {
      return options
        .transcript
        .estimateInputTokens({
          systemPrompt: '',
          contextText,
        },);
    },
    tokens: availableContextTokens,
  },);

  return Math.min(
    options.config
      .maxContextChars
      ?? modelContextChars,
    modelContextChars,
  );
}

/**
 Truncate context with stable head and tail preservation.

 When the budget cannot hold the omission marker, returns empty text so the
 budget still holds; unmarked partial context would read as complete evidence.

 @param text - text to truncate
 
 @param maxChars - maximum character budget
 
 @returns possibly truncated text and flag
 
 @example
 ```typescript
 truncateContext({ text: 'abcdef', maxChars: 5 });
 ```
 */
export function truncateContext(
  {
    text,
    maxChars,
  }: {
    readonly text: string;
    readonly maxChars: number;
  },
): {
  readonly text: string;
  readonly truncated: boolean;
} {
  /**
   Non-negative character budget that no result may exceed.
   */
  const budgetChars = Math.max(
    0,
    maxChars,
  );
  if (text.length
    <= budgetChars) {
    return {
      text,
      truncated: false,
    };
  }
  if (budgetChars
    < CONTEXT_TRUNCATION_MARKER.length) {
    return {
      text: '',
      truncated: true,
    };
  }

  /**
   Character budget left after the omission marker.
   */
  const remainingChars = budgetChars
    - CONTEXT_TRUNCATION_MARKER
      .length;
  /**
   Head segment length.
   */
  const headChars = Math.ceil(remainingChars / 2,);
  /**
   Tail segment length.
   */
  const tailChars = remainingChars - headChars;

  /**
   Tail text, empty when no tail budget remains.
   */
  const tailText = tailChars === 0 ? '' : text.slice(-tailChars,);

  return {
    text: `${
      text.slice(
        0,
        headChars,
      )
    }${CONTEXT_TRUNCATION_MARKER}${tailText}`,
    truncated: true,
  };
}

//endregion Public API

//region Entry conversion

/**
 Convert one session entry to an Advisor-visible agent message.
 
 @param entry - session entry to convert
 
 @param includePriorAdvisorResults - whether prior Advisor results should remain visible
 
 @param currentToolCallId - current Advisor tool call id to omit
 
 @returns Advisor-visible agent message, if entry should be included
 */
function entryToMessage(
  {
    entry,
    includePriorAdvisorResults,
    currentToolCallId,
  }: {
    readonly entry: ForeignBorrowed<AdvisorSessionEntry>;
    readonly includePriorAdvisorResults: boolean;
    readonly currentToolCallId?: string;
  },
): ForeignBorrowed<AdvisorAgentMessage> | typeof MESSAGE_EXCLUDED {
  if (entry.type
    === 'message') {
    return filterMessage({
      message: entry.message,
      includePriorAdvisorResults,
      ...(currentToolCallId === undefined ? {} : { currentToolCallId, }),
    },);
  }

  if (entry.type
    === 'compaction') {
    return {
      role: 'compactionSummary',
      summary: entry.summary,
      tokensBefore: entry.tokensBefore,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  if (entry.type
    === 'branch_summary') {
    return {
      role: 'branchSummary',
      summary: entry.summary,
      fromId: entry.fromId,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  if (entry.type
    === 'custom_message') {
    if ((!includePriorAdvisorResults) && (entry.customType
      === ADVISOR_MESSAGE_TYPE))
      return MESSAGE_EXCLUDED;
    return {
      role: 'custom',
      customType: entry.customType,
      content: entry.content,
      display: entry.display,
      details: entry.details,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  return MESSAGE_EXCLUDED;
}

/**
 Filter current or prior Advisor artifacts from one message when needed.
 
 @param message - agent message to filter
 
 @param includePriorAdvisorResults - whether prior Advisor results should remain visible
 
 @param currentToolCallId - current Advisor tool call id to omit
 
 @returns filtered message, if message should be included
 */
function filterMessage(
  {
    message,
    includePriorAdvisorResults,
    currentToolCallId,
  }: ForeignBorrowed<Readonly<{
    message: AdvisorAgentMessage;
    includePriorAdvisorResults: boolean;
    currentToolCallId?: string;
  }>>,
): ForeignBorrowed<AdvisorAgentMessage> | typeof MESSAGE_EXCLUDED {
  if (message.role
    === 'toolResult') {
    if ((currentToolCallId !== undefined) && (message.toolCallId
      === currentToolCallId))
      return MESSAGE_EXCLUDED;
    if ((!includePriorAdvisorResults) && (message.toolName
      === ADVISOR_TOOL_NAME))
      return MESSAGE_EXCLUDED;
    return message;
  }

  if (message.role
    !== 'assistant')
    return message;

  /**
   Assistant content with current Advisor placeholder tool call omitted.
   */
  const content: (typeof message.content)[number][] = [];
  for (const block of message.content) {
    /**
     Whether current block is active Advisor placeholder omitted from context.
     */
    const isCurrentAdvisorCall = (block.type
      === 'toolCall')
      && (block.name
        === ADVISOR_TOOL_NAME)
      && (block.id
        === currentToolCallId);
    if (!isCurrentAdvisorCall)
      content[content.length] = block;
  }
  if (content.length
    === 0)
    return MESSAGE_EXCLUDED;
  return {
    ...message,
    content,
  };
}

//endregion Entry conversion
