/**
 The transcript row-kind tables the polls block reads: which row types, attachment types, system
 subtypes, and fields name an entry, which belong to the harness bookkeeping, and which name a
 call's own tool use or result. @module
 */

//region Constants

/**
 Row types whose row records the model request itself, which holds no message and no entry.
 */
export const REQUEST_ROW_TYPES: ReadonlySet<string> = new Set([
  'api-request',
  'api-request-shape',
],);

/**
 Row type of one message the assistant wrote, which is the row carrying its thinking block, its sentence or its call.
 */
export const ASSISTANT_ROW_TYPE = 'assistant';

/**
 Row types whose row carries one message of the conversation,
 which is no entry only when every block in it is one of the two calls that meet here or a result of them.
 */
export const MESSAGE_ROW_TYPES: ReadonlySet<string> = new Set([
  'api-request-blob',
  ASSISTANT_ROW_TYPE,
  'user',
],);

/**
 Row type of a row the harness writes about its own work, such as one hook run.
 */
export const ATTACHMENT_ROW_TYPE = 'attachment';

/**
 Row type of a row the harness writes about a turn, a command or a compaction.
 */
export const SYSTEM_ROW_TYPE = 'system';

/**
 Row type of a row recording a command the harness queued for a turn.
 */
export const QUEUED_COMMAND_ROW_TYPE = 'queue-operation';

/**
 Attachment kinds that record one hook run.
 */
export const HOOK_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
  'async_hook_response',
  'hook_additional_context',
  'hook_blocking_error',
  'hook_cancelled',
  'hook_non_blocking_error',
  'hook_success',
  'hook_system_message',
],);

/**
 Hook events whose records belong to the tool call they name.
 */
export const HOOK_EVENTS_FOR_A_CALL: ReadonlySet<string> = new Set([
  'PostToolUse',
  'PreToolUse',
],);

/**
 Attachment kinds that carry something other than this call, and are entries.
 */
export const ENTRY_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
  'queued_command',
],);

/**
 Attachment kinds the harness writes about its own bookkeeping,
 which hold no message and are no entry.

 Counted in this project's transcripts on 2026-12-03,
 where every one of them appears.
 */
export const BOOKKEEPING_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
  'advisor_stripped',
  'advisor_tool',
  'agent_listing_delta',
  'auto_mode',
  'command_permissions',
  'compact_file_reference',
  'credential_org',
  'critical_system_reminder',
  'date',
  'deferred_tools_delta',
  'deferred_tools_record',
  'dynamic_skill',
  'edited_text_file',
  'environment',
  'file',
  'instructions',
  'invoked_skills',
  'mcp_instructions_delta',
  'model',
  'poll_events',
  'prompt_snapshot',
  'read_truncation_notice',
  'repl_mcp_servers',
  'sandbox_instructions',
  'session_context',
  'session_cron_carry',
  'silent_turn_reminder',
  'skill_listing',
  'skill_mention',
  'task_reminder',
  'task_status',
  'thinking_drop',
  'thinking_stripped',
  'total_tokens_reminder',
],);

/**
 System row subtypes that carry something which happened, and are entries.
 */
export const ENTRY_SYSTEM_SUBTYPES: ReadonlySet<string> = new Set([
  'compact_boundary',
  'informational',
  'local_command',
  'permission_retry',
  'scheduled_task_fire',
  'stop_hook_summary',
],);

/**
 System row subtypes the harness writes about its own bookkeeping, which are no entry.
 */
export const BOOKKEEPING_SYSTEM_SUBTYPES: ReadonlySet<string> = new Set([
  'agents_killed',
  'turn_duration',
],);

/**
 Row types that carry no message and hold the harness's own bookkeeping, and are no entry.

 Counted in this project's transcripts on 2026-12-03,
 where every one of them appears.
 */
export const BOOKKEEPING_ROW_TYPES: ReadonlySet<string> = new Set([
  'ai-title',
  'atis-latch',
  'cost-state',
  'data-flow-incomplete',
  'data-flow-records',
  'derived-from',
  'file-history-delta',
  'file-history-snapshot',
  'last-prompt',
  'mode',
  'permission-mode',
  'repl-mode',
  'session-owner',
  'tools-used',
],);

/**
 Field of a transcript row that names its kind.
 */
export const ROW_KIND_FIELD = 'type';

/**
 Field of a transcript row that names the row's sub-kind, when the row's meaning lives there.
 */
export const ROW_SUB_KIND_FIELD = 'subtype';

/**
 Field of an attachment that names its kind.
 */
export const ATTACHMENT_KIND_FIELD = 'type';

/**
 Content block kind naming the call itself.
 */
export const TOOL_USE_BLOCK_TYPE = 'tool_use';

/**
 Content block kind naming the call's result.
 */
export const TOOL_RESULT_BLOCK_TYPE = 'tool_result';

//endregion Constants
