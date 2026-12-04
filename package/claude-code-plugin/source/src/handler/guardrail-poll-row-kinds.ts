/**
 Which transcript rows are an entry between two tool calls, and which belong to the two calls themselves.

 The question this module answers is not "is this row part of the call" but "is this row an entry",
 because the other way round a row kind the harness adds later switches the block of polls off without a word.
 So the rows that count are named, one list per thing a person or the harness puts in the conversation,
 and everything else the harness writes is its own bookkeeping.

 A row kind this module does not know is no entry either, and it answers
 {@link ROW_BETWEEN_CALLS_UNSEEN} for it, so the caller can have a person classify that kind.
 Every list here was read off this project's transcripts of 2026-12-03,
 which held every kind named: kinds, keys and counts only, never a message's text.

 Both calls that meet here own rows, and neither call's own row is an entry:
 the call before this one, wherever the harness left its message,
 and this call, whose own row stands in the added bytes when the harness writes its message before its hook reads.
 {@link rowHoldsTheCallsToolUse} answers which row is a call's own,
 and the module that reads the bytes added between the two calls asks it first.

 @module
 */

import { isReadonlyRecord, } from './guardrail-file-change.ts';

//region Kinds

/**
 What one row of the bytes added between two calls is.
 */
type RowBetweenCalls = 'own' | 'entry' | 'unseen';

/**
 Row that is part of one of the two calls that meet here, and no entry.
 */
const ROW_BETWEEN_CALLS_OWN: RowBetweenCalls = 'own';

/**
 Row that is an entry between the two calls, which lets the second one through.
 */
const ROW_BETWEEN_CALLS_ENTRY: RowBetweenCalls = 'entry';

/**
 Row of a kind this check has never seen: no entry either, and the caller warns about it once.
 */
const ROW_BETWEEN_CALLS_UNSEEN: RowBetweenCalls = 'unseen';

//endregion Kinds

//region Constants

/**
 Row types whose row records the model request itself, which holds no message and no entry.
 */
const REQUEST_ROW_TYPES: ReadonlySet<string> = new Set([
  'api-request',
  'api-request-shape',
],);

/**
 Row type of one message the assistant wrote, which is the row carrying its thinking block, its sentence or its call.
 */
const ASSISTANT_ROW_TYPE = 'assistant';

/**
 Row types whose row carries one message of the conversation,
 which is no entry only when every block in it is one of the two calls that meet here or a result of them.
 */
const MESSAGE_ROW_TYPES: ReadonlySet<string> = new Set([
  'api-request-blob',
  ASSISTANT_ROW_TYPE,
  'user',
],);

/**
 Row type of a row the harness writes about its own work, such as one hook run.
 */
const ATTACHMENT_ROW_TYPE = 'attachment';

/**
 Row type of a row the harness writes about a turn, a command or a compaction.
 */
const SYSTEM_ROW_TYPE = 'system';

/**
 Row type of a row recording a command the harness queued for a turn.
 */
const QUEUED_COMMAND_ROW_TYPE = 'queue-operation';

/**
 Attachment kinds that record one hook run.
 */
const HOOK_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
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
const HOOK_EVENTS_FOR_A_CALL: ReadonlySet<string> = new Set([
  'PostToolUse',
  'PreToolUse',
],);

/**
 Attachment kinds that carry something other than this call, and are entries.
 */
const ENTRY_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
  'queued_command',
],);

/**
 Attachment kinds the harness writes about its own bookkeeping,
 which hold no message and are no entry.

 Counted in this project's transcripts on 2026-12-03,
 where every one of them appears.
 */
