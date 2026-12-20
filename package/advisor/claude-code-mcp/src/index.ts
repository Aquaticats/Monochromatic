/**
 Starting a Claude Code reviewer and falling back across an ordered model list.

 The package holds the reviewer process boundary only:
 the MCP tool,
 settings file,
 ledger and session-file reading belong to later runs.

 @module
 */

export {
  ADVISOR_REVIEWER_MARKER_VALUE,
  ADVISOR_REVIEWER_MARKER_VARIABLE,
  REVIEWER_DISABLE_ADVISOR_VALUE,
  REVIEWER_DISABLE_ADVISOR_VARIABLE,
  reviewerArguments,
  reviewerEnvironment,
} from './reviewer-environment.ts';
export { AdvisorReviewerError, } from './reviewer-error.ts';
export { runReviewer, } from './reviewer-run.ts';
export {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS,
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
  CallingConversationFinderError,
  findCallingConversation,
  type CallingConversationFinderErrorKind,
  type CallingConversationFoundBy,
  type CallingConversationFoundIn,
  type FindCallingConversationOptions,
  type FoundCallingConversation,
} from './find-calling-conversation.ts';
export type {
  AdvisorReviewerErrorKind,
  ReviewerAnswered,
  ReviewerAttempt,
  ReviewerAttemptOutcome,
  ReviewerFallback,
  ReviewerInputTooLarge,
  ReviewerRunOptions,
  ReviewerRunResult,
  ReviewerUsage,
} from './reviewer-types.ts';
