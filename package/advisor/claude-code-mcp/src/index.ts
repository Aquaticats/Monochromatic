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
export { serializeConversation, } from './serialized-conversation.ts';
export { joinSerializedConversation, } from './serialized-conversation-join.ts';
export { AdvisorSerializedConversationError, } from './serialized-conversation-error.ts';
export type {
  AdvisorSerializedConversationErrorKind,
} from './serialized-conversation-error.ts';
export type {
  JoinSerializedConversationOptions,
  SerializeConversationOptions,
  SerializedConversation,
  SerializedConversationItem,
} from './serialized-conversation-types.ts';
