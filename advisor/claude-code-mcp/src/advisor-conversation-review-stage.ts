/**
 The conversation read, serialization and reviewer stages of one advisor call
 after the session file was located.

 @module
 */

import {
  fitWholeMessages,
  WHOLE_MESSAGES_CANNOT_BE_SHORTER,
} from '@monochromatic-dev/advisor-evidence-size/ts';
import {
  readConversationContext,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type {
  AdvisorCallRecord,
  RunAdvisorCallOptions,
} from './advisor-call-types.ts';
import {
  refusalRecord,
  totalItemChars,
} from './advisor-call-stage-results.ts';
import { formatAdvisorAnswer, } from './advisor-answer-text.ts';
import {
  fallbackReasonOf,
  NO_FALLBACK_REASON,
} from './advisor-ledger-record.ts';
import { inputTooLargeRefusalText, } from './advisor-refusal-text.ts';
import { reviewWithFitting, } from './advisor-review-with-fitting.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';
import type { FoundCallingConversation, } from './calling-conversation-types.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import type { ReviewerAttempt, } from './reviewer-types.ts';
import { serializeConversation, } from './serialized-conversation.ts';
import { joinSerializedConversation, } from './serialized-conversation-join.ts';
import { callingConversationLabel, } from './subagent-conversation.ts';

//region Public API

/**
 Run the conversation read, serialization and review stages after the finder
 located the session file.

 @param found - located transcript file, end record and how it was traced

 @param options - call inputs carrying question, signal, effort, executable and environment

 @param projectFolder - caller project folder the reviewer runs in

 @param settings - validated settings carrying the ordered model list

 @param attempts - array collecting every reviewer attempt for the ledger

 @param measured - mutable holder receiving the full serialized byte size

 @returns answer record or a refusal, with the full serialized size measured

 @throws Error when the uncut conversation cannot be fitted into its own length

 @example
 ```ts
 await reviewFoundConversation({ found, options, projectFolder, settings, attempts, measured });
 ```
 */
export async function reviewFoundConversation(
  {
    found,
    options,
    projectFolder,
    settings,
    attempts,
    measured,
  }: {
    readonly found: FoundCallingConversation;
    readonly options: RunAdvisorCallOptions;
    readonly projectFolder: string;
    readonly settings: AdvisorSettings;
    readonly attempts: ReviewerAttempt[];
    readonly measured: { serializedTextBytes: number; };
  },
): Promise<AdvisorCallRecord> {
  /**
   Logger tagged for the read and review stages.
   */
  const l = tagged({
    tag: reviewFoundConversation.name,
    l: diagnosticLogger,
  },);
  l.debug(`reading calling conversation from ${found.transcriptPath}`,);
  /**
   What the worker's conversation holds at the located end record.
   */
  const conversation = await readConversationContext({
    transcriptPath: found.transcriptPath,
    ...(found.endRecordUuid === undefined ? {} : { endRecordUuid: found.endRecordUuid, }),
  },);
  /**
   Serialized conversation parts with the optional focus question framed.
   */
  const serialized = serializeConversation({
    conversation,
    ...(options.question === undefined ? {} : { question: options.question, }),
  },);
  /**
   Uncut fit holding every serialized item.
   */
  const initialFit = fitWholeMessages({
    items: serialized.items,
    maxChars: totalItemChars(serialized.items,),
  },);
  if (initialFit === WHOLE_MESSAGES_CANNOT_BE_SHORTER) {
    throw new Error('advisor call: the uncut conversation could not be fitted into its own length',);
  }
  /**
   Full uncut serialized text whose byte size the ledger records.
   */
  const fullText = joinSerializedConversation({
    serialized,
    fit: initialFit,
  },);
  measured.serializedTextBytes = Buffer.byteLength(
    fullText,
    'utf8',
  );
  /**
   Reviewer outcome after every size retry.
   */
  const reviewOutcome = await reviewWithFitting({
    serialized,
    initialFit,
    models: settings.reviewerModels,
    projectFolder,
    signal: options.signal,
    deadlineAtMs: Date.now() + options.deadlineMs,
    attempts,
    ...(options.executable === undefined ? {} : { executable: options.executable, }),
    environment: options.environment,
    ...(options.effort === undefined ? {} : { effort: options.effort, }),
  },);
  if (reviewOutcome.kind === 'too-large') {
    l.warn(`refused call: conversation too large after whole-message cuts: ${reviewOutcome.reason}`,);
    return refusalRecord({
      outcome: 'input-too-large',
      text: inputTooLargeRefusalText(reviewOutcome.reason,),
      serializedTextBytes: measured.serializedTextBytes,
      attempts: [...attempts,],
    },);
  }
  /**
   Answering reviewer result and the fit that was sent.
   */
  const {
    result,
    fit,
  } = reviewOutcome;
  /**
   Why earlier models did not answer, when any failed.
   */
  const fallbackReason = fallbackReasonOf(result.fallbacks,);
  l.debug(`advisor call answered by ${result.model}`,);
  return {
    outcome: 'answered',
    text: formatAdvisorAnswer({
      answer: result.answer,
      model: result.model,
      requestedModel: result.requestedModel,
      fallbacks: result.fallbacks,
      fit,
      skipped: conversation.skipped,
      conversation: callingConversationLabel({ found, },),
    },),
    isError: false,
    model: result.model,
    ...(fallbackReason === NO_FALLBACK_REASON ? {} : { fallbackReason, }),
    serializedTextBytes: measured.serializedTextBytes,
    attempts: [...attempts,],
  };
}

//endregion Public API
