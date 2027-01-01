/**
 Goal-specific reviewer rubric, prompt budgeting, and structured verdict contract.
 
 @module
 */

import { estimateTextTokens, } from '@earendil-works/pi-ai/utils/estimate';
import { maximumTextCharactersForTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import type { StructuredReviewPrompt, } from '@monochromatic-dev/pi-shared-model-review/ts';

import type { GoalReviewEvidence, } from './completion-types.ts';
import {
  buildGoalReviewSystemPrompt as buildSystemPrompt,
  GOAL_REVIEW_TOOL as goalReviewTool,
} from './review-verdict-contract.ts';
import { evidenceTextAfterOmission, } from './review-evidence-omission.ts';
import {
  type GoalReviewerEvidenceRoom,
  shorterEvidenceRooms,
} from './review-evidence-shortening.ts';
import {
  ReviewerContextTooLargeError,
  ReviewerOutputCapacityError,
} from './reviewer-budget-errors.ts';
import type {
  BudgetedGoalReviewPrompt,
  FittedGoalReviewPrompt,
  ReviewerModelBudget,
} from './review-prompt-types.ts';

export {
  buildGoalReviewSystemPrompt,
  GOAL_REVIEW_TOOL,
  GOAL_REVIEW_TOOL_NAME,
  parseGoalReviewVerdict,
  remainingWorkDescribesReview,
} from './review-verdict-contract.ts';

//region Fixed framing and its estimate

/**
 Claim line naming the objective and the evidence that follows it.
 
 The objective is reproduced as an exact JSON string, so it reaches the reviewer
 unaltered and none of its own newlines or quotes can be read as structure.
 
 @param objective - exact user objective captured by the goal
 
 @returns claim line the request opens with
 
 @example
 ```ts
 goalReviewClaim({ objective: 'Explain why 67 is prime.' });
 ```
 */
function goalReviewClaim({ objective, }: { readonly objective: string; },): string {
  return `User objective (exact JSON string): ${JSON.stringify(objective,)}\nFinalized post-start active-branch evidence:\n`;
}

/**
 Fixed request text this plugin puts around the evidence.
 
 The rubric, the objective and the claim line are never shortened, and the forced
 verdict tool travels with every request, so all three are what a provider's window
 must cover beside the verdict and the evidence.
 
 @param systemPrompt - reviewer rubric this session's capability chose

 @param objective - exact user objective captured by the goal

 @returns rubric, claim line, and forced tool as one counted text

 @example
 ```ts
 goalReviewFramingText({ systemPrompt, objective: 'Explain why 67 is prime.' });
 ```
 */
function goalReviewFramingText(
  {
    systemPrompt,
    objective,
  }: {
    readonly systemPrompt: string;
    readonly objective: string;
  },
): string {
  return `${systemPrompt}${goalReviewClaim({ objective, },)}${JSON.stringify([goalReviewTool,],)}`;
}

/**
 Tokens the fixed request text costs, by the estimator in hand.
 
 The estimator is the one that will size the request, so no ratio and no typed
 allowance stands between the framing text and its cost.

 @param systemPrompt - reviewer rubric this session's capability chose

 @param objective - exact user objective captured by the goal

 @param estimateTokens - estimator that sizes the request

 @returns estimated tokens of framing

 @example
 ```ts
 goalReviewFramingTokens({ systemPrompt, objective: 'Explain why 67 is prime.', estimateTokens: estimateTextTokens });
 ```
 */
function goalReviewFramingTokens(
  {
    systemPrompt,
    objective,
    estimateTokens,
  }: {
    readonly systemPrompt: string;
    readonly objective: string;
    readonly estimateTokens: (text: string) => number;
  },
): number {
  return estimateTokens(goalReviewFramingText({
    systemPrompt,
    objective,
  },),);
}

/**
 Fit the reviewer's user message around one evidence room.
 
 @param claim - objective claim line the message opens with

 @param room - evidence entries and characters the request may carry
 
 @returns reviewer user content and whether evidence was cut
 
 @example
 ```ts
 fitGoalReviewUserContent({ claim, room });
 ```
 */
function fitGoalReviewUserContent(
  {
    claim,
    room,
  }: {
    readonly claim: string;
    readonly room: GoalReviewerEvidenceRoom;
  },
): FittedGoalReviewPrompt {
  /**
   Evidence text fitted to the room, disclosing any cut it makes.
   */
  const fitted = evidenceTextAfterOmission({
    chunks: room.chunks,
    maximumCharacters: room.evidenceCharacters,
    olderEntriesDropped: room.olderEntriesDropped,
  },);
  return {
    userContent: `${claim}${fitted.transcript}`,
    transcriptTruncated: fitted.truncated,
  };
}

/**
 Collect a request from its framing and its evidence room.
 
 @param systemPrompt - reviewer rubric this session's capability chose

 @param objective - exact user objective, which no shortening may touch

 @param room - evidence entries and characters the request carries

 @param maxOutputTokens - verdict reserve, equal to the candidate's own cap

 @param framingTokens - tokens the fixed framing spends

 @param estimateTokens - estimator that sizes the request
 
 @returns complete reviewer prompt and the room a refusal may shorten
 
 @example
 ```ts
 assembleGoalReviewPrompt({ systemPrompt, objective, room, maxOutputTokens, framingTokens, estimateTokens });
 ```
 */
function assembleGoalReviewPrompt(
  {
    systemPrompt,
    objective,
    room,
    maxOutputTokens,
    framingTokens,
    estimateTokens,
  }: {
    readonly systemPrompt: string;
    readonly objective: string;
    readonly room: GoalReviewerEvidenceRoom;
    readonly maxOutputTokens: number;
    readonly framingTokens: number;
    readonly estimateTokens?: (text: string) => number;
  },
): BudgetedGoalReviewPrompt {
  /**
   Estimator that sizes this request, Pi's own unless the caller named another.
   */
  const measure = estimateTokens ?? estimateTextTokens;
  /**
   Fitted user message and its disclosed cut.
   */
  const fitted = fitGoalReviewUserContent({
    claim: goalReviewClaim({ objective, },),
    room,
  },);
  return {
    systemPrompt,
    objective,
    framingText: goalReviewFramingText({
      systemPrompt,
      objective,
    },),
    userContent: fitted.userContent,
    transcriptTruncated: fitted.transcriptTruncated,
    estimatedInputTokens: measure(`${systemPrompt}${fitted.userContent}`,),
    maxOutputTokens,
    framingTokens,
    evidenceRoom: room,
  };
}

//endregion Fixed framing and its estimate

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
 
 The evidence room is the candidate's window less its output cap less what the
 estimator counts for this plugin's own framing. Nothing is reserved for a
 provider's share of a request: a provider that refuses one for its size is answered
 by shortening the evidence, which is what {@link buildShortenedGoalReviewPrompt}
 does.

 @param evidence - objective and ordered transcript chunks
 
 @param model - candidate window and its own published output cap
 
 @param humanInputAvailable - whether this session can reach the user directly
 
 @param estimateTokens - token estimator, Pi's own unless a test stands one in
 
 @returns budgeted prompt, its evidence room, and its estimated token count
 
 @throws when the candidate's cap and framing leave no room, or the fixed claim cannot fit
 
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
  const systemPrompt = buildSystemPrompt({ humanInputAvailable, },);
  /**
   Candidate's own published output cap, reserved for its verdict.
   */
  const maxOutputTokens = resolveReviewOutputReserve(model,);
  /**
   Tokens the fixed rubric and claim line spend of the same window.
   */
  const framingTokens = goalReviewFramingTokens({
    systemPrompt,
    objective: evidence.objective,
    estimateTokens,
  },);
  /**
   Tokens the window leaves for evidence beside the verdict and the framing.
   */
  const evidenceTokens = model.contextWindow
    - maxOutputTokens
    - framingTokens;
  if (evidenceTokens <= 0) {
    throw new ReviewerContextTooLargeError(
      `Reviewer context of ${String(model.contextWindow,)} tokens leaves no room beside its ${String(maxOutputTokens,)}-token output cap and its ${String(framingTokens,)}-token framing`,
    );
  }
  return assembleGoalReviewPrompt({
    systemPrompt,
    objective: evidence.objective,
    room: {
      chunks: evidence.transcriptChunks,
      evidenceCharacters: maximumTextCharactersForTokens({
        estimateTokens,
        tokens: evidenceTokens,
      },),
      olderEntriesDropped: false,
    },
    maxOutputTokens,
    framingTokens,
    estimateTokens,
  },);
}

