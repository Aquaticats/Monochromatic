/**
 Reads what a transcript gained between a thread's previous tool call and this one,
 and tells whether any of it is an entry between the two.

 Only the bytes added since the previous call are read, never more than {@link DELTA_MAX_BYTES},
 so a transcript of any size costs the same, a 3.98 GB one included.

 Where the previous call's own `tool_use` row stands decides what the added bytes are.
 A live session of Claude Code 2.1.335 was measured on 2026-12-03 to write a call's own message after that call's
 `PreToolUse` hook read the transcript,
 so the added bytes begin with that message:
 its thinking block, its sentence, then the call.
 Everything before the call's own row therefore belongs to that call's message and is no entry,
 and only what stands after it can be one.
 A harness that wrote the message before the hook read leaves that row behind the added bytes,
 and then every added row is judged by its kind.
 This call's own row is no entry in either order:
 it stands in the added bytes exactly when the harness wrote this call's message before this call's hook read.

 Which rows are an entry is {@link rowBetweenCalls}'s question, not this module's:
 a row kind this check has never seen is no entry, and it is answered as an unseen kind
 so the caller can have a person classify it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { open, } from 'node:fs/promises';

import { isReadonlyRecord, } from './guardrail-file-change.ts';
import {
  kindNameOf,
  ROW_BETWEEN_CALLS_ENTRY,
  ROW_BETWEEN_CALLS_UNSEEN,
  type RowBetweenCalls,
  rowBetweenCalls,
  rowHoldsTheCallsToolUse,
} from './guardrail-poll-row-kinds.ts';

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
 and the 2026-12-02 round's 46-transcript sample saw 30,369 bytes over 257 pairs.
 262,144 is the next power of two above the larger of the two,
 and a larger gap is read as something besides the call's own rows, so its call goes through.
 */
const DELTA_MAX_BYTES = 262_144;

/**
 Position `findIndex` answers when the row it looks for stands in none of the rows it reads.
 */
const NO_POSITION = -1;

//endregion Constants

//region Types

/**
 Where the previous call's own `tool_use` row stands when this call's hook reads the transcript.
 */
type PreviousCallRowStanding = 'in-the-added-bytes' | 'before-the-added-bytes' | 'in-neither-place';

/**
 What one row of the added bytes is, and which kind it holds when that kind is new to this check.
 */
type RowBetweenCallsLine = {
  /**
   Whether the row is one of the two calls' own, an entry, or a kind this check has never seen.
   */
  readonly verdict: RowBetweenCalls;

  /**
   Kind of the row, named for a warning; empty when the line is not a row of a kind to warn about.
   */
  readonly kind: string;
};

/**
 What one read of the bytes added between two calls found.
 */
type RowsBetweenCalls = {
  /**
   Whether nothing, or nothing but the two calls' own rows, was added.
   */
  readonly everyRowIsTheCallsOwn: boolean;

  /**
   Kinds of rows this check has never seen, which are no entry and are warned about once each.
   */
  readonly unseenKinds: readonly string[];

  /**
   Where the previous call's own `tool_use` row stands, absent when no byte was added between the two calls,
   which is a state the question does not arise in.
   */
  readonly previousCallRowStanding?: PreviousCallRowStanding;
};

//endregion Types

//region Rows

/**
 Reads one line of the added bytes as a transcript row.

 @param line - one line of the bytes added since the previous call

 @returns the line's row

 @throws when the line does not hold a JSON object

 @example
 ```ts
 rowOfLine('{"type":"api-request"}'); // { type: 'api-request' }
 ```
 */
function rowOfLine(line: string,): Readonly<Record<string, unknown>> {
  /**
   The line's parsed value, which the check narrows.
   */
  const parsed: unknown = JSON.parse(line,);
  if (!isReadonlyRecord(parsed,))
    throw new TypeError('a transcript line does not hold a row',);
  return parsed;
}

/**
 Says where the previous call's own `tool_use` row stands, from the two questions the added bytes answer.

 @param previousCallRowIsHere - whether that row stands in the added bytes

 @param ownCallRowIsHere - whether this call's own row stands in them

 @returns where the previous call's own row stands

 @example
 ```ts
 standingOf({ previousCallRowIsHere: false, ownCallRowIsHere: false }); // 'in-neither-place'
 ```
 */
function standingOf({
  previousCallRowIsHere,
  ownCallRowIsHere,
}: {
  readonly previousCallRowIsHere: boolean;
  readonly ownCallRowIsHere: boolean;
},): PreviousCallRowStanding {
  if (previousCallRowIsHere)
    return 'in-the-added-bytes';
  if (ownCallRowIsHere)
    return 'before-the-added-bytes';
  return 'in-neither-place';
}

/**
 Reports what one row of the added bytes is between the two calls being compared.

 @param row - one row of the bytes added since the previous call

 @param previousToolUseId - `tool_use_id` of the call the thread made before this one

 @param toolUseId - `tool_use_id` of the call being judged

 @param toolName - tool both calls name

 @returns whether the row is one of the two calls' own, an entry, or holds a kind not seen before, and that kind's name

 @example
 ```ts
 betweenCallsOf({ row: { type: 'api-request' }, previousToolUseId: 'toolu_0', toolUseId: 'toolu_1', toolName: 'Bash' }).verdict; // 'own'
 ```
 */
