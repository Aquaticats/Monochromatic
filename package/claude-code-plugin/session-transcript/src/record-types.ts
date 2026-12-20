/**
 Typed record shapes for Claude Code session files and the kinds this record layer knows.
 
 Every kind and every top-level key here comes from the probe records listed in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/`,
 with the compaction additions from `probes-of-the-calling-session.md` Question 3.
 
 @module
 */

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
   Tool use identifier of a `tool_use` block, also the identifier a script call carries with a `repl_` prefix.
   */
  readonly id?: string;
  /**
   Tool name of a `tool_use` block.
   */
  readonly name?: string;
  /**
   Tool input of a `tool_use` block, as the parsed JSON value.
   */
  readonly input?: unknown;
  /**
   Tool use identifier a `tool_result` block answers.
   */
  readonly tool_use_id?: string;
  /**
   Whether a `tool_result` block reports an error.
   */
  readonly is_error?: boolean;
  /**
   Nested content of a tool result or other block.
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
 One session entry named by a `derived-from` record.
 */
type DerivedFromSession = {
  /**
   Entry kind, such as `claude_code_session`.
   */
  readonly type?: string;
  /**
   Identifier of the source session.
   */
  readonly id?: string;
  /**
   How the record derives from that session, such as `compact`.
   */
  readonly via?: string;
};

/**
 Record of session ownership.
 */
type SessionOwnerRecord = {
  /**
   Record kind.
   */
  readonly type: 'session-owner';
  /**
   Account identifier.
   */
  readonly accountUuid?: string;
  /**
   Organization identifier.
   */
  readonly organizationUuid?: string;
  /**
   Path by which the owner was established.
   */
  readonly via?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of the API request route.
 */
type ApiRequestRouteRecord = {
  /**
   Record kind.
   */
  readonly type: 'api-request-route';
  /**
   Provider name.
   */
  readonly provider?: string;
  /**
   Credential descriptor.
   */
  readonly credential?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of a turn queue operation.
 */
type QueueOperationRecord = {
  /**
   Record kind.
   */
  readonly type: 'queue-operation';
  /**
   Queue operation, such as `enqueue` or `dequeue`.
   */
  readonly operation?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Queued content.
   */
  readonly content?: string;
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
 Record of data-flow bookkeeping entries.
 */
type DataFrameRecordsRecord = {
  /**
   Record kind.
   */
  readonly type: 'data-flow-records';
  /**
   Format version.
   */
  readonly v?: number;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Bookkeeping entries.
   */
  readonly records?: readonly unknown[];
};

/**
 Record of the ATIS latch.
 */
type AtisLatchRecord = {
  /**
   Record kind.
   */
  readonly type: 'atis-latch';
  /**
   Latch payload.
   */
  readonly atis?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of an API request shape.
 */
type ApiRequestShapeRecord = {
  /**
   Record kind.
   */
  readonly type: 'api-request-shape';
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Shape hash.
   */
  readonly shapeHash?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Claude Code version.
   */
  readonly version?: string;
  /**
   Shape payload.
   */
  readonly shape?: unknown;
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
 Record of the last prompt.
 */
type LastPromptRecord = {
  /**
   Record kind.
   */
  readonly type: 'last-prompt';
  /**
   Last prompt text.
   */
  readonly lastPrompt?: unknown;
  /**
   Leaf record identifier.
   */
  readonly leafUuid?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of a call that started.
 */
type CallStartedRecord = {
  /**
   Record kind.
   */
  readonly type: 'call-started';
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
  /**
   Tool use identifier.
   */
  readonly toolUseId?: string;
  /**
   Tool name.
   */
  readonly name?: string;
  /**
   Tool input.
   */
  readonly input?: unknown;
  /**
   Prompt record identifier.
   */
  readonly promptUuid?: string;
  /**
   Last row record identifier.
   */
  readonly lastRowUuid?: string;
};

/**
 Record of tools used in the session.
 */
type ToolsUsedRecord = {
  /**
   Record kind.
   */
  readonly type: 'tools-used';
  /**
   Tools named by the record.
   */
  readonly tools?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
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
 Record of accumulated cost state.
 */
type CostStateRecord = {
  /**
   Record kind.
   */
  readonly type: 'cost-state';
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Total cost in USD.
   */
  readonly totalCostUSD?: number;
  /**
   Total API duration.
   */
  readonly totalAPIDuration?: number;
  /**
   Total API duration without retries.
   */
  readonly totalAPIDurationWithoutRetries?: number;
  /**
   Total tool duration.
   */
  readonly totalToolDuration?: number;
  /**
   Total lines added.
   */
  readonly totalLinesAdded?: number;
  /**
   Total lines removed.
   */
  readonly totalLinesRemoved?: number;
  /**
   Total duration.
   */
  readonly totalDuration?: number;
  /**
   Start time.
   */
  readonly startTime?: unknown;
  /**
   Usage per model.
   */
  readonly modelUsage?: unknown;
  /**
   Whether unknown model cost exists.
   */
  readonly hasUnknownModelCost?: boolean;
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
 Record of a session derived from other sessions.
 */
type DerivedFromRecord = {
  /**
   Record kind.
   */
  readonly type: 'derived-from';
  /**
   Source sessions the record derives from.
   */
  readonly sessions?: readonly DerivedFromSession[];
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
);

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
};

export { KNOWN_SESSION_RECORD_TYPES, };
