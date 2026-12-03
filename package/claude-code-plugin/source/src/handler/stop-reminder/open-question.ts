/**
 Detection of a question tool call that a Code Mode script still holds open.

 In Code Mode a `REPL` call whose script runs past the reply returns `(dispatched #N)` at once,
 and the script runs on. A script that awaits `AskUserQuestion` can therefore still be showing its
 question to the user when the turn ends and this hook runs. A reminder to ask through the question
 tool then repeats what the agent already did. On 2026-12-03 at 09:27:05Z this hook blocked a stop
 with "Ask it with the AskUserQuestion tool" while that tool was showing the agent's three questions.

 Two signals must agree, because neither alone is reliable:

 - the `Stop` event lists a running `code` task, so some script is still running;
 - the transcript shows a script that called the question tool and has not ended.

 The transcript part reads three records that Claude Code writes but does not document, as version
 2.1.335 writes them:

 - the `REPL` tool result `(dispatched #N)`, which ties the call's `tool_use_id` to its eval number;
 - a `data-flow-records` record with an entry naming `AskUserQuestion`, that `tool_use_id` and an
   `inner_call_index`, written when the script calls the tool, before the user answers;
 - a `poll_events` attachment with an envelope whose opening `<event>` tag carries
   `kind="repl-eval"`, the eval number and `status="settled"`, written when the script ends,
   whether the user answered, the script threw, or it reached its wall-clock limit.

 A later receipt whose eval number is not larger also ends a script: eval numbers only grow within one
 REPL context, so a smaller or equal one means the context that ran the script is gone.

 Evidence, limits and the blocking alternative are in
 `doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md`.

 @module
 */

import type {
  BackgroundTask,
  TranscriptContentBlock,
  TranscriptRecord,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  parseRecord,
  UNPARSABLE,
} from './continuation-depth.ts';
import { hasRunningCodeTask, } from './continuation-progress.ts';

//region Record shapes

/**
 Tool name Claude Code records for a question tool call.
 */
const QUESTION_TOOL_NAME = 'AskUserQuestion' as const;

/**
 The whole text of the tool result a `REPL` call returns when its script runs on past the reply.

 Anchored at both ends, as Claude Code's own reader of this receipt is, so a longer result that
 merely mentions a receipt never matches.
 */
