/**
 Record layer for Claude Code session files: complete-line reading, typed known
 records, unknown-kind records and unreadable lines with their counts.
 
 Conversation ordering, compaction boundaries, subagent files and the
 `tool-results` folder belong to later layers.
 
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
