/**
 Typed record shapes for Claude Code session files and the kinds this record layer knows.
 
 Every kind and every top-level key here comes from the probe records listed in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/`,
 with the interactive-session kinds and compaction additions from
 `probes-of-the-server-environment-and-the-session-fork.md` and
 `probes-of-the-calling-session.md` Question 3.
 
 @module
 */

import type {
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

/**
 Record kind names the probes met in Claude Code session files.
 */
const KNOWN_SESSION_RECORD_TYPES = [
  'assistant',
  'user',
  'attachment',
  'queue-operation',
  'session-owner',
  'api-request-route',
  'data-flow-records',
  'atis-latch',
  'api-request-shape',
  'api-request-blob',
  'api-request',
  'last-prompt',
  'call-started',
  'tools-used',
  'cost-state',
  'system',
  'derived-from',
  'mode',
  'permission-mode',
  'repl-mode',
  'ai-title',
  'file-history-snapshot',
  'file-history-delta',
  'frame-link',
  'agent-name',
  'worktree-state',
  'relocated',
] as const;

/**
 Union of the record kind names this record layer knows.
 */
type KnownSessionRecordType = typeof KNOWN_SESSION_RECORD_TYPES[number];

/**
 One content block of a session message, carrying the prose keys the probes met.
 */
type SessionContentBlock = {
  /**
   Block kind, such as `text`, `thinking`, `tool_use` or `tool_result`.
   */
  readonly type?: string;
  /**
   Visible or nested text of the block.
   */
  readonly text?: string;
  /**
   Thinking prose of a reasoning block.
   */
  readonly thinking?: string;
  /**
   Tool use identifier of a `tool_use`, `server_tool_use` or script call block.
   */
  readonly id?: string;
  /**
   Tool name of a `tool_use` or `server_tool_use` block.
   */
  readonly name?: string;
  /**
   Tool input of a `tool_use` or `server_tool_use` block, as the parsed JSON value.
   */
  readonly input?: unknown;
  /**
   Tool use identifier a `tool_result` or `advisor_tool_result` block answers.
   */
  readonly tool_use_id?: string;
  /**
   Whether a `tool_result` block reports an error.
   */
  readonly is_error?: boolean;
  /**
   Nested content of a tool result, advisor result or other block.
   */
  readonly content?: unknown;
};

/**
 Message body held by a conversation or request record.
 */
type SessionMessage = {
  /**
   Message role the probes met on request blobs.
   */
  readonly role?: string;
  /**
   String summary or ordered content blocks.
   */
  readonly content?: string | readonly SessionContentBlock[];
  /**
   Request output configuration the probes met on a request blob.
   */
  readonly output_config?: unknown;
};

/**
 Metadata of a compact boundary record.
 */
type CompactMetadata = {
  /**
   What triggered the compaction.
   */
  readonly trigger?: unknown;
  /**
   Tokens in the context before compaction.
   */
  readonly preTokens?: number;
  /**
   Organizations recorded before compaction.
   */
  readonly preCompactOrganizations?: unknown;
  /**
   Where organization coverage started before compaction.
   */
  readonly preCompactOrganizationsCoverStart?: unknown;
  /**
   Compaction duration in milliseconds.
   */
  readonly durationMs?: number;
  /**
   Preserved segment descriptor.
   */
  readonly preservedSegment?: unknown;
  /**
   Preserved message descriptors.
   */
  readonly preservedMessages?: unknown;
  /**
   Tokens in the context after compaction.
   */
  readonly postTokens?: number;
  /**
   Tokens dropped by compaction so far.
   */
  readonly cumulativeDroppedTokens?: number;
};

/**
 Record of a harness attachment.
 */
type AttachmentRecord = {
  /**
   Record kind.
   */
  readonly type: 'attachment';
  /**
   Parent record identifier.
   */
  readonly parentUuid?: unknown;
  /**
   Whether the record belongs to a sidechain.
   */
  readonly isSidechain?: boolean;
  /**
   Attachment payload.
   */
  readonly attachment?: unknown;
  /**
   Record identifier.
   */
  readonly uuid?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   User type.
   */
  readonly userType?: string;
  /**
   Entry point name.
   */
  readonly entrypoint?: string;
  /**
   Working folder.
   */
  readonly cwd?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Git branch.
   */
  readonly gitBranch?: string;
  /**
   Data-flow flag.
   */
  readonly dataFlowOn?: boolean;
  /**
   Rendered form of the attachment.
   */
  readonly rendered?: unknown;
  /**
   Role the rendered form carries.
   */
  readonly renderedRole?: unknown;
  /**
   Compaction slug.
   */
  readonly slug?: string;
};

/**
 Record of a user message, tool result or compaction summary.
 */
type UserRecord = {
  /**
   Record kind.
   */
  readonly type: 'user';
  /**
   Parent record identifier.
   */
  readonly parentUuid?: unknown;
  /**
   Whether the record belongs to a sidechain.
   */
  readonly isSidechain?: boolean;
  /**
   Prompt identifier.
   */
  readonly promptId?: string;
  /**
   Message body.
   */
  readonly message?: SessionMessage;
  /**
   Record identifier.
   */
  readonly uuid?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Permission mode in force.
   */
  readonly permissionMode?: unknown;
  /**
   Who the record came from, such as `human` or a notification origin.
   */
  readonly origin?: unknown;
  /**
   Prompt source.
   */
  readonly promptSource?: unknown;
  /**
   Time the prompt was sent in milliseconds.
   */
  readonly sentAtMs?: number;
  /**
   Source row of the record.
   */
  readonly rowSource?: unknown;
  /**
   Turn origin.
   */
  readonly turnOrigin?: unknown;
  /**
   Turn prompt identifier.
   */
  readonly turnPromptId?: string;
  /**
   Position within the turn.
   */
  readonly turnPosition?: number;
  /**
   User type.
   */
  readonly userType?: string;
  /**
   Entry point name.
   */
  readonly entrypoint?: string;
  /**
   Working folder.
   */
  readonly cwd?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Git branch.
   */
  readonly gitBranch?: string;
  /**
   Data-flow flag.
   */
  readonly dataFlowOn?: boolean;
  /**
   Tool result payload.
   */
  readonly toolUseResult?: unknown;
  /**
   Whether an MCP call was not read-only.
   */
  readonly mcpCallNotReadOnly?: boolean;
  /**
   Assistant record holding the tool call this result answers.
   */
  readonly sourceToolAssistantUUID?: string;
  /**
   Whether the tool result was screened.
   */
  readonly toolResultScreened?: boolean;
  /**
   Permission decision.
   */
  readonly permissionDecision?: unknown;
  /**
   Tool result remedy.
   */
  readonly toolResultRemedy?: unknown;
  /**
   Whether the record is a compaction summary.
   */
  readonly isCompactSummary?: boolean;
  /**
   Whether the record is visible in the transcript only.
   */
  readonly isVisibleInTranscriptOnly?: boolean;
  /**
   Whether the record is metadata.
   */
  readonly isMeta?: boolean;
  /**
   Compaction slug.
   */
  readonly slug?: string;
};

/**
 Record holding one message blob of an API request.
 */
type ApiRequestBlobRecord = {
  /**
   Record kind.
   */
  readonly type: 'api-request-blob';
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Blob hash.
   */
  readonly hash?: string;
  /**
   Message the blob holds.
   */
  readonly message?: SessionMessage;
};

/**
 Record of one API request.
 */
type ApiRequestRecord = {
  /**
   Record kind.
   */
  readonly type: 'api-request';
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Request identifier.
   */
  readonly id?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Query source.
   */
  readonly querySource?: unknown;
  /**
   Shape hash.
   */
  readonly shapeHash?: string;
  /**
   Request parameters.
   */
  readonly params?: unknown;
  /**
   Request thread.
   */
  readonly thread?: unknown;
  /**
   Whether wire tool inputs are echoed.
   */
  readonly echoWireToolInputs?: boolean;
  /**
   Number of base messages kept.
   */
  readonly keep?: number;
  /**
   Added message hashes.
   */
  readonly tail?: readonly string[];
  /**
   Cache control descriptors.
   */
  readonly cacheControl?: unknown;
  /**
   Request digest.
   */
  readonly requestDigest?: string;
  /**
   Base request identifier.
   */
  readonly base?: string;
};

/**
 Record of one assistant message.
 */
type AssistantRecord = {
  /**
   Record kind.
   */
  readonly type: 'assistant';
  /**
   Parent record identifier.
   */
  readonly parentUuid?: unknown;
  /**
   Whether the record belongs to a sidechain.
   */
  readonly isSidechain?: boolean;
  /**
   Message body.
   */
  readonly message?: SessionMessage;
  /**
   Thinking duration in milliseconds.
   */
  readonly thinkingDurationMs?: number;
  /**
   Thinking display mode.
   */
  readonly thinkingDisplay?: unknown;
  /**
   Index of the API block.
   */
  readonly apiBlockIndex?: number;
  /**
   Request identifier.
   */
  readonly requestId?: string;
  /**
   Request reference.
   */
  readonly requestRef?: unknown;
  /**
   Model requested for the turn.
   */
  readonly requestedModel?: string;
  /**
   Whether prompt caching was requested.
   */
  readonly promptCacheRequested?: boolean;
  /**
   Record identifier.
   */
  readonly uuid?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Advisor model name.
   */
  readonly advisorModel?: string;
  /**
   Effort level.
   */
  readonly effort?: string;
  /**
   Effort level of the turn.
   */
  readonly perTurnEffort?: unknown;
  /**
   Who made the call, such as `model` or `other`.
   */
  readonly madeBy?: string;
  /**
   User type.
   */
  readonly userType?: string;
  /**
   Entry point name.
   */
  readonly entrypoint?: string;
  /**
   Working folder.
   */
  readonly cwd?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Git branch.
   */
  readonly gitBranch?: string;
  /**
   Data-flow flag.
   */
  readonly dataFlowOn?: boolean;
  /**
   Tool input stream duration in milliseconds.
   */
  readonly toolInputStreamMs?: number;
  /**
   Wire tool inputs.
   */
  readonly wireToolInputs?: unknown;
  /**
   MCP server attributed to the message.
   */
  readonly attributionMcpServer?: string;
  /**
   MCP tool attributed to the message.
   */
  readonly attributionMcpTool?: string;
};

/**
 Record of a harness system event, including a compact boundary.
 */
type SystemRecord = {
  /**
   Record kind.
   */
  readonly type: 'system';
  /**
   Parent record identifier.
   */
  readonly parentUuid?: unknown;
  /**
   Logical parent record identifier.
   */
  readonly logicalParentUuid?: unknown;
  /**
   Whether the record belongs to a sidechain.
   */
  readonly isSidechain?: boolean;
  /**
   System subtype, such as `compact_boundary`.
   */
  readonly subtype?: string;
  /**
   System content.
   */
  readonly content?: unknown;
  /**
   Whether the record is metadata.
   */
  readonly isMeta?: boolean;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Record identifier.
   */
  readonly uuid?: string;
  /**
   Log level.
   */
  readonly level?: string;
  /**
   Compaction metadata on a compact boundary.
   */
  readonly compactMetadata?: CompactMetadata;
  /**
   User type.
   */
  readonly userType?: string;
  /**
   Entry point name.
   */
  readonly entrypoint?: string;
  /**
   Working folder.
   */
  readonly cwd?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Git branch.
   */
  readonly gitBranch?: string;
  /**
   Compaction slug.
   */
  readonly slug?: string;
  /**
   Data-flow flag.
   */
  readonly dataFlowOn?: boolean;
};

/**
 Union of every record kind this record layer knows.
 */
type KnownSessionRecord = Readonly<Record<string, unknown>> & (
  | AssistantRecord
    | UserRecord
    | AttachmentRecord
    | QueueOperationRecord
    | SessionOwnerRecord
    | ApiRequestRouteRecord
    | DataFrameRecordsRecord
    | AtisLatchRecord
    | ApiRequestShapeRecord
    | ApiRequestBlobRecord
    | ApiRequestRecord
    | LastPromptRecord
    | CallStartedRecord
    | ToolsUsedRecord
    | CostStateRecord
    | SystemRecord
    | DerivedFromRecord
    | ModeRecord
    | PermissionModeRecord
    | ReplModeRecord
    | AiTitleRecord
    | FileHistorySnapshotRecord
    | FileHistoryDeltaRecord
    | FrameLinkRecord
    | AgentNameRecord
    | WorktreeStateRecord
    | RelocatedRecord
);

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
};

export { KNOWN_SESSION_RECORD_TYPES, };
