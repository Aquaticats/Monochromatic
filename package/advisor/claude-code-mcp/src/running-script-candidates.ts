/**
 Pure record scan for running REPL scripts whose script text names the advisor
 tool, used by the script-call finder.

 @module
 */

import type {
  AssistantRecord,
  KnownSessionRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants

/**
 MCP tool name a Code Mode script uses to call the advisor, as real Claude Code
 transcripts recorded it.
 */
const ADVISOR_SCRIPT_TOOL_NAME = 'mcp__advisor__advisor';

/**
 Sentinel returned when a record timestamp is missing or unparseable.
 */
const NO_TIMESTAMP: unique symbol = Symbol('record carries no parseable timestamp',);

//endregion Constants

//region Types

/**
 One running REPL script whose script text names the advisor tool.
 */
type RunningScriptCandidate = Readonly<{
  /**
   Complete assistant record holding the REPL tool_use block.
   */
  readonly scriptRecord: AssistantRecord;
  /**
   Tool-call id of the REPL tool_use block.
   */
  readonly scriptToolUseId: string;
  /**
   Script text from the tool_use input's `code` field.
   */
  readonly scriptCode: string;
  /**
   Assistant record timestamp in milliseconds when parseable.
   */
  readonly scriptTimestampMs?: number;
  /**
   Matching `call-started` timestamp in milliseconds for a main file when parseable.
   */
  readonly callStartedTimestampMs?: number;
}>;

/**
 Result of scanning one window's records for running advisor scripts.
 */
type ScriptCandidateScan = Readonly<{
  /**
   Running scripts found in file order.
   */
  readonly candidates: readonly RunningScriptCandidate[];
}>;

//endregion Types

//region Helpers

/**
 Parses an optional record timestamp field.

 @param value - raw timestamp field

 @returns milliseconds or the absent sentinel

 @example
 ```ts
 timestampMsOf({ value: '2026-12-25T00:00:00.000Z' });
 ```
 */
function timestampMsOf({
  value,
}: {
  readonly value: unknown;
},): number | typeof NO_TIMESTAMP {
  if ((typeof value) !== 'string') return NO_TIMESTAMP;
  /**
   Parsed milliseconds.
   */
  const parsed = Date.parse(value,);
  return Number.isFinite(parsed,) ? parsed : NO_TIMESTAMP;
}

/**
 Reports whether text contains one decimal integer not adjacent to another digit.

 @param text - text to search

 @param digits - decimal digits without sign

 @returns whether a standalone occurrence exists

 @example
 ```ts
 containsStandaloneInteger({ text: 'id 42 done', digits: '42' }); // true
 ```
 */
function containsStandaloneInteger({
  text,
  digits,
}: {
  readonly text: string;
  readonly digits: string;
},): boolean {
  if (digits.length === 0) return false;
  /**
   Search offset for the next candidate occurrence.
   */
  /* oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- one advancing search offset keeps this scan linear. */
  let from = 0;
  for (;;) {
    /**
     Index of the next occurrence.
     */
    const index = text.indexOf(
      digits,
      from,
    );
    /**
     Whether the digits are absent.
     */
    const absent = index === -1;
    if (absent) return false;
    /**
     Character immediately before the match, when any.
     */
    const before = index > 0 ? text.charAt(index - 1,) : '';
    /**
     Character immediately after the match, when any.
     */
    const after = text.charAt(index + digits.length,);
    /**
     Whether the character before the match is not a digit.
     */
    /**
     Whether the before character is empty.
     */
    const beforeEmpty = before === '';
    /**
     Whether the before character is a digit.
     */
    const beforeDigit = (before >= '0') && (before <= '9');
    /**
     Whether the before character is not a digit.
     */
    const beforeNotDigit = beforeEmpty || (!beforeDigit);
    /**
     Whether the character after the match is not a digit.
     */
    /**
     Whether the after character is empty.
     */
    const afterEmpty = after === '';
    /**
     Whether the after character is a digit.
     */
    const afterDigit = (after >= '0') && (after <= '9');
    /**
     Whether the after character is not a digit.
     */
    const afterNotDigit = afterEmpty || (!afterDigit);
    if (beforeNotDigit && afterNotDigit) return true;
    from = index + 1;
  }
}

/**
 Reports whether one user record delivers a finished eval id in its tool result.

 @param record - known session record

 @param digits - decimal eval id text

 @returns whether a tool result string contains the standalone eval id

 @example
 ```ts
 recordDeliversEvalId({ record, digits: '42' });
 ```
 */
function recordDeliversEvalId({
  record,
  digits,
}: {
  readonly record: KnownSessionRecord;
  readonly digits: string;
},): boolean {
  if (record.type !== 'user') return false;
  /**
   Top-level tool result payload, when it is an object.
   */
  const toolUseResult = isRecord(record.toolUseResult,)
    ? record.toolUseResult
    : {};
  /**
   Result content string from the top-level payload.
   */
  const { content, } = toolUseResult;
  if ((typeof content) === 'string') {
    /**
     Whether the content delivers the eval id.
     */
    const delivered = containsStandaloneInteger({
      text: content,
      digits,
    },);
    if (delivered) return true;
  }
  /**
   User message object.
   */
  const { message, } = record;
  /**
   Message content blocks.
   */
  const blocks = message?.content;
  if (!Array.isArray(blocks,)) return false;
  for (const block of blocks) {
    if (!isRecord(block,)) continue;
    /**
     Block content string.
     */
    const blockContent = block.content;
    if ((typeof blockContent) === 'string') {
      /**
       Whether the block content delivers the eval id.
       */
      const delivered = containsStandaloneInteger({
        text: blockContent,
        digits,
      },);
      if (delivered) return true;
    }
  }
  return false;
}

//endregion Helpers

//region Public API

/**
 Scans known records in one tail window for running REPL scripts whose script
 text names the advisor tool.

 A script's async placeholder result is present before its call starts in real
 transcripts; the script is still running while that placeholder result has no
 later Poll delivery standing for its standalone `evalId`.

 @param records - known records in file order

 @param advisorToolName - MCP tool name the script text must contain

 @param requireCallStarted - whether a matching `call-started` record is required (main file)

 @returns running script candidates in file order

 @example
 ```ts
 runningScriptCandidatesOfRecords({ records, advisorToolName: ADVISOR_SCRIPT_TOOL_NAME, requireCallStarted: false });
 ```
 */
function runningScriptCandidatesOfRecords({
  records,
  advisorToolName,
  requireCallStarted,
}: {
  readonly records: readonly KnownSessionRecord[];
  readonly advisorToolName: string;
  readonly requireCallStarted: boolean;
},): ScriptCandidateScan {
  /**
   REPL script records keyed by their tool-call id, in file order.
   */
  const scripts = new Map<string, {
    readonly record: AssistantRecord;
    readonly code: string;
    readonly timestampMs: number | typeof NO_TIMESTAMP;
  }>();
  /**
   `call-started` timestamp by tool-call id.
   */
  const callStarted = new Map<string, number | typeof NO_TIMESTAMP>();
  for (const record of records) {
    if (record.type === 'call-started') {
      /**
       Tool-call id field of this call-started record.
       */
      const { toolUseId, } = record;
      if (((typeof toolUseId) === 'string') && (toolUseId.length > 0)) {
        callStarted.set(
          toolUseId,
          timestampMsOf({ value: record.timestamp, },),
        );
      }
      continue;
    }
    if (record.type !== 'assistant') continue;
    /**
     Assistant message body.
     */
    const message = record.message;
    /**
     Assistant message content blocks.
     */
    const content = message?.content;
    if (!Array.isArray(content,)) continue;
    for (const block of content) {
      if (!isRecord(block,)) continue;
      /**
       Block type and name fields.
       */
      const {
        type: blockType,
        name: blockName,
        id: blockId,
      } = block;
      if (blockType !== 'tool_use') continue;
      if (blockName !== 'REPL') continue;
      if ((typeof blockId) !== 'string') continue;
      /**
       Tool input object carrying the script text.
       */
      const { input, } = block;
      if (!isRecord(input,)) continue;
      /**
       Script text of this REPL tool call.
       */
      const { code, } = input;
      if ((typeof code) !== 'string') continue;
      if (!code.includes(advisorToolName,)) continue;
      scripts.set(
        blockId,
        {
          record,
          code,
          timestampMs: timestampMsOf({ value: record.timestamp, },),
        },
      );
    }
  }
  if (scripts.size === 0) return { candidates: [], };
  /**
   Script result state keyed by tool-call id.
   */
  const results = new Map<string, {
    readonly index: number;
    readonly placeholder: boolean;
    readonly evalIdDigits?: string;
  }>();
  for (let index = 0; index < records.length; index += 1) {
    /**
     Current record in file order.
     */
    const record = records[index];
    if (record?.type !== 'user') continue;
    /**
     User message body.
     */
    const message = record.message;
    /**
     User message content blocks.
     */
    const blocks = message?.content;
    if (!Array.isArray(blocks,)) continue;
    for (const block of blocks) {
      if (!isRecord(block,)) continue;
      /**
       Block type and tool result id.
       */
      const {
        type: blockType,
        tool_use_id: toolUseId,
      } = block;
      if (blockType !== 'tool_result') continue;
      if ((typeof toolUseId) !== 'string') continue;
      if (!scripts.has(toolUseId,)) continue;
      /**
       Top-level tool result payload, when it is an object.
       */
      const toolUseResult = isRecord(record.toolUseResult,)
        ? record.toolUseResult
        : {};
      /**
       Whether the result is the async placeholder a running script returns immediately.
       */
      const placeholder = toolUseResult.asyncDispatched === true;
      /**
       Eval id of an async placeholder result.
       */
      const { evalId, } = toolUseResult;
      results.set(
        toolUseId,
        {
          index,
          placeholder,
          ...(((typeof evalId) === 'number') ? { evalIdDigits: String(evalId,), } : {}),
        },
      );
    }
  }
  /**
   Running script candidates in file order.
   */
  const candidates: RunningScriptCandidate[] = [];
  for (const [scriptToolUseId, script,] of scripts) {
    /**
     Result state of this script, when one is in the window.
     */
    const result = results.get(scriptToolUseId,);
    if (result !== undefined) {
      if (!result.placeholder) continue;
      /**
       Whether a later record delivered this script's eval id, proving it finished.
       */
      let finished = false;
      if (result.evalIdDigits !== undefined) {
        for (let index = result.index + 1; index < records.length; index += 1) {
          /**
           Later record checked for eval id delivery.
           */
          const later = records[index];
          if (later !== undefined) {
            /**
             Whether this later record delivers the eval id.
             */
            const delivered = recordDeliversEvalId({
              record: later,
              digits: result.evalIdDigits,
            },);
            if (delivered) {
              finished = true;
              break;
            }
          }
        }
      }
      if (finished) continue;
    }
    if (requireCallStarted && (!callStarted.has(scriptToolUseId,))) continue;
    /**
     Matching main call-started timestamp, when present.
     */
    const callStartedTimestampMs = callStarted.get(scriptToolUseId,);
    candidates.push({
      scriptRecord: script.record,
      scriptToolUseId,
      scriptCode: script.code,
      ...(script.timestampMs === NO_TIMESTAMP ? {} : { scriptTimestampMs: script.timestampMs, }),
      ...((callStartedTimestampMs === undefined) || (callStartedTimestampMs === NO_TIMESTAMP)
        ? {}
        : { callStartedTimestampMs, }),
    },);
  }
  return { candidates, };
}

//endregion Public API

export type {
  RunningScriptCandidate,
  ScriptCandidateScan,
};
export {
  ADVISOR_SCRIPT_TOOL_NAME,
  containsStandaloneInteger,
  runningScriptCandidatesOfRecords,
  timestampMsOf,
};
