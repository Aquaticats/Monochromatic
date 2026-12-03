/**
 Reads what a transcript gained between a thread's previous tool call and this one,
 and tells whether all of it belongs to the previous call.

 Only the bytes added since the previous call are read, never more than {@link DELTA_MAX_BYTES},
 so a transcript of any size costs the same.

 @module
 */

import { open, } from 'node:fs/promises';

/**
 Most bytes of added transcript the check reads.
 Measured on 2026-12-02 in the tails of the five transcripts changed since noon:
 6,049 pairs of identical consecutive calls had only the first call's own rows between them,
 at most 177,291 bytes (median 914).
 More added bytes than this means something besides the call's own rows was written.
 */
const DELTA_MAX_BYTES = 262_144;

/**
 Content blocks of a transcript row, empty when the row has none.

 @param row - parsed transcript row

 @returns the blocks of the row's message content

 @example
 ```ts
 blocksOf({ message: { content: [{ type: 'text' }] } });
 ```
 */
function blocksOf(row: unknown,): readonly { readonly type?: unknown; readonly id?: unknown; readonly tool_use_id?: unknown; }[] {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- rows are JSON written by Claude Code; the shape is probed below
  const content = (row as { readonly message?: { readonly content?: unknown; }; } | null)?.message?.content;
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- each block is probed field by field by the callers
  return Array.isArray(content,) ? content as never : [];
}

/**
 Tells whether a row is one of a call's own two rows:
 its tool_use row, or the row carrying only its result.

 @param row - parsed transcript row
 @param toolUseId - `tool_use_id` of the call
 @param toolUseId.row - row
 @param toolUseId.toolUseId - id

 @returns true for the call's own rows

 @example
 ```ts
 isOwnRow({ row, toolUseId: 'toolu_1' });
 ```
 */
function isOwnRow(
  { row, toolUseId, }: { readonly row: unknown; readonly toolUseId: string; },
): boolean {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- probing the row's type field
  const type = (row as { readonly type?: unknown; } | null)?.type;
  const blocks = blocksOf(row,);
  if (blocks.length === 0)
    return false;
  if (type === 'assistant')
    return blocks.every((block,) => block.type === 'tool_use' && block.id === toolUseId,);
  if (type === 'user')
    return blocks.every((block,) => block.type === 'tool_result' && block.tool_use_id === toolUseId,);
  return false;
}

/**
 Tells whether every row added to a transcript in a byte range is one of a call's own rows.

 @param range - transcript, byte range, and the call whose rows are allowed
 @param range.transcript - transcript file path
 @param range.fromByte - first added byte
 @param range.toByte - end of the added bytes, at most {@link DELTA_MAX_BYTES} past `fromByte`
 @param range.toolUseId - `tool_use_id` of the call whose rows may stand there

 @returns true when nothing but the call's own rows (or nothing at all) was added

 @throws {SyntaxError} when an added line is not JSON, for example a range that starts inside a row

 @example
 ```ts
 await onlyOwnRowsAdded({ transcript: '/s.jsonl', fromByte: 10, toByte: 900, toolUseId: 'toolu_1' });
 ```
 */
async function onlyOwnRowsAdded(
  { transcript, fromByte, toByte, toolUseId, }: {
    readonly transcript: string;
    readonly fromByte: number;
    readonly toByte: number;
    readonly toolUseId: string;
  },
): Promise<boolean> {
  if (toByte === fromByte)
    return true;
  await using handle = await open(transcript, 'r',);
  const buffer = Buffer.alloc(toByte - fromByte,);
  await handle.read(buffer, 0, buffer.length, fromByte,);
  return buffer.toString('utf8',)
    .split('\n',)
    .filter((line,) => line !== '',)
    // oxlint-disable-next-line typescript/no-unsafe-return -- JSON rows are probed field by field in isOwnRow
    .every((line,) => isOwnRow({ row: JSON.parse(line,), toolUseId, },),);
}

export {
  DELTA_MAX_BYTES,
  onlyOwnRowsAdded,
};
