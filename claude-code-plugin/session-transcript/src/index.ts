/**
 Record and conversation layer for Claude Code session files.

 The record layer reads complete lines or a tail window as typed known records,
 unknown-kind records and unreadable lines with their counts. The conversation
 layer turns a session file into the ordered messages the worker's context holds
 at one end record, with skips reported and tool results joined to their calls.
 
 @module
 */

export {
  parseTranscriptLine,
  isKnownSessionRecordType,
} from './parse-transcript-line.ts';
export type {
  KnownTranscriptEntry,
  ParseTranscriptLineOptions,
  TranscriptEntry,
  UnreadableLineReason,
  UnreadableTranscriptEntry,
  UnknownTranscriptEntry,
} from './parse-transcript-line.ts';
export {
  readCompleteTranscriptLines,
} from './read-complete-lines.ts';
export type { ReadCompleteTranscriptLinesOptions, } from './read-complete-lines.ts';
export {
  FIRST_END_READ_BYTES,
  MAX_END_READ_BYTES,
  readCompleteTranscriptLinesFromEnd,
} from './read-complete-lines-from-end.ts';
export type {
  ReadCompleteTranscriptLinesFromEndOptions,
  TranscriptLineFromEnd,
} from './read-complete-lines-from-end.ts';
export { readSessionTranscript, } from './read-session-transcript.ts';
export type {
  ReadSessionTranscriptOptions,
  SessionTranscriptReadSummary,
} from './read-session-transcript.ts';
export { KNOWN_SESSION_RECORD_TYPES, } from './record-types.ts';
export type {
  AgentNameRecord,
  AiTitleRecord,
  ApiRequestRouteRecord,
  ApiRequestShapeRecord,
  AtisLatchRecord,
  CallStartedRecord,
  CostStateRecord,
  DataFrameRecordsRecord,
  DerivedFromRecord,
  DerivedFromSession,
  FileHistoryDeltaRecord,
  FileHistorySnapshotRecord,
  FrameLinkRecord,
  LastPromptRecord,
  ModeRecord,
  PermissionModeRecord,
  QueueOperationRecord,
  RelocatedRecord,
  ReplModeRecord,
  SessionOwnerRecord,
  ToolsUsedRecord,
  WorktreeStateRecord,
} from './bookkeeping-record-types.ts';
export type {
  ApiRequestBlobRecord,
  ApiRequestRecord,
  AssistantRecord,
  AttachmentRecord,
  CompactMetadata,
  KnownSessionRecord,
  KnownSessionRecordType,
  SessionContentBlock,
  SessionMessage,
  SystemRecord,
  UserRecord,
} from './record-types.ts';
export { readConversationContext, } from './read-conversation-context.ts';
export { findSessionTranscriptFileWithToolCall, } from './find-session-transcript-file-with-tool-call.ts';
export { ConversationEndRecordNotFoundError, } from './conversation-end-record-not-found-error.ts';
export { compareSessionTranscriptAgainstRequestLog, } from './conversation-against-request-log.ts';
// Exposed per `XPT` so the growth test can time each comparison on its own.
export {
  compareContextTexts,
  compareExtraTexts,
} from './request-log-texts-comparison.ts';
export { compareRequestToolResults, } from './request-log-tool-results-comparison.ts';
export type { CompareSessionTranscriptOptions, } from './conversation-against-request-log.ts';
export type {
  ComparisonCountsReport,
  ContextTextsComparison,
  DisagreementKind,
  ExtraTextsComparison,
  ModelTextComparison,
  NoComparableRequestReport,
  OwnerComparison,
  RequestLogComparisonReport,
  ThinkingComparison,
  ToolCallsComparison,
  ToolResultsComparison,
} from './request-log-comparison-types.ts';
export { REQUEST_SELECTORS, } from './api-request-log-reading.ts';
export type {
  CompactionBoundary,
  LineRecord,
  ReplayedRequest,
  RequestSelector,
} from './api-request-log-reading.ts';
export { UnknownRequestSelectorError, } from './unknown-request-selector-error.ts';
export {
  EXIT_AGREEMENT,
  EXIT_DISAGREEMENT,
  EXIT_NOT_COMPARABLE,
  exitStatusOfReport,
  parseRequestSelector,
  reportTextOf,
} from './check-session-transcript-against-request-log.ts';
export { ToolCallTranscriptFileNotFoundError, } from './tool-call-transcript-file-not-found-error.ts';
export type {
  AttachmentMessage,
  CompactionSummaryMessage,
  ConversationMessage,
  ConversationReadByteRange,
  ConversationReadResult,
  ConversationSkip,
  EncryptedToolResult,
  FileToolResult,
  FindSessionTranscriptFileWithToolCallOptions,
  InlineToolResult,
  InvalidToolResultFilePathSkip,
  MissingPreservedRecordSkip,
  MissingParentRecordSkip,
  MissingToolResultFile,
  MissingToolResultFileSkip,
  ModelTextMessage,
  ModelThinkingMessage,
  ParentRecordLoopSkip,
  PollEventsFromAttachment,
  ProjectInstructionsMessage,
  ReadConversationContextOptions,
  ScriptMadeToolCallSkip,
  ToolCallMessage,
  ToolResult,
  ToolResultWithoutCallSkip,
  UnknownRecordKindSkip,
  UnreadableToolResultFileSkip,
  UnreadableLineSkip,
  UnsupportedContentBlockSkip,
  UserMessage,
} from './conversation-types.ts';