const BOOKKEEPING_ATTACHMENT_TYPES: ReadonlySet<string> = new Set([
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
const ENTRY_SYSTEM_SUBTYPES: ReadonlySet<string> = new Set([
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
const BOOKKEEPING_SYSTEM_SUBTYPES: ReadonlySet<string> = new Set([
  'agents_killed',
  'turn_duration',
],);

/**
 Row types that carry no message and hold the harness's own bookkeeping, and are no entry.

 Counted in this project's transcripts on 2026-12-03,
 where every one of them appears.
 */
const BOOKKEEPING_ROW_TYPES: ReadonlySet<string> = new Set([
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
const ROW_KIND_FIELD = 'type';

/**
 Field of a transcript row that names the row's sub-kind, when the row's meaning lives there.
 */
const ROW_SUB_KIND_FIELD = 'subtype';

/**
 Field of an attachment that names its kind.
 */
const ATTACHMENT_KIND_FIELD = 'type';

/**
 Content block kind naming the call itself.
 */
const TOOL_USE_BLOCK_TYPE = 'tool_use';

/**
 Content block kind naming the call's result.
 */
const TOOL_RESULT_BLOCK_TYPE = 'tool_result';

//endregion Constants

//region Rows

/**
 Reads one field of an external object, which is how every field of a transcript row is read.

 @param row - a record read from a transcript line

 @param field - name of the field to read

 @returns the field's value, or `undefined` when the record holds none

 @example
 ```ts
 rowFieldOf({ row: { type: 'api-request' }, field: 'type' }); // 'api-request'
 ```
 */
function rowFieldOf({
  row,
  field,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly field: string;
},): unknown {
  return Object.hasOwn(
    row,
    field,
  )
    ? row[field]
    : undefined;
}

/**
 Reads a row's content blocks, which its message may carry.

 @param row - parsed transcript row

 @returns the blocks the row holds, empty when it holds none

 @example
 ```ts
 contentBlocksOf({ message: { content: [{ type: 'text' }] } });
 ```
 */
function contentBlocksOf(row: Readonly<Record<string, unknown>>,): readonly Readonly<Record<string, unknown>>[] {
  /**
   The row's message, when it has one.
   */
  const {message} = row;
  if (!isReadonlyRecord(message,))
    return [];
  /**
   The message's content, which may be a string instead of blocks.
   */
  const {content} = message;
  if (!Array.isArray(content,))
    return [];
  /**
   Blocks read from that content.
   */
  const blocks: Readonly<Record<string, unknown>>[] = [];
  for (const value of content) {
    if (isReadonlyRecord(value,))
      blocks.push(value,);
  }
  return blocks;
}

/**
 Reads the attachment a row carries, when it carries one.

 @param row - parsed transcript row

 @returns the attachment, or `undefined` when the row holds no object there

 @example
 ```ts
 attachmentOf({ attachment: { type: 'hook_success' } }); // { type: 'hook_success' }
 ```
 */
function attachmentOf(row: Readonly<Record<string, unknown>>,): unknown {
  return rowFieldOf({
    row,
    field: ATTACHMENT_ROW_TYPE,
  },);
}

/**
 Reports whether one content block belongs to one of the two calls that meet here.

 The two are the call before this one, whose own rows stand in the added bytes wherever it left them,
 and this call, whose own rows stand there when the harness writes its message before its hook reads the transcript.
 Every other call's block is another call, which is an entry.

 @param block - content block of a transcript row

 @param toolUseIds - `tool_use_id`s of those two calls

 @returns whether the block is one of the two calls or a result of one

 @example
 ```ts
 blockIsOwnOf({ block: { type: 'tool_use', id: 'toolu_1' }, toolUseIds: ['toolu_0', 'toolu_1'] }); // true
 ```
 */
function blockIsOwnOf({
  block,
  toolUseIds,
}: {
  readonly block: Readonly<Record<string, unknown>>;
  readonly toolUseIds: readonly string[];
},): boolean {
  if (block.type === TOOL_USE_BLOCK_TYPE) {
    if ((typeof block.id) !== 'string')
      return false;
    return toolUseIds.includes(block.id,);
  }
  if (block.type === TOOL_RESULT_BLOCK_TYPE) {
    if ((typeof block.tool_use_id) !== 'string')
      return false;
    return toolUseIds.includes(block.tool_use_id,);
  }
  return false;
}

/**
 Reports whether every block a row holds belongs to one of the two calls that meet here,
 which needs at least one block to be true.

 @param row - parsed transcript row

 @param toolUseIds - `tool_use_id`s of those two calls

 @returns whether the row's content is nothing but those calls and their results

 @example
 ```ts
 blocksAreOwnOf({ row: { message: { content: [{ type: 'tool_result', tool_use_id: 'x' }] } }, toolUseIds: ['x', 'y'] });
 ```
 */
function blocksAreOwnOf({
  row,
  toolUseIds,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly toolUseIds: readonly string[];
},): boolean {
  /**
   The row's content blocks.
   */
  const blocks = contentBlocksOf(row,);
  if (blocks.length === 0)
    return false;
  for (const block of blocks) {
    if (!blockIsOwnOf({
      block,
      toolUseIds,
    },))
      return false;
  }
  return true;
}

/**
 Reports whether one row is the row the assistant wrote for one call:
 an `assistant` row holding that call's `tool_use` block.

 That row is the one the added bytes are read around.
 The previous call's such row opens them when the harness wrote its message after that call's hook read,
 and it stands before them when the harness wrote it before.
 This call's such row stands in them when the harness wrote this call's message before this call's hook read,
 which is what tells the check that the previous call's row is behind it rather than nowhere.

 An `api-request-blob` row carries a message as well,
 and the blob of a request the previous call answered names that call's `tool_use` block too,
 so only an `assistant` row answers this question:
 a request blob stands where no one wrote a message, and reading it as the call's row
 would leave the message's own thinking and sentence to be counted as entries.

 @param row - parsed transcript row

 @param toolUseId - `tool_use_id` of the call

 @returns whether the row is that call's own `tool_use` row

 @example
 ```ts
 rowHoldsTheCallsToolUse({ row: { type: 'assistant', message: { content: [{ type: 'tool_use', id: 'toolu_1' }] } }, toolUseId: 'toolu_1' }); // true
 ```
 */
function rowHoldsTheCallsToolUse({
  row,
  toolUseId,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly toolUseId: string;
},): boolean {
  if (rowFieldOf({
    row,
    field: ROW_KIND_FIELD,
  },) !== ASSISTANT_ROW_TYPE)
    return false;
  for (const block of contentBlocksOf(row,)) {
    if ((block.type === TOOL_USE_BLOCK_TYPE) && (block.id === toolUseId))
      return true;
  }
  return false;
}

/**
 Reports whether a hook record is the record of a hook that ran for one of the two calls that meet here.

 A hook record names the call it ran for,
 and its event says whether it ran around a tool call or somewhere else,
 such as the end of a turn, whose record stands between two calls.
 A record of an asynchronous hook names no call id,
 so it is a call's own when its event is one of the call's and its tool is the call's.

 @param attachment - the attachment a row carries

 @param toolUseIds - `tool_use_id`s of the two calls that meet here

 @param toolName - tool those calls name

 @returns whether the record is of a hook run for one of those calls

 @example
 ```ts
 hookRecordIsForCall({ attachment: { hookEvent: 'PreToolUse', toolUseID: 'x' }, toolUseIds: ['x', 'y'], toolName: 'Bash' });
 ```
 */
function hookRecordIsForCall({
  attachment,
  toolUseIds,
  toolName,
}: {
  readonly attachment: Readonly<Record<string, unknown>>;
  readonly toolUseIds: readonly string[];
  readonly toolName: string;
},): boolean {
  /**
   Event that ran the hook.
   */
  const {hookEvent} = attachment;
  if (((typeof hookEvent) !== 'string') || (!HOOK_EVENTS_FOR_A_CALL.has(hookEvent,)))
    return false;
  if ((typeof attachment.toolUseID) === 'string')
    return toolUseIds.includes(attachment.toolUseID,);
  return (attachment.toolUseID === undefined) && (attachment.toolName === toolName);
}

/**
 Names the kind of a row for a warning, which is its type and,
 where the meaning of the row lives under that type, its sub-kind.

 @param row - parsed transcript row

 @returns the row's kind, as a person classifies it in this module

 @example
 ```ts
 kindNameOf({ type: 'attachment', attachment: { type: 'hook_success' } }); // 'attachment.hook_success'
 ```
 */
function kindNameOf(row: Readonly<Record<string, unknown>>,): string {
  /**
   Row kind, which is the search key of every table here.
   */
  const type = rowFieldOf({
    row,
    field: ROW_KIND_FIELD,
  },);
  if ((typeof type) !== 'string')
    return 'unnamed row';
  if (type === ATTACHMENT_ROW_TYPE) {
    /**
     The attachment the row carries.
     */
    const attachment = attachmentOf(row,);
    /**
     Kind of that attachment, or a word standing for one the row does not name.
     */
    const attachmentType = isReadonlyRecord(attachment,)
      ? attachment[ATTACHMENT_KIND_FIELD]
      : 'unnamed';
    return `${type}.${String(attachmentType,)}`;
  }
  if (type === SYSTEM_ROW_TYPE) {
    /**
     Sub-kind of that system row.
     */
    const subType = rowFieldOf({
      row,
      field: ROW_SUB_KIND_FIELD,
    },);
    return `${type}.${String(subType,)}`;
  }
  return type;
}

/**
 Reports what one attachment row is between the two calls being compared.

 @param row - parsed transcript row

 @param toolUseIds - `tool_use_id`s of the two calls that meet here

 @param toolName - tool those calls name

 @returns whether the row is one of those calls' own, an entry, or a kind not seen before

 @example
 ```ts
 attachmentRowBetweenCalls({ row: { attachment: { type: 'queued_command' } }, toolUseIds: ['x', 'y'], toolName: 'Bash' }); // 'entry'
 ```
 */
function attachmentRowBetweenCalls({
  row,
  toolUseIds,
  toolName,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly toolUseIds: readonly string[];
  readonly toolName: string;
},): RowBetweenCalls {
  /**
   The attachment the row carries.
   */
  const attachment = attachmentOf(row,);
  if (!isReadonlyRecord(attachment,))
    return ROW_BETWEEN_CALLS_UNSEEN;
  /**
   Attachment kind, which says what the row records.
   */
  const attachmentType = attachment[ATTACHMENT_KIND_FIELD];
  if ((typeof attachmentType) !== 'string')
    return ROW_BETWEEN_CALLS_UNSEEN;
  if (HOOK_ATTACHMENT_TYPES.has(attachmentType,)) {
    return hookRecordIsForCall({
      attachment,
      toolUseIds,
      toolName,
    },)
      ? ROW_BETWEEN_CALLS_OWN
      : ROW_BETWEEN_CALLS_ENTRY;
  }
  if (ENTRY_ATTACHMENT_TYPES.has(attachmentType,))
    return ROW_BETWEEN_CALLS_ENTRY;
  return BOOKKEEPING_ATTACHMENT_TYPES.has(attachmentType)
    ? ROW_BETWEEN_CALLS_OWN
    : ROW_BETWEEN_CALLS_UNSEEN;
}

/**
 Reports what one transcript row is between the two calls being compared,
 where those two calls are the one this check judges and the one the thread made before it.

 An entry is one of the six things a person or the harness puts in the conversation:
 a message of a person, a task notification, a queued command,
 a sentence or a thinking block of the assistant,
 another tool call or its result,
 and a record of a hook that ran for something other than the two calls.
 Everything else the harness writes is its own bookkeeping,
 and a kind this module does not know is no entry either.

 Both calls' own rows are no entry, because either one can stand in the added bytes:
 the previous call's message opens them when the harness wrote it after that call's hook read the transcript,
 and this call's own row ends them when the harness wrote it before this call's hook read.

 @param row - parsed transcript row

 @param previousToolUseId - `tool_use_id` of the call the thread made before this one

 @param toolUseId - `tool_use_id` of the call being judged

 @param toolName - tool both calls name

 @returns whether the row is one of the two calls' own, an entry, or a kind not seen before

 @example
 ```ts
 rowBetweenCalls({ row: { type: 'data-flow-records' }, previousToolUseId: 'w', toolUseId: 'x', toolName: 'Bash' }); // 'own'
 ```
 */
function rowBetweenCalls({
  row,
  previousToolUseId,
  toolUseId,
  toolName,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly previousToolUseId: string;
  readonly toolUseId: string;
  readonly toolName: string;
},): RowBetweenCalls {
  /**
   The two calls that meet here, whose own rows are no entry wherever they stand in the added bytes.
   */
  const toolUseIds: readonly string[] = [
    previousToolUseId,
    toolUseId,
  ];
  /**
   Row kind, which decides how the row is read.
   */
  const type = rowFieldOf({
    row,
    field: ROW_KIND_FIELD,
  },);
  if ((typeof type) !== 'string')
    return ROW_BETWEEN_CALLS_UNSEEN;
  if (REQUEST_ROW_TYPES.has(type,))
    return ROW_BETWEEN_CALLS_OWN;
  if (MESSAGE_ROW_TYPES.has(type,)) {
    return blocksAreOwnOf({
      row,
      toolUseIds,
    },)
      ? ROW_BETWEEN_CALLS_OWN
      : ROW_BETWEEN_CALLS_ENTRY;
  }
  if (type === QUEUED_COMMAND_ROW_TYPE)
    return ROW_BETWEEN_CALLS_ENTRY;
  if (type === ATTACHMENT_ROW_TYPE) {
    return attachmentRowBetweenCalls({
      row,
      toolUseIds,
      toolName,
    },);
  }
  if (type === SYSTEM_ROW_TYPE) {
    /**
     Sub-kind of a system row, which says what the row records.
     */
    const subType = String(rowFieldOf({
      row,
      field: ROW_SUB_KIND_FIELD,
    },),);    if (ENTRY_SYSTEM_SUBTYPES.has(subType,))
      return ROW_BETWEEN_CALLS_ENTRY;
    return BOOKKEEPING_SYSTEM_SUBTYPES.has(subType,)
      ? ROW_BETWEEN_CALLS_OWN
      : ROW_BETWEEN_CALLS_UNSEEN;
  }
  return BOOKKEEPING_ROW_TYPES.has(type,)
    ? ROW_BETWEEN_CALLS_OWN
    : ROW_BETWEEN_CALLS_UNSEEN;
}

//endregion Rows

export type { RowBetweenCalls, };

export {
  kindNameOf,
  ROW_BETWEEN_CALLS_ENTRY,
  ROW_BETWEEN_CALLS_OWN,
  ROW_BETWEEN_CALLS_UNSEEN,
  rowBetweenCalls,
  rowHoldsTheCallsToolUse,
};
