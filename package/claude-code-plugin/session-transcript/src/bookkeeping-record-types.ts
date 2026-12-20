/**
 Typed bookkeeping record shapes for Claude Code session files that carry
 harness state rather than conversation messages.
 
 The shapes come from the probe records in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/`.
 
 @module
 */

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
 Record of the current interaction mode.
 */
type ModeRecord = {
  /**
   Record kind.
   */
  readonly type: 'mode';
  /**
   Mode name.
   */
  readonly mode?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of the current permission mode.
 */
type PermissionModeRecord = {
  /**
   Record kind.
   */
  readonly type: 'permission-mode';
  /**
   Permission mode name.
   */
  readonly permissionMode?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of whether the REPL mode is active.
 */
type ReplModeRecord = {
  /**
   Record kind.
   */
  readonly type: 'repl-mode';
  /**
   Whether REPL mode is active.
   */
  readonly replMode?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of the generated session title.
 */
type AiTitleRecord = {
  /**
   Record kind.
   */
  readonly type: 'ai-title';
  /**
   Generated title text.
   */
  readonly aiTitle?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of a file history snapshot.
 */
type FileHistorySnapshotRecord = {
  /**
   Record kind.
   */
  readonly type: 'file-history-snapshot';
  /**
   Message identifier the snapshot belongs to.
   */
  readonly messageId?: string;
  /**
   Snapshot payload.
   */
  readonly snapshot?: unknown;
  /**
   Whether the snapshot updates an earlier one.
   */
  readonly isSnapshotUpdate?: boolean;
};

/**
 Record of a file history change.
 */
type FileHistoryDeltaRecord = {
  /**
   Record kind.
   */
  readonly type: 'file-history-delta';
  /**
   Message identifier the change belongs to.
   */
  readonly messageId?: string;
  /**
   Snapshot message identifier the change refers to.
   */
  readonly snapshotMessageId?: string;
  /**
   Tracked path the change names.
   */
  readonly trackingPath?: string;
  /**
   Backup descriptor of the change.
   */
  readonly backup?: unknown;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
};

/**
 Record of a frame link.
 */
type FrameLinkRecord = {
  /**
   Record kind.
   */
  readonly type: 'frame-link';
  /**
   Artifact count the link names.
   */
  readonly artifactCount?: number;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
  /**
   Timestamp written by the harness.
   */
  readonly timestamp?: string;
};

/**
 Record of an agent name.
 */
type AgentNameRecord = {
  /**
   Record kind.
   */
  readonly type: 'agent-name';
  /**
   Agent name.
   */
  readonly agentName?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of worktree state.
 */
type WorktreeStateRecord = {
  /**
   Record kind.
   */
  readonly type: 'worktree-state';
  /**
   Worktree session descriptor; the recorded record held `null`.
   */
  readonly worktreeSession?: unknown;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

/**
 Record of a relocated working folder.
 */
type RelocatedRecord = {
  /**
   Record kind.
   */
  readonly type: 'relocated';
  /**
   Working folder the session was relocated to.
   */
  readonly relocatedCwd?: string;
  /**
   Session identifier.
   */
  readonly sessionId?: string;
};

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
};
