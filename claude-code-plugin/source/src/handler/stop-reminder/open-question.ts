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
 - an `<event>` tag carrying `kind="repl-eval"`, the eval number and `status="settled"`, written
   when the script ends, whether the user answered, the script threw, or it reached its wall-clock
   limit. It arrives as the content of a `queue-operation` enqueue record, and sometimes also as
   an envelope of a `poll_events` attachment: in the 2026-12-03 incident transcript every one of
   149 queued ends had the queue record, and 105 of them had no `poll_events` copy.

 A later receipt whose eval number is not larger also ends a script: eval numbers only grow within one
 REPL context, so a smaller or equal one means the context that ran the script is gone.

 File order is not time order: a quick script's end can be written before its receipt. An end
 therefore counts when it follows the receipt or the question call, whichever comes first.

 Limit: a script that starts the question tool without awaiting it ends at once, and the answer
 arrives later as late output, so its question reads as closed as soon as the script ends. A real
 session met this on 2026-12-03 at 07:31:25Z; that stop was released for another reason.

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
 Text before the eval number in the tool result a `REPL` call returns when its script runs on past the reply.
 */
const RECEIPT_PREFIX = '(dispatched #' as const;

/**
 Text after the eval number in that tool result.
 */
const RECEIPT_SUFFIX = ')' as const;

/**
 Start of a delivered event envelope's opening tag.
 */
const ENVELOPE_TAG_START = '<event ' as const;

/**
 Value of the `kind` attribute on the event that reports a `REPL` script's end.
 */
const REPL_EVAL_KIND = 'repl-eval' as const;

/**
 Value of the `status` attribute once a script has ended, by returning, by throwing or at its limit.
 */
const SETTLED_STATUS = 'settled' as const;

/**
 Absence of an eval number where a reader looked for one: the text is not a receipt, or the envelope
 does not report a script's end.
 */
const NO_EVAL_NUMBER: unique symbol = Symbol('stop-reminder/no-eval-number-in-this-text',);

/**
 Absence of an attribute from an envelope's opening tag.
 */
const NO_ATTRIBUTE: unique symbol = Symbol('stop-reminder/opening-tag-lacks-this-attribute',);

/**
 One receipt: a `REPL` call whose script ran on past the reply.
 */
type DispatchReceipt = {
  /**
   `tool_use_id` of the `REPL` call.
   */
  readonly toolUseId: string;

  /**
   Eval number Claude Code gave its script.
   */
  readonly evalNumber: number;
};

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
  return line.includes(RECEIPT_PREFIX,)
    || line.includes('"data-flow-records"',)
    || line.includes('"queue-operation"',)
    || line.includes('"poll_events"',);
}

/**
 Reads text that is a whole number written in decimal digits and nothing else.

 One pass over the characters, so a long input costs time linear in its length.

 @param text - candidate number

 @returns the number, or {@link NO_EVAL_NUMBER} when the text is empty or holds anything but digits

 @example
 ```ts
 wholeNumber('120'); // 120
 wholeNumber('12a'); // NO_EVAL_NUMBER
 ```
 */
function wholeNumber(text: string,): number | typeof NO_EVAL_NUMBER {
  if (text === '')
    return NO_EVAL_NUMBER;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return NO_EVAL_NUMBER;
  }
  return Number(text,);
}

/**
 Eval number in a receipt, read only when the whole text is the receipt.

 Matching the whole text, as Claude Code's own reader of this receipt does, keeps a longer result
 that merely mentions a receipt from counting.

 @param text - tool result text

 @returns the eval number, or {@link NO_EVAL_NUMBER} when the text is anything but a receipt

 @example
 ```ts
 receiptEvalNumber('(dispatched #120)'); // 120
 receiptEvalNumber('see (dispatched #120)'); // NO_EVAL_NUMBER
 ```
 */
function receiptEvalNumber(text: string,): number | typeof NO_EVAL_NUMBER {
  if ((!text.startsWith(RECEIPT_PREFIX,))
    || (!text.endsWith(RECEIPT_SUFFIX,))
    || (text.length <= (RECEIPT_PREFIX.length + RECEIPT_SUFFIX.length)))
    return NO_EVAL_NUMBER;
  return wholeNumber(text.slice(
    RECEIPT_PREFIX.length,
    text.length - RECEIPT_SUFFIX.length,
  ),);
}

