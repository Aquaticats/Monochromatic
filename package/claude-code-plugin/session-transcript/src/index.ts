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
export { readSessionTranscript, } from './read-session-transcript.ts';
export type {
  ReadSessionTranscriptOptions,
  SessionTranscriptReadSummary,
} from './read-session-transcript.ts';
export { KNOWN_SESSION_RECORD_TYPES, } from './record-types.ts';
export type {
  ApiRequestBlobRecord,
  ApiRequestRecord,
  ApiRequestRouteRecord,
  ApiRequestShapeRecord,
  AssistantRecord,
  AtisLatchRecord,
  AttachmentRecord,
  CallStartedRecord,
  CompactMetadata,
  CostStateRecord,
  DataFrameRecordsRecord,
  DerivedFromRecord,
  DerivedFromSession,
  KnownSessionRecord,
  KnownSessionRecordType,
  LastPromptRecord,
  QueueOperationRecord,
  SessionContentBlock,
  SessionMessage,
  SessionOwnerRecord,
  SystemRecord,
  ToolsUsedRecord,
  UserRecord,
} from './record-types.ts';
export { readConversationContext, } from './read-conversation-context.ts';
export { findSessionTranscriptFileWithToolCall, } from './find-session-transcript-file-with-tool-call.ts';
export { ConversationEndRecordNotFoundError, } from './conversation-end-record-not-found-error.ts';
export { ToolCallTranscriptFileNotFoundError, } from './tool-call-transcript-file-not-found-error.ts';
export type {
  AttachmentMessage,
  CompactionSummaryMessage,
  ConversationMessage,
  ConversationReadResult,
  ConversationSkip,
  FileToolResult,
  FindSessionTranscriptFileWithToolCallOptions,
  InlineToolResult,
  InvalidToolResultFilePathSkip,
  MissingParentRecordSkip,
  MissingToolResultFile,
  MissingToolResultFileSkip,
  ModelTextMessage,
  ModelThinkingMessage,
  OwnerMessage,
  ParentRecordLoopSkip,
  ProjectInstructionsMessage,
  ReadConversationContextOptions,
  ToolCallMessage,
  ToolResult,
  ToolResultWithoutCallSkip,
  UnknownRecordKindSkip,
  UnreadableToolResultFileSkip,
  UnreadableLineSkip,
  UnsupportedContentBlockSkip,
} from './conversation-types.ts';
