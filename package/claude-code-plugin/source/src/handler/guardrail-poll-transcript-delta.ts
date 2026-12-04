/**
 Reads what a transcript gained between a thread's previous tool call and this one,
 and tells whether any of it is an entry between the two.

 Only the bytes added since the previous call are read, never more than {@link DELTA_MAX_BYTES},
 so a transcript of any size costs the same, a 3.98 GB one included.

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

//endregion Constants

//region Types

/**
 What one line of the added bytes is, and which kind it holds when that kind is new to this check.
 */
type LineBetweenCalls = {
  /**
   Whether the line is the call's own, an entry, or a kind this check has never seen.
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
   Whether nothing, or nothing but the first call's own rows, was added.
   */
  readonly everyRowIsTheCallsOwn: boolean;

  /**
   Kinds of rows this check has never seen, which are no entry and are warned about once each.
   */
  readonly unseenKinds: readonly string[];
};

//endregion Types

//region Lines

/**
 Reports what one line of the added bytes is between the two calls being compared.

 @param line - one line of the bytes added since the previous call

 @param toolUseId - `tool_use_id` of the call being judged

 @param toolName - tool the call being judged names

 @returns whether the line is the call's own, an entry, or holds a kind not seen before, and that kind's name

 @example
 ```ts
 lineBetweenCalls({ line: '{"type":"api-request"}', toolUseId: 'toolu_1', toolName: 'Bash' }).verdict; // 'own'
 ```
 */
function lineBetweenCalls({
  line,
  toolUseId,
  toolName,
}: {
  readonly line: string;
  readonly toolUseId: string;
  readonly toolName: string;
},): LineBetweenCalls {
  try {
    /**
     The line's parsed row, which the check narrows.
     */
    const parsed: unknown = JSON.parse(line,);
    if (!isReadonlyRecord(parsed,)) {
      return {
        verdict: ROW_BETWEEN_CALLS_ENTRY,
        kind: '',
      };
    }
    /**
     What the row is between the two calls.
     */
    const verdict = rowBetweenCalls({
      row: parsed,
      toolUseId,
      toolName,
    },);
    return {
      verdict,
      kind: (verdict === ROW_BETWEEN_CALLS_UNSEEN)
        ? kindNameOf(parsed,)
        : '',
    };
  } catch (error) {
    // A line that cannot be parsed is not proven to be the call's own row, so its call goes through.
    loggerForDelta.debug(`a transcript line is not read as the call's own: ${String(error,)}`,);
    return {
      verdict: ROW_BETWEEN_CALLS_ENTRY,
      kind: '',
    };
  }
}

//endregion Lines

//region Delta

/**
 Reads what was added to a transcript between two calls, and reports whether any of it is an entry.

 A line that is not JSON is answered as an entry,
 which lets the call through:
 a range that starts inside a row, or a row whose write is half done, is never read as the call's own.

 @param transcript - transcript file path

 @param fromByte - first added byte

 @param toByte - end of the added bytes, at most {@link DELTA_MAX_BYTES} past `fromByte`

 @param toolUseId - `tool_use_id` of the call whose rows may stand there

 @param toolName - tool that call names

 @returns whether nothing but that call's own rows is there, and every kind seen that this check does not know

 @example
 ```ts
 await rowsBetweenCalls({ transcript: '/s.jsonl', fromByte: 10, toByte: 900, toolUseId: 'toolu_1', toolName: 'Bash' });
 ```
 */
async function rowsBetweenCalls({
  transcript,
  fromByte,
  toByte,
  toolUseId,
  toolName,
}: {
  readonly transcript: string;
  readonly fromByte: number;
  readonly toByte: number;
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
  for (const line of buffer.toString('utf8',)
    .split('\n',)) {
    if (line === '')
      continue;
    /**
     What the line is between the two calls.
     */
    const {
      verdict,
      kind,
    } = lineBetweenCalls({
      line,
      toolUseId,
      toolName,
    },);
    if (verdict === ROW_BETWEEN_CALLS_ENTRY) {
      return {
        everyRowIsTheCallsOwn: false,
        unseenKinds,
      };
    }
    if ((verdict === ROW_BETWEEN_CALLS_UNSEEN) && (!unseenKinds.includes(kind,)))
      unseenKinds.push(kind,);
  }
  return {
    everyRowIsTheCallsOwn: true,
    unseenKinds,
  };
}

//endregion Delta

export {
  DELTA_MAX_BYTES,
  rowsBetweenCalls,
};