const DISPATCH_RECEIPT = /^\(dispatched #(?<evalNumber>\d+)\)$/v;

/**
 Opening tag of a delivered event envelope.

 Anchored at the start and stopped at the first `>`, so the script output in the envelope body is
 never scanned and a tag quoted inside that output never matches.
 */
const ENVELOPE_OPENING_TAG = /^<event\b[^>]*>/v;

/**
 Attribute marking an envelope as the end of a `REPL` script.
 */
const REPL_EVAL_KIND = /\bkind="repl-eval"/v;

/**
 Attribute carrying the eval number of the script an envelope reports on.
 */
const EVAL_NUMBER_ATTRIBUTE = /\beval="(?<evalNumber>\d+)"/v;

/**
 Attribute Claude Code sets once a script has ended, by returning, by throwing or at its limit.
 */
const SETTLED_STATUS = /\bstatus="settled"/v;

/**
 One receipt or end of a script, with the transcript line it came from.
 */
type EvalMark = {
  /**
   Eval number Claude Code gave the script.
   */
  readonly evalNumber: number;

  /**
   Index of the transcript line, oldest first, so marks can be ordered.
   */
  readonly position: number;
};

//endregion Record shapes

//region Record readers

/**
 Cheap pre-filter: only a line holding one of these strings can carry a record this module reads.

 A match is only a candidate; the parsed record is checked field by field, since tool results that
 quote transcripts contain the same strings.

 @param line - raw transcript line

 @returns whether the line could be a receipt, a question call, or a script's end

 @example
 ```ts
 mentionsQuestionEvidence('{"type":"data-flow-records","records":[]}'); // true
 ```
 */
function mentionsQuestionEvidence(line: string,): boolean {
  return line.includes('(dispatched #',)
    || line.includes('"data-flow-records"',)
    || line.includes('"poll_events"',);
}

/**
 Text of a `tool_result` block, whether Claude Code wrote it as a string or as one text block.

 @param block - content block of a user record

 @returns the result text, or an empty string when the block holds anything else

 @example
 ```ts
 toolResultText({ type: 'tool_result', content: '(dispatched #3)' }); // '(dispatched #3)'
 ```
 */
function toolResultText(block: TranscriptContentBlock,): string {
  /**
   Body of the result.
   */
  const { content, } = block;
  if ((typeof content) === 'string')
    return content as string;
  if ((content === undefined) || ((typeof content) === 'string') || (content.length !== 1))
    return '';
  return content[0]?.text ?? '';
}

/**
 Receipts in one record: `REPL` calls whose script ran on past the reply.

 @param record - parsed transcript record

 @returns the `tool_use_id` and eval number of each receipt

 @example
 ```ts
 dispatchReceipts(record); // [{ toolUseId: 'toolu_1', evalNumber: 120 }]
 ```
 */
function dispatchReceipts(record: TranscriptRecord,): readonly { readonly toolUseId: string; readonly evalNumber: number; }[] {
  /**
   Content blocks of the record; a string body holds no tool result.
   */
  const content = record.message?.content;
  if ((record.type !== 'user') || (content === undefined) || ((typeof content) === 'string'))
    return [];
  return (content as readonly TranscriptContentBlock[]).flatMap(function receipt(block,) {
    if ((block.type !== 'tool_result') || ((typeof block.tool_use_id) !== 'string'))
      return [];
    /**
     Eval number in the receipt, absent when the result is anything else.
     */
    const evalNumber = DISPATCH_RECEIPT.exec(toolResultText(block,),)?.groups?.evalNumber;
    return (evalNumber === undefined)
      ? []
      : [{
        toolUseId: block.tool_use_id as string,
        evalNumber: Number(evalNumber,),
      },];
  },);
}

/**
 `REPL` calls whose script called the question tool, named in one `data-flow-records` record.

 Only entries with an `inner_call_index` count: that index is what marks a call made from inside a
 script, while a question asked directly keeps the turn open and cannot be pending at a stop.

 @param record - parsed transcript record

 @returns the `tool_use_id` of each `REPL` call that asked a question

 @example
 ```ts
 questionHosts({ type: 'data-flow-records', records: [{ tool_name: 'AskUserQuestion', tool_use_id: 't', inner_call_index: 0 }] }); // ['t']
 ```
 */
function questionHosts(record: TranscriptRecord,): readonly string[] {
  if (record.type !== 'data-flow-records')
    return [];
  return (record.records ?? []).flatMap(function host(entry,) {
    /**
     Identifier of the `REPL` call that made this inner call.
     */
    const toolUseId = entry['tool_use_id'];
    return ((entry['tool_name'] === QUESTION_TOOL_NAME)
        && ((typeof toolUseId) === 'string')
        && ((typeof entry['inner_call_index']) === 'number'))
      ? [toolUseId as string,]
      : [];
  },);
}

/**
 Eval numbers of the scripts one `poll_events` attachment reports as ended.

 @param record - parsed transcript record

 @returns eval number of each ended script the attachment delivers

 @example
 ```ts
 settledEvalNumbers(record); // [120]
 ```
 */
function settledEvalNumbers(record: TranscriptRecord,): readonly number[] {
  if ((record.type !== 'attachment') || (record.attachment?.type !== 'poll_events'))
    return [];
  return (record.attachment.envelopes ?? []).flatMap(function settled(envelope,) {
    if ((typeof envelope) !== 'string')
      return [];
    /**
     Opening tag of the envelope, or `undefined` when it does not open with one.
     */
    const tag = ENVELOPE_OPENING_TAG.exec(envelope as string,)?.[0];
    if ((tag === undefined) || (!REPL_EVAL_KIND.test(tag,)) || (!SETTLED_STATUS.test(tag,)))
      return [];
    /**
     Eval number the tag names.
     */
    const evalNumber = EVAL_NUMBER_ATTRIBUTE.exec(tag,)?.groups?.evalNumber;
    return (evalNumber === undefined) ? [] : [Number(evalNumber,),];
  },);
}

//endregion Record readers

//region Detection

/**
 Reports whether a Code Mode script is still holding a question tool call open.

 Reads the transcript oldest first in one pass, collecting receipts, question calls and script ends,
 then asks of each question call whether its script has ended since its receipt. The tail this reads
 is bounded by the transcript reader, so the comparisons after the pass stay small.

 A question call whose receipt is not in the tail is skipped: a compaction writes the whole ledger
 again, naming question calls whose scripts ended long before, and without the receipt nothing ties
 them to a script that could still run.

 @param transcriptLines - transcript tail, oldest first

 @param backgroundTasks - `background_tasks` from the `Stop` event

 @returns whether a question tool call is open, so the user already has the question in front of them

 @example
 ```ts
 hasOpenQuestionTool({ transcriptLines: lines, backgroundTasks: [{ id: 'c', type: 'code', status: 'running' }] });
 ```
 */
function hasOpenQuestionTool(
  {
    transcriptLines,
    backgroundTasks = [],
  }: {
    readonly transcriptLines: readonly string[];
    readonly backgroundTasks?: readonly BackgroundTask[];
  },
): boolean {
  if (!hasRunningCodeTask(backgroundTasks,))
    return false;

  /**
   Latest receipt per `REPL` call.
   */
  const receiptByCall = new Map<string, EvalMark>();
  /**
   Every receipt in order, for spotting a REPL context that started over.
   */
  const receipts: EvalMark[] = [];
  /**
   `REPL` calls whose script called the question tool.
   */
  const hosts = new Set<string>();
  /**
   Latest end seen per eval number.
   */
  const lastEndByEval = new Map<number, number>();

  for (let position = 0; position < transcriptLines.length; position++) {
    /**
     Raw line under inspection.
     */
    const line = transcriptLines[position] ?? '';
    if (!mentionsQuestionEvidence(line,))
      continue;
    /**
     Parsed record, or the sentinel for an unreadable line.
     */
    const record = parseRecord(line,);
    if (record === UNPARSABLE)
      continue;
    for (const { toolUseId, evalNumber, } of dispatchReceipts(record,)) {
      /**
       This receipt, placed in the transcript.
       */
      const mark = {
        evalNumber,
        position,
      };
      receiptByCall.set(toolUseId, mark,);
      receipts.push(mark,);
    }
    for (const toolUseId of questionHosts(record,))
      hosts.add(toolUseId,);
    for (const evalNumber of settledEvalNumbers(record,))
      lastEndByEval.set(evalNumber, position,);
  }

  return [...hosts,].some(function stillOpen(toolUseId,) {
    /**
     Receipt of the `REPL` call that asked, if the tail holds it.
     */
    const receipt = receiptByCall.get(toolUseId,);
    if (receipt === undefined)
      return false;
    if ((lastEndByEval.get(receipt.evalNumber,) ?? -1) > receipt.position)
      return false;
    return !receipts.some(function contextStartedOver(later,) {
      return (later.position > receipt.position) && (later.evalNumber <= receipt.evalNumber);
    },);
  },);
}

//endregion Detection

export {
  hasOpenQuestionTool,
  QUESTION_TOOL_NAME,
};