/**
 Eval number in a `tool_result` block, whether Claude Code wrote its body as a string or as one text block.

 @param block - content block of a user record

 @returns the eval number, or {@link NO_EVAL_NUMBER} when the block is not a receipt

 @example
 ```ts
 blockReceiptEvalNumber({ type: 'tool_result', content: '(dispatched #3)' }); // 3
 ```
 */
function blockReceiptEvalNumber(block: TranscriptContentBlock,): number | typeof NO_EVAL_NUMBER {
  /**
   Body of the result.
   */
  const { content, } = block;
  if ((typeof content) === 'string')
    return receiptEvalNumber(content as string,);
  if ((content === undefined)
    || ((typeof content) === 'string')
    || (content.length !== 1))
    return NO_EVAL_NUMBER;
  /**
   The one block of the body.
   */
  const [only,] = content as readonly TranscriptContentBlock[];
  /**
   Text of that block, absent when it holds anything but text.
   */
  const text = only?.text;
  return (text === undefined) ? NO_EVAL_NUMBER : receiptEvalNumber(text,);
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
function dispatchReceipts(record: TranscriptRecord,): readonly DispatchReceipt[] {
  /**
   Content blocks of the record; a string body holds no tool result.
   */
  const content = record
    .message
    ?.content;
  if ((record.type !== 'user')
    || (content === undefined)
    || ((typeof content) === 'string'))
    return [];
  return (content as readonly TranscriptContentBlock[]).flatMap(function receipt(block,): readonly DispatchReceipt[] {
    if ((block.type !== 'tool_result') || ((typeof block.tool_use_id) !== 'string'))
      return [];
    /**
     Eval number in the receipt, or the sentinel when the result is anything else.
     */
    const evalNumber = blockReceiptEvalNumber(block,);
    return ((typeof evalNumber) === 'symbol')
      ? []
      : [{
        toolUseId: block.tool_use_id as string,
        evalNumber: evalNumber as number,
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
  return (record.records ?? []).flatMap(function host(entry,): readonly string[] {
    /**
     Identifier of the `REPL` call that made this inner call.
     */
    const toolUseId = entry.tool_use_id;
    if ((entry.tool_name !== QUESTION_TOOL_NAME)
      || ((typeof toolUseId) !== 'string')
      || ((typeof entry.inner_call_index) !== 'number'))
      return [];
    return [toolUseId as string,];
  },);
}

/**
 Value of one attribute in an opening tag, such as `settled` for `status`.

 Looks for the attribute name after a space, so `eval` never matches inside `kind="repl-eval"`.

 @param tag - opening tag, from `<` to the first `>`

 @param name - attribute name

 @returns the quoted value, or {@link NO_ATTRIBUTE} when the tag has no such attribute

 @example
 ```ts
 attributeValue({ tag: '<event kind="repl-eval" eval="7">', name: 'eval' }); // '7'
 ```
 */
function attributeValue(
  {
    tag,
    name,
  }: {
    readonly tag: string;
    readonly name: string;
  },
): string | typeof NO_ATTRIBUTE {
  /**
   Text that opens the attribute.
   */
  const opening = ` ${name}="`;
  if (!tag.includes(opening,))
    return NO_ATTRIBUTE;
  /**
   Tag text after the opening, starting with the value.
   */
  const rest = tag.slice(tag.indexOf(opening,) + opening.length,);
  if (!rest.includes('"',))
    return NO_ATTRIBUTE;
  return rest.slice(
    0,
    rest.indexOf('"',),
  );
}

/**
 Eval number of the script an envelope reports as ended, read from its opening tag alone.

 Only the text before the first `>` is read, so the script output in the envelope body is never
 scanned and a tag quoted inside that output never counts.

 @param envelope - delivered event text

 @returns the eval number, or {@link NO_EVAL_NUMBER} when the envelope reports anything else

 @example
 ```ts
 endedEvalNumber('<event kind="repl-eval" eval="7" status="settled">'); // 7
 ```
 */
function endedEvalNumber(envelope: string,): number | typeof NO_EVAL_NUMBER {
  if (!envelope.startsWith(ENVELOPE_TAG_START,))
    return NO_EVAL_NUMBER;
  if (!envelope.includes('>',))
    return NO_EVAL_NUMBER;
  /**
   Opening tag of the envelope, up to its first `>`.
   */
  const tag = envelope.slice(
    0,
    envelope.indexOf('>',),
  );
  if ((attributeValue({
    tag,
    name: 'kind',
  },) !== REPL_EVAL_KIND)
    || (attributeValue({
      tag,
      name: 'status',
    },) !== SETTLED_STATUS))
    return NO_EVAL_NUMBER;
  /**
   Text of the `eval` attribute, or the sentinel when the tag lacks one.
   */
  const evalText = attributeValue({
    tag,
    name: 'eval',
  },);
  return ((typeof evalText) === 'symbol') ? NO_EVAL_NUMBER : wholeNumber(evalText as string,);
}

/**
 Eval numbers of the scripts one record reports as ended.

 Claude Code queues each end as the content of a `queue-operation` enqueue record, and sometimes
 also delivers it as an envelope of a `poll_events` attachment; both are read.

 @param record - parsed transcript record

 @returns eval number of each ended script the record carries

 @example
 ```ts
 settledEvalNumbers({ type: 'queue-operation', operation: 'enqueue', content: '<event kind="repl-eval" eval="120" status="settled"></event>' }); // [120]
 ```
 */
function settledEvalNumbers(record: TranscriptRecord,): readonly number[] {
  if ((record.type === 'queue-operation')
    && (record.operation === 'enqueue')
    && (record.content !== undefined)) {
    /**
     Eval number of the script this queued event reports as ended, or the sentinel.
     */
    const queued = endedEvalNumber(record.content,);
    return ((typeof queued) === 'symbol') ? [] : [queued as number,];
  }
  /**
   Attachment payload, absent on every other record kind.
   */
  const { attachment, } = record;
  if ((record.type !== 'attachment') || (attachment?.type !== 'poll_events'))
    return [];
  return (attachment.envelopes ?? []).flatMap(function settled(envelope,): readonly number[] {
    if ((typeof envelope) !== 'string')
      return [];
    /**
     Eval number of the script this envelope reports as ended, or the sentinel.
     */
    const evalNumber = endedEvalNumber(envelope as string,);
    return ((typeof evalNumber) === 'symbol') ? [] : [evalNumber as number,];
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
 them to a script that could still run. A compaction's copy of a question call still in the tail is
 ignored too, since only the first line naming a call anchors it.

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
   First line naming each `REPL` call whose script called the question tool.
   */
  const hostPositions = new Map<string, number>();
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
    for (const found of dispatchReceipts(record,)) {
      /**
       This receipt, placed in the transcript.
       */
      const mark = {
        evalNumber: found.evalNumber,
        position,
      };
      receiptByCall.set(
        found.toolUseId,
        mark,
      );
      receipts.push(mark,);
    }
    for (const toolUseId of questionHosts(record,)) {
      if (!hostPositions.has(toolUseId,)) {
        hostPositions.set(
          toolUseId,
          position,
        );
      }
    }
    for (const evalNumber of settledEvalNumbers(record,)) {
      lastEndByEval.set(
        evalNumber,
        position,
      );
    }
  }

  for (const [toolUseId, hostPosition,] of hostPositions) {
    /**
     Receipt of the `REPL` call that asked, if the tail holds it.
     */
    const receipt = receiptByCall.get(toolUseId,);
    if (receipt === undefined)
      continue;
    /**
     Earliest line known to belong to this script; an end after it is this script's end.
     */
    const anchor = Math.min(
      receipt.position,
      hostPosition,
    );
    /**
     Line of the latest end reported for that eval number, if any.
     */
    const lastEnd = lastEndByEval.get(receipt.evalNumber,);
    if ((lastEnd !== undefined) && (lastEnd > anchor))
      continue;
    /**
     Whether a later receipt shows the REPL context that ran this script started over.
     */
    const contextStartedOver = receipts.some(function startedOver(later,) {
      return (later !== receipt)
        && (later.position > receipt.position)
        && (later.evalNumber <= receipt.evalNumber);
    },);
    if (!contextStartedOver)
      return true;
  }
  return false;
}

//endregion Detection

export {
  dispatchReceipts,
  endedEvalNumber,
  hasOpenQuestionTool,
  mentionsQuestionEvidence,
  QUESTION_TOOL_NAME,
  questionHosts,
  settledEvalNumbers,
};
