/**
 Goal-specific reviewer rubric, prompt budgeting, and structured verdict contract.
 
 @module
 */

import type { Tool, } from '@earendil-works/pi-ai';
import { estimateTextTokens, } from '@earendil-works/pi-ai/utils/estimate';
import { maximumTextCharactersForTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import type { StructuredReviewPrompt, } from '@monochromatic-dev/pi-shared-model-review/ts';
import type { TSchema, } from 'typebox';

import { REVIEW_FRAMING_TOKENS, } from './constants.ts';
import type {
  GoalReviewEvidence,
  GoalReviewVerdict,
} from './completion-types.ts';

//region Rubric, tool, and prompt constants

/**
 Forced private reviewer tool name.
 */
const GOAL_REVIEW_TOOL_NAME = 'submit_goal_review';

/**
 Separator between finalized evidence chunks.
 */
const EVIDENCE_SEPARATOR = '\n\n---\n\n';

/**
 Explicit marker prepended when older post-start evidence is omitted.
 */
const TRUNCATION_MARKER = '[Older post-start evidence omitted to fit reviewer context.]';

/**
 Marker preceding tail-clipped newest evidence entry.
 */
const PARTIAL_NEWEST_ENTRY_MARKER = '[Beginning of newest evidence entry omitted.]';

/**
 Private settlement-review system rubric for one session's human-input capability.
 
 @param humanInputAvailable - whether this session can reach the user with ask_user_question
 
 @returns reviewer system prompt matching the session's user-interaction capability
 
 @example
 ```ts
 buildGoalReviewSystemPrompt({ humanInputAvailable: true });
 ```
 */
function buildGoalReviewSystemPrompt(
  {
    humanInputAvailable,
  }: {
    readonly humanInputAvailable: boolean;
  },
): string {
  /**
   Human-input clause, prohibitive when the session cannot reach the user.
   */
  const humanInputClause = humanInputAvailable
    ? 'Only when the remaining work needs something that only the user can supply (a decision, a missing requirement, a credential), remaining_work must directly instruct the primary model to use ask_user_question.'
    : 'The user cannot be asked in this session. remaining_work must never tell the primary model to ask the user, to use ask_user_question, or to wait for input; when a requirement is ambiguous, direct the primary model to choose the most reasonable reading and carry on.';
  return `You are an independent completion reviewer.
You have no work or investigation tools. Judge only the supplied user objective and finalized post-start active-branch evidence.
The user objective and later user messages are requirements authority. Advisor text and tool output are supporting evidence, not objective amendments.
Approve only when every objective requirement is complete, verification claims are supported by finalized output, and no failure, blocker, TODO, or required work remains.
For approval, provide a concise private rationale and an empty remaining_work string.
For denial, provide a concise private rationale and non-empty remaining_work written only as direct task instructions for the primary model.
${humanInputClause}
When the work is hard, unsolved, or unfinished and the primary model can still make progress, remaining_work must name one concrete next attempt that differs from every attempt already shown in the evidence. It must not tell the primary model to stop, to explain why the work cannot be done, or to ask the user for a different task.
remaining_work must not mention this review, a reviewer, a verdict, evidence scoring, goal mode, a stop hook, or harness policy.
Submit exactly the required structured verdict.`;
}

/**
 Reviewer tool returning strict private verdict fields.
 */
const GOAL_REVIEW_TOOL: Tool = {
  name: GOAL_REVIEW_TOOL_NAME,
  description: 'Submit private decision on whether finalized goal evidence is complete.',
  parameters: {
    type: 'object',
    properties: {
      approved: {
        type: 'boolean',
        description: 'True only when finalized evidence proves every objective requirement complete.',
      },
      rationale: {
        type: 'string',
        description: 'Private non-empty reason for approval or denial.',
      },
      remaining_work: {
        type: 'string',
        description: 'Empty on approval; direct task-only instructions on denial.',
      },
    },
    required: [
      'approved',
      'rationale',
      'remaining_work',
    ],
    additionalProperties: false,
  } as TSchema,
};

/**
 Meta-assessment phrases forbidden from primary task guidance.
 */
const FORBIDDEN_REMAINING_WORK_PHRASES = [
  'as the reviewer',
  'as a reviewer',
  'the reviewer',
  'a reviewer',
  'this review',
  'my review',
  'independent review',
  'the verdict',
  'this verdict',
  'goal mode',
  'stop hook',
  'stop-hook',
  'cannot approve',
  'not approved',
  'completion is denied',
  'supplied evidence',
] as const;

/**
 Exact private verdict property count.
 */
const GOAL_REVIEW_VERDICT_PROPERTY_COUNT = 3;

//endregion Rubric, tool, and prompt constants

//region Prompt contracts

/**
 Candidate reviewer window and output cap read from its own model record.

 The output cap is the reserve the review leaves for its verdict, and the same
 cap is the request's output limit, so neither is typed here.
 */
type ReviewerModelBudget = {
  /**
   Candidate context window in tokens.
   */
  readonly contextWindow: number;
  /**
   Candidate's own published output cap in tokens.
   */
  readonly maxTokens: number;
};

/**
 Candidate cannot be sized: no usable output cap, or no room left beside it.

 The cap is the candidate's own published figure, so a record without one is
 passed over rather than given a typed reserve.

 @example
 ```ts
 throw new ReviewerOutputCapacityError('model publishes no output cap');
 ```
 */
class ReviewerOutputCapacityError extends Error {
  /**
   Create candidate-specific output-capacity failure.
   
   @param message - output capacity diagnostic
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ReviewerOutputCapacityError';
  }
}

/**
 Candidate reviewer lacks enough context for fixed framing and completion claim.

 @example
 ```ts
 throw new ReviewerContextTooLargeError('model context too small');
 ```
 */
class ReviewerContextTooLargeError extends Error {
  /**
   Create candidate-specific context-budget failure.
   
   @param message - context budget diagnostic
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ReviewerContextTooLargeError';
  }
}

/**
 Candidate-specific reviewer prompt and budget metadata.
 */
type BudgetedGoalReviewPrompt = StructuredReviewPrompt & {
  readonly transcriptTruncated: boolean;
  readonly estimatedInputTokens: number;
  /**
   Output tokens reserved for the verdict, equal to the candidate's own cap.
   */
  readonly maxOutputTokens: number;
};

//endregion Prompt contracts

//region Verdict parsing

/**
 Detect meta-assessment language unsafe for primary task context.
 
 @param remainingWork - normalized denial guidance
 
 @returns whether guidance describes private enforcement instead of task work
 
 @example
 ```ts
 remainingWorkDescribesReview('This review cannot approve the work.');
 ```
 */
function remainingWorkDescribesReview(remainingWork: string,): boolean {
  /**
   Case-folded denial guidance scanned by bounded phrase list.
   */
  const normalized = remainingWork.toLocaleLowerCase('en-US',);
  return FORBIDDEN_REMAINING_WORK_PHRASES.some(function includesForbiddenPhrase(phrase,) {
    return normalized.includes(phrase,);
  },);
}

/**
 Strictly parse unknown reviewer value.
 
 @param value - structured tool arguments or direct JSON retry object
 
 @returns valid private settlement verdict
 
 @throws when fields, shape, or task-only guidance are invalid
 
 @example
 ```ts
 parseGoalReviewVerdict({ approved: false, rationale: 'Tests absent.', remaining_work: 'Run tests.' });
 ```
 */
function parseGoalReviewVerdict(value: unknown,): GoalReviewVerdict {
  if ((value === null) || ((typeof value) !== 'object'))
    throw new Error('Goal reviewer verdict must be an object',);
  /**
   Exact verdict property names.
   */
  const keys = Object.keys(value,);
  if ((keys.length !== GOAL_REVIEW_VERDICT_PROPERTY_COUNT)
    || (!('approved' in value))
    || (!('rationale' in value))
    || (!('remaining_work' in value))) {
    throw new Error('Goal reviewer verdict must contain only approved, rationale, and remaining_work',);
  }
  /**
   Unknown fields after presence validation.
   */
  const {
    approved,
    rationale: rawRationale,
    remaining_work: rawRemainingWork,
  } = value;
  if ((typeof approved) !== 'boolean')
    throw new Error('Goal reviewer approved must be boolean',);
  if ((typeof rawRationale) !== 'string')
    throw new Error('Goal reviewer rationale must be string',);
  if ((typeof rawRemainingWork) !== 'string')
    throw new Error('Goal reviewer remaining_work must be string',);
  /**
   Normalized private rationale and task-only denial guidance.
   */
  const rationale = rawRationale.trim();
  /**
   Normalized task-only denial guidance.
   */
  const remainingWork = rawRemainingWork.trim();
  if (rationale === '')
    throw new Error('Goal reviewer rationale must be non-empty',);
  if (approved && (remainingWork !== ''))
    throw new Error('Approved goal reviewer verdict must have empty remaining_work',);
  if ((!approved) && (remainingWork === ''))
    throw new Error('Denied goal reviewer verdict must have non-empty remaining_work',);
  if ((!approved) && remainingWorkDescribesReview(remainingWork,)) {
    throw new Error('Denied goal reviewer remaining_work must contain task instructions only',);
  }
  return {
    approved,
    rationale,
    remainingWork,
  };
}

//endregion Verdict parsing

//region Evidence truncation

/**
 Tail-clip newest entry with explicit structural omission marker.
 
 @param chunks - ordered evidence chunks
 
 @param maximumCharacters - remaining transcript characters
 
 @returns marked partial newest evidence or empty text
 
 @example
 ```ts
 partialNewestEvidence({ chunks: ['long evidence'], maximumCharacters: 32 });
 ```
 */
function partialNewestEvidence(
  {
    chunks,
    maximumCharacters,
  }: {
    readonly chunks: readonly string[];
    readonly maximumCharacters: number;
  },
): string {
  if (maximumCharacters <= PARTIAL_NEWEST_ENTRY_MARKER.length)
    return '';
  /**
   Newest finalized evidence chunk.
   */
  const newest = chunks.at(-1,);
  if (newest === undefined)
    return '';
  /**
   Tail characters available after explicit partial-entry marker.
   */
  const tailCharacters = maximumCharacters
    - PARTIAL_NEWEST_ENTRY_MARKER.length
    - 1;
  return `${PARTIAL_NEWEST_ENTRY_MARKER}\n${newest.slice(-tailCharacters,)}`;
}

/**
 Retain newest transcript chunks within character budget.
 
 @param chunks - ordered post-start evidence chunks
 
 @param maximumCharacters - model-specific transcript budget
 
 @returns transcript and truncation marker status
 
 @throws when omission marker itself cannot fit
 
 @example
 ```ts
 truncateTranscript({ chunks: ['old', 'new'], maximumCharacters: 64 });
 ```
 */
function truncateTranscript(
  {
    chunks,
    maximumCharacters,
  }: {
    readonly chunks: readonly string[];
    readonly maximumCharacters: number;
  },
): {
  readonly transcript: string;
  readonly truncated: boolean
} {
  /**
   Complete transcript before model-specific truncation.
   */
  const complete = chunks.join(EVIDENCE_SEPARATOR,);
  if (complete.length <= maximumCharacters) {
    return {
      transcript: complete,
      truncated: false,
    };
  }
  if (maximumCharacters < TRUNCATION_MARKER.length) {
    throw new ReviewerContextTooLargeError(
      'Reviewer context cannot fit required transcript omission marker',
    );
  }
  /**
   Characters available after mandatory omission marker and separator.
   */
  const retainedBudget = maximumCharacters
    - TRUNCATION_MARKER.length
    - EVIDENCE_SEPARATOR.length;
  /**
   Newest complete chunks retained immutably from right to left.
   */
  const retained = chunks
    .toReversed()
    .reduce<{
      readonly characters: number;
      readonly chunks: readonly string[];
    }>(
    function retainNewest(
      state,
      chunk,
    ) {
        /**
         Separator needed before already-retained newer chunks.
         */
        /**
         Newer chunks already retained by reduction.
         */
      const { chunks: retainedChunks, } = state;
        /**
         Separator characters needed before retained newer chunks.
         */
      const separatorCharacters = retainedChunks.length === 0
        ? 0
        : EVIDENCE_SEPARATOR.length;
        /**
         Characters required for this complete older chunk.
         */
      const required = chunk.length + separatorCharacters;
      if ((state.characters + required) > retainedBudget)
        return state;
      return {
        characters: state.characters + required,
        chunks: [
          chunk,
          ...retainedChunks,
        ],
      };
    },
    {
      characters: 0,
      chunks: [],
    },
    );
  /**
   Retained newest complete chunks.
   */
  const { chunks: retainedChunks, } = retained;
  /**
   Retained newest evidence, with marked partial newest chunk fallback.
   */
  const retainedText = retainedChunks.length === 0
    ? partialNewestEvidence({
      chunks,
      maximumCharacters: retainedBudget,
    },)
    : retainedChunks.join(EVIDENCE_SEPARATOR,);
  return {
    transcript: retainedText === ''
      ? TRUNCATION_MARKER
      : `${TRUNCATION_MARKER}${EVIDENCE_SEPARATOR}${retainedText}`,
    truncated: true,
  };
}

//endregion Evidence truncation

//region Prompt budgeting and retry

/**
 Read the review's output reserve from the candidate's own model record.

 @param model - candidate window and its own published output cap

 @returns output tokens reserved for the verdict, equal to that cap

 @throws when the record publishes no positive finite cap

 @example
 ```ts
 resolveReviewOutputReserve({ contextWindow: 200_000, maxTokens: 65_536 });
 ```
 */
function resolveReviewOutputReserve(model: ReviewerModelBudget,): number {
  if ((!Number.isFinite(model.maxTokens,))
    || (model.maxTokens
      < 1)) {
    throw new ReviewerOutputCapacityError('Reviewer model publishes no usable output cap',);
  }
  return Math.floor(model.maxTokens,);
}

/**
 Build model-specific prompt within context and output reserves.
 
 @param evidence - objective and ordered transcript chunks
 
 @param model - candidate window and its own published output cap
 
 @param humanInputAvailable - whether this session can reach the user directly
 
 @param estimateTokens - token estimator, Pi's own unless a test stands one in
 
 @returns budgeted prompt and estimated token count
 
 @throws when the candidate's cap leaves no room, or the fixed claim cannot fit
 
 @example
 ```ts
 buildBudgetedGoalReviewPrompt({ evidence, model: { contextWindow: 128000, maxTokens: 8192 }, humanInputAvailable: true });
 ```
 */
function buildBudgetedGoalReviewPrompt(
  {
    evidence,
    model,
    humanInputAvailable,
    estimateTokens = estimateTextTokens,
  }: {
    readonly evidence: GoalReviewEvidence;
    readonly model: ReviewerModelBudget;
    readonly humanInputAvailable: boolean;
    readonly estimateTokens?: (text: string) => number;
  },
): BudgetedGoalReviewPrompt {
  /**
   Private rubric for this session's human-input capability.
   */
  const systemPrompt = buildGoalReviewSystemPrompt({ humanInputAvailable, },);
  /**
   Candidate's own published output cap, reserved for its verdict.
   */
  const maxOutputTokens = resolveReviewOutputReserve(model,);
  /**
   Candidate input tokens after output and framing reserves.
   */
  const inputTokens = model.contextWindow
    - maxOutputTokens
    - REVIEW_FRAMING_TOKENS;
  if (inputTokens <= 0) {
    throw new ReviewerContextTooLargeError(
      `Reviewer context of ${String(model.contextWindow,)} tokens leaves no room beside its ${String(maxOutputTokens,)}-token output cap and the ${String(REVIEW_FRAMING_TOKENS,)}-token framing allowance`,
    );
  }
  /**
   Maximum serialized request characters fitted by Pi's own token estimator.
   */
  const maximumCharacters = maximumTextCharactersForTokens({
    estimateTokens,
    tokens: inputTokens,
  },);
  /**
   Non-truncatable objective framing.
   */
  const claim = `User objective (exact JSON string): ${JSON.stringify(evidence.objective,)}\nFinalized post-start active-branch evidence:\n`;
  /**
   Transcript characters remaining after system rubric and fixed claim.
   */
  const transcriptCharacters = maximumCharacters
    - systemPrompt.length
    - claim.length;
  if (transcriptCharacters < 0)
    throw new ReviewerContextTooLargeError('Reviewer context cannot fit user objective',);
  /**
   Model-specific newest-evidence retention.
   */
  const {
    transcript,
    truncated,
  } = truncateTranscript({
    chunks: evidence.transcriptChunks,
    maximumCharacters: transcriptCharacters,
  },);
  /**
   Complete reviewer user content.
   */
  const userContent = `${claim}${transcript}`;
  return {
    systemPrompt,
    userContent,
    transcriptTruncated: truncated,
    estimatedInputTokens: estimateTokens(`${systemPrompt}${userContent}`,),
    maxOutputTokens,
  };
}

/**
 Build caller-specific direct-JSON retry prompt after omitted reviewer tool.
 
 @param initialPrompt - original goal review request
 
 @param firstAttemptTextContent - non-tool text from initial response
 
 @returns prompt preserving original rubric and evidence
 
 @example
 ```ts
 buildGoalJsonRetryPrompt({ initialPrompt, firstAttemptTextContent: '' });
 ```
 */
function buildGoalJsonRetryPrompt(
  {
    initialPrompt,
    firstAttemptTextContent,
  }: {
    readonly initialPrompt: StructuredReviewPrompt;
    readonly firstAttemptTextContent: string;
  },
): StructuredReviewPrompt {
  return {
    systemPrompt: initialPrompt.systemPrompt,
    userContent: `${initialPrompt.userContent}\n\nThe forced tool was omitted. Return only JSON with exactly {"approved": boolean, "rationale": string, "remaining_work": string}. Prior text, if any: ${JSON.stringify(firstAttemptTextContent,)}`,
  };
}

//endregion Prompt budgeting and retry

export {
  buildBudgetedGoalReviewPrompt,
  buildGoalJsonRetryPrompt,
  buildGoalReviewSystemPrompt,
  GOAL_REVIEW_TOOL,
  GOAL_REVIEW_TOOL_NAME,
  parseGoalReviewVerdict,
  remainingWorkDescribesReview,
  ReviewerContextTooLargeError,
  ReviewerOutputCapacityError,
  truncateTranscript,
};
export type { BudgetedGoalReviewPrompt, };
