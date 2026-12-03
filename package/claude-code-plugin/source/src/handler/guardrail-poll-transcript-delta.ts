/**
 Reads what a transcript gained between a thread's previous tool call and this one,
 and tells whether all of it belongs to that call.

 Only the bytes added since the previous call are read, never more than {@link DELTA_MAX_BYTES},
 so a transcript of any size costs the same, a 3.98 GB one included.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { open, } from 'node:fs/promises';

import { isReadonlyRecord, } from './guardrail-file-change.ts';

//region Constants

/**
 Module logger, so a line that cannot be parsed leaves its reason at debug level.
 */
const loggerForDelta = tagged({ tag: 'guardrail-poll-delta', },);

/**
 Most bytes of added transcript this check reads.

 Set by two measurements of this machine's transcripts on 2026-12-02,
 each of pairs of identical consecutive calls whose only rows between belong to the first call:
 the first writer's five-transcript sample saw a largest gap of 177,291 bytes over 6,049 pairs,
 and this round's 46-transcript sample saw 30,369 bytes over 257 pairs.
 262,144 is the next power of two above the larger of the two,
 and a larger gap is read as something besides the call's own rows, so its call goes through.
 */
const DELTA_MAX_BYTES = 262_144;

/**
 Row types that record the model request itself, which holds no message and no entry.
 */
const REQUEST_ROW_TYPES: ReadonlySet<string> = new Set([
  'api-request',
  'api-request-shape',
],);

/**
 Row type whose content is one message the request carried.
 */
const REQUEST_MESSAGE_ROW_TYPE = 'api-request-blob';

/**
 Row type carrying a message of the conversation.
 */
const ASSISTANT_ROW_TYPE = 'assistant';

/**
 Row type carrying a tool's result.
 */
const USER_ROW_TYPE = 'user';

/**
 Row type carrying a harness record, such as one hook run.
 */
const ATTACHMENT_ROW_TYPE = 'attachment';

/**
 Hook events whose records belong to the tool call they name.
 */
const HOOK_EVENTS_FOR_A_CALL: ReadonlySet<string> = new Set([
  'PreToolUse',
  'PostToolUse',
],);

/**
 Field of a transcript row that names its kind.
 */
const ROW_KIND_FIELD = 'type';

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
 Reports whether one content block is the given call's own.

 @param block - content block of a transcript row

 @param toolUseId - `tool_use_id` of the call being judged

 @returns whether the block is the call or the call's result

 @example
 ```ts
 blockIsOwnOf({ block: { type: 'tool_use', id: 'toolu_1' }, toolUseId: 'toolu_1' }); // true
 ```
 */
function blockIsOwnOf({
  block,
  toolUseId,
}: {
  readonly block: Readonly<Record<string, unknown>>;
  readonly toolUseId: string;
},): boolean {
  if (block.type === TOOL_USE_BLOCK_TYPE)
    return block.id === toolUseId;
  if (block.type === TOOL_RESULT_BLOCK_TYPE)
    return block.tool_use_id === toolUseId;
  return false;
}

/**
 Reports whether every block a row holds is the given call's own,
 which needs at least one block to be true.

 @param row - parsed transcript row

 @param toolUseId - `tool_use_id` of the call being judged

 @returns whether the row's content is nothing but that call and its result

 @example
 ```ts
 blocksAreOwnOf({ row: { message: { content: [{ type: 'tool_result', tool_use_id: 'x' }] } }, toolUseId: 'x' });
 ```
 */
function blocksAreOwnOf({
  row,
  toolUseId,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly toolUseId: string;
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
      toolUseId,
    },))
      return false;
  }
  return true;
}

/**
 Reports whether a row is the record of a hook that ran for the given call.

 A hook record names the call it ran for,
 and its event says whether it ran around a tool call or somewhere else,
 such as the end of a turn, whose record stands between two calls.

 @param row - parsed transcript row

 @param toolUseId - `tool_use_id` of the call being judged

 @returns whether the row records a hook run for that call

 @example
 ```ts
 isHookRecordFor({
   row: { type: 'attachment', attachment: { hookEvent: 'PreToolUse', toolUseID: 'x' } },
   toolUseId: 'x',
 });
 ```
 */
function isHookRecordFor({
  row,
  toolUseId,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly toolUseId: string;
},): boolean {
  /**
   The attachment the row holds.
   */
  const {attachment} = row;
  if (!isReadonlyRecord(attachment,))
    return false;
  /**
   Event that ran the hook.
   */
  const {hookEvent} = attachment;
  if (((typeof hookEvent) !== 'string') || (!HOOK_EVENTS_FOR_A_CALL.has(hookEvent,)))
    return false;
  return attachment.toolUseID === toolUseId;
}