function betweenCallsOf({
  row,
  previousToolUseId,
  toolUseId,
  toolName,
}: {
  readonly row: Readonly<Record<string, unknown>>;
  readonly previousToolUseId: string;
  readonly toolUseId: string;
  readonly toolName: string;
},): RowBetweenCallsLine {
  /**
   What the row is between the two calls.
   */
  const verdict = rowBetweenCalls({
    row,
    previousToolUseId,
    toolUseId,
    toolName,
  },);
  return {
    verdict,
    kind: (verdict === ROW_BETWEEN_CALLS_UNSEEN)
      ? kindNameOf(row,)
      : '',
  };
}

//endregion Rows

//region Delta

/**
 Reads what was added to a transcript between two calls, and reports whether any of it is an entry.

 A line that is not JSON is answered as an entry,
 which lets the call through:
 a range that starts inside a row, or a row whose write is half done, is never read as a call's own.

 Every row before the previous call's own `tool_use` row belongs to that call's message and is no entry,
 and so does this call's own row wherever it stands.
 Both are found by the ids the record and the hook input hold.
 A row that stands before the previous call's own row is not classified at all,
 so a kind this check has never seen is warned about only where it could have been an entry.

 @param transcript - transcript file path

 @param fromByte - first added byte

 @param toByte - end of the added bytes, at most {@link DELTA_MAX_BYTES} past `fromByte`

 @param previousToolUseId - `tool_use_id` of the call the thread made before this one, which the record holds

 @param toolUseId - `tool_use_id` of the call being judged

 @param toolName - tool both calls name

 @returns whether nothing but the two calls' own rows is there, every kind seen that this check does not know,
 and where the previous call's own row stands

 @example
 ```ts
 await rowsBetweenCalls({ transcript: '/s.jsonl', fromByte: 10, toByte: 900, previousToolUseId: 'toolu_0', toolUseId: 'toolu_1', toolName: 'Bash' });
 ```
 */
async function rowsBetweenCalls({
  transcript,
  fromByte,
  toByte,
  previousToolUseId,
  toolUseId,
  toolName,
}: {
  readonly transcript: string;
  readonly fromByte: number;
  readonly toByte: number;
  readonly previousToolUseId: string;
  readonly toolUseId: string;
  readonly toolName: string;
},): Promise<RowsBetweenCalls> {
  /**
   Kinds this read has never seen, in the order the added bytes name them.
   */
  const unseenKinds: string[] = [];
  if (toByte === fromByte) {
    return {
      everyRowIsTheCallsOwn: true,
      unseenKinds,
    };
  }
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
  /**
   Rows the added bytes hold, in the order the file holds them.
   */
  const rows: Readonly<Record<string, unknown>>[] = [];
  for (const line of buffer.toString('utf8',)
    .split('\n',)) {
    if (line === '')
      continue;
    try {
      rows.push(rowOfLine(line,),);
    } catch (error) {
      // A line that cannot be read as a row is not proven to be a call's own, so its call goes through.
      loggerForDelta.debug(`a transcript line is not read as a row: ${String(error,)}`,);
      return {
        everyRowIsTheCallsOwn: false,
        unseenKinds,
      };
    }
  }
  /**
   Position of the previous call's own row among them.
   */
  const previousCallRow = rows.findIndex(function isThePreviousCallsRow(row: Readonly<Record<string, unknown>>,): boolean {
    return rowHoldsTheCallsToolUse({
      row,
      toolUseId: previousToolUseId,
    },);
  },);
  /**
   Whether that row stands in these bytes at all.
   */
  const previousCallRowIsHere = previousCallRow !== NO_POSITION;
  /**
   Whether this call's own row stands in them,
   which proves the harness wrote each call's message before its hook read the transcript.
   */
  const ownCallRowIsHere = rows.some(function isThisCallsRow(row: Readonly<Record<string, unknown>>,): boolean {
    return rowHoldsTheCallsToolUse({
      row,
      toolUseId,
    },);
  },);
  /**
   Where the previous call's own row stands.
   This call's own row in the same bytes proves the harness wrote messages before its hooks,
   so a previous call's row missing from them stands behind them.
   */
  const previousCallRowStanding = standingOf({
    previousCallRowIsHere,
    ownCallRowIsHere,
  },);
  /**
   Rows the entry lists judge: those after the previous call's own row,
   or all of them when that row stands behind the added bytes and none of them can be its message.
   */
  const judgedRows = previousCallRowIsHere
    ? rows.slice(previousCallRow + 1,)
    : rows;
  for (const row of judgedRows) {
    /**
     What the row is between the two calls.
     */
    const {
      verdict,
      kind,
    } = betweenCallsOf({
      row,
      previousToolUseId,
      toolUseId,
      toolName,
    },);
    if (verdict === ROW_BETWEEN_CALLS_ENTRY) {
      return {
        everyRowIsTheCallsOwn: false,
        unseenKinds,
        previousCallRowStanding,
      };
    }
    if ((verdict === ROW_BETWEEN_CALLS_UNSEEN) && (!unseenKinds.includes(kind,)))
      unseenKinds.push(kind,);
  }
  return {
    everyRowIsTheCallsOwn: true,
    unseenKinds,
    previousCallRowStanding,
  };
}

//endregion Delta

export type { PreviousCallRowStanding, };

export {
  DELTA_MAX_BYTES,
  rowsBetweenCalls,
};
