/**
 Prompt contracts one reviewer candidate is built from and shortened into.
 
 @module
 */

import type { GoalReviewerEvidenceRoom, } from './review-evidence-shortening.ts';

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
 Candidate-specific reviewer prompt and the evidence room a refusal may shorten.
 */
type BudgetedGoalReviewPrompt = {
  /**
   Reviewer system instructions, which no shortening may touch.
   */
  readonly systemPrompt: string;
  /**
   Exact user objective, which no shortening may touch.
   */
  readonly objective: string;
  /**
   Fixed rubric, claim line, and forced tool, as one counted text.
   */
  readonly framingText: string;
  /**
   Reviewer user-message body.
   */
  readonly userContent: string;
  readonly transcriptTruncated: boolean;
  /**
   Estimated input tokens, for pricing one candidate against another.
   */
  readonly estimatedInputTokens: number;
  /**
   Output tokens reserved for the verdict, equal to the candidate's own cap.
   */
  readonly maxOutputTokens: number;
  /**
   Tokens the fixed rubric and claim line spend of the candidate's window.
   */
  readonly framingTokens: number;
  /**
   Evidence entries and characters this request carries.
   */
  readonly evidenceRoom: GoalReviewerEvidenceRoom;
};

/**
 One reviewer user-message body fitted to a room for evidence.
 */
type FittedGoalReviewPrompt = {
  /**
   Reviewer user-message body carrying the fixed claim and the retained evidence.
   */
  readonly userContent: string;
  readonly transcriptTruncated: boolean;
};

//endregion Prompt contracts

export type {
  BudgetedGoalReviewPrompt,
  FittedGoalReviewPrompt,
  ReviewerModelBudget,
};