/**
 Reports whether one transcript row belongs to the given tool call rather than standing between calls.

 A call's own rows are the three the owner named on 2026-12-02:
 its own call, its own result, and the records of the hooks that ran for it.
 The harness's own record of the request that carried a message holds no entry of its own
 and is read as part of the call as well;
 a request blob is judged by the blocks it holds,
 so one that carries the assistant's text or thinking is an entry.

 @param row - parsed transcript row

 @param toolUseId - `tool_use_id` of the call being judged

 @returns whether the row is part of that call, and no entry

 @example
 ```ts
 isOwnRowOf({
   row: { type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: 'x' }] } },
   toolUseId: 'x',
 });
 ```
 */
function isOwnRowOf({
  row,
  toolUseId,
}: {
  readonly row: unknown;
  readonly toolUseId: string;
},): boolean {
  if (!isReadonlyRecord(row,))
    return false;
  /**
   Row kind, which decides how its content is read.
   */
  const type = rowFieldOf({
    row,
    field: ROW_KIND_FIELD,
  },);
  if ((typeof type) !== 'string')
    return false;
  if (REQUEST_ROW_TYPES.has(type,))
    return true;
  if (type === REQUEST_MESSAGE_ROW_TYPE)
    return blocksAreOwnOf({
      row,
      toolUseId,
    },);
  if ((type === ASSISTANT_ROW_TYPE) || (type === USER_ROW_TYPE))
    return blocksAreOwnOf({
      row,
      toolUseId,
    },);
  if (type === ATTACHMENT_ROW_TYPE)
    return isHookRecordFor({
      row,
      toolUseId,
    },);
  return false;
}

/**
 Reports whether one transcript line holds a row that belongs to the given call.

 @param line - one line of the bytes added since the previous call

 @param toolUseId - `tool_use_id` of the call being judged

 @returns whether the line is part of that call, and no entry

 @example
 ```ts
 lineIsOwnRowOf({ line: '{"type":"api-request"}', toolUseId: 'toolu_1' }); // true
 ```
 */
function lineIsOwnRowOf({
  line,
  toolUseId,
}: {
  readonly line: string;
  readonly toolUseId: string;
},): boolean {
  try {
    /**
     The line's parsed row, which the check narrows.
     */
    const parsed: unknown = JSON.parse(line,);
    return isOwnRowOf({
      row: parsed,
      toolUseId,
    },);
  } catch (error) {
    // A line that cannot be parsed is not proven to be the call's own row, so its call goes through.
    loggerForDelta.debug(`a transcript line is not read as the call's own: ${String(error,)}`,);
    return false;
  }
}

//endregion Rows

//region Delta

/**
 Reports whether every row added to a transcript in a byte range belongs to one call.

 A line that is not JSON is answered as not belonging to the call,
 which lets the call through:
 a range that starts inside a row, or a row whose write is half done, is never read as the call's own.

 @param transcript - transcript file path

 @param fromByte - first added byte

 @param toByte - end of the added bytes, at most {@link DELTA_MAX_BYTES} past `fromByte`

 @param toolUseId - `tool_use_id` of the call whose rows may stand there

 @returns whether nothing, or nothing but that call's own rows, was added

 @example
 ```ts
 await onlyOwnRowsAdded({ transcript: '/s.jsonl', fromByte: 10, toByte: 900, toolUseId: 'toolu_1' });
 ```
 */
async function onlyOwnRowsAdded({
  transcript,
  fromByte,
  toByte,
  toolUseId,
}: {
  readonly transcript: string;
  readonly fromByte: number;
  readonly toByte: number;
  readonly toolUseId: string;
},): Promise<boolean> {
  if (toByte === fromByte)
    return true;
  /**
   The transcript, held open for the one read this check makes.
   */
  await using handle = await open(
    transcript,
    'r',
  );
  /**
   Buffer holding exactly the added bytes.
   */
  const buffer = Buffer.alloc(toByte - fromByte,);
  await handle.read(
    buffer,
    0,
    buffer.length,
    fromByte,
  );
  for (const line of buffer.toString('utf8',)
    .split('\n',)) {
    if (line === '')
      continue;
    if (!lineIsOwnRowOf({
      line,
      toolUseId,
    },))
      return false;
  }
  return true;
}

//endregion Delta

export {
  DELTA_MAX_BYTES,
  isOwnRowOf,
  onlyOwnRowsAdded,
};