/**
 Propose the smaller rooms one refusal allows for one refused request.
 
 The rooms are read from the refusal's own figures and from the evidence's own
 entries, and each must fit a smaller request than the one refused: a room that does
 not is dropped here, so asking again always ends.
 
 @param prompt - request the provider refused
 
 @param figures - counts the refusal named, empty when it named none
 
 @param estimateTokens - estimator the refused request was sized with
 
 @returns rooms a shorter request can carry, in the order worth trying
 
 @example
 ```ts
 narrowerEvidenceRooms({ prompt, figures, estimateTokens });
 ```
 */
function narrowerEvidenceRooms(
  {
    prompt,
    figures = [],
    estimateTokens = estimateTextTokens,
  }: {
    readonly prompt: BudgetedGoalReviewPrompt;
    readonly figures?: readonly number[];
    readonly estimateTokens?: (text: string) => number;
  },
): readonly GoalReviewerEvidenceRoom[] {
  return shorterEvidenceRooms({
    room: prompt.evidenceRoom,
    figures,
    sentTokens: prompt.estimatedInputTokens,
    maxOutputTokens: prompt.maxOutputTokens,
    framingTokens: prompt.framingTokens,
    estimateTokens,
  },)
    .filter(function fitsASmallerRequest(room,) {
      /**
       Request the room would be sent as.
       */
      const fitted = fitGoalReviewUserContent({
        claim: goalReviewClaim({ objective: prompt.objective, },),
        room,
      },);
      return estimateTokens(`${prompt.systemPrompt}${fitted.userContent}`,)
        < prompt.estimatedInputTokens;
    },);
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
  assembleGoalReviewPrompt,
  buildBudgetedGoalReviewPrompt,
  buildGoalJsonRetryPrompt,
  fitGoalReviewUserContent,
  goalReviewClaim,
  goalReviewFramingText,
  goalReviewFramingTokens,
  narrowerEvidenceRooms,
  resolveReviewOutputReserve,
};
