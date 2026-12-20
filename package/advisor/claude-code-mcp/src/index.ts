/**
 Starting a Claude Code reviewer and falling back across an ordered model list.

 The package holds the reviewer process boundary only:
 the MCP tool,
 settings file,
 ledger and session-file reading belong to later runs.

 @module
 */

export {
  AdvisorLedgerError,
  appendAdvisorLedgerEntry,
  readAdvisorLedger,
} from './advisor-call-ledger.ts';
export type {
  AdvisorLedgerEntry,
  AdvisorLedgerEntryInput,
  AdvisorLedgerRead,
  AppendAdvisorLedgerEntryOptions,
} from './advisor-call-ledger.ts';
export {
  AdvisorSettingsError,
  DEFAULT_ADVISOR_SETTINGS,
  parseAdvisorSettings,
  readAdvisorSettings,
} from './advisor-settings.ts';
export type { AdvisorSettings, } from './advisor-settings.ts';
export {
  advisorLedgerFilePath,
  advisorSettingsFilePath,
} from './advisor-user-paths.ts';
export type { AdvisorUserPathOptions, } from './advisor-user-paths.ts';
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
