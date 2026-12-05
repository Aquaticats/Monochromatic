/**
 Detection of a question tool call closed before the user answered: by the wall-clock limit of its Code Mode script, or
 by the user declining its permission prompt.

 Claude Code stops every `REPL` script that runs past the reply at a fixed wall-clock limit. A script still waiting
 on `AskUserQuestion` then ends with an error, and its question leaves the screen unanswered. Session `85326c97` lost
 four questions this way on 2026-12-04 and 2026-12-05. After each one the agent put the questions in its final message,
 and this hook blocked that stop with "Ask it with the AskUserQuestion tool", so the agent asked again and waited out
 the limit again. The owner answered on 2026-12-05T02:41:56-05:00: "No rule. Change the stop hook with Luna for Luna to
 avoid blocking stop with the instruction to use ask user question tool when the ask user question tool just timed out."

 A declined question ends the same way for this hook: the script stops with an error that names the question tool call,
 the question leaves the screen, and `CLAUDE.md` reads it as unanswered, so the user replies in plain text and asking
 again through the tool only puts a prompt in the way of that reply. Session `a6dfb206` met it on 2026-12-05 (script
 921), and the owner chose that this hook stand down for it too ("You extend it (Recommended)").

 The close is read from the delivered event of the script's end: a `poll_events` envelope whose own `<error>` element
 starts with the limit's message and names the question tool call it stopped, or starts with the declined call's message
 and names the question tool as the call the user declined. Script output inside an envelope is
 escaped, so a `<error>` tag there is Claude Code's markup, never quoted text. The limit's length is not typed here:
 Claude Code owns it, and its own message says when it was reached.

 A close counts as just happened until the user types a turn or a message while a turn runs, or until a later question
 tool call ends without the limit, whichever comes first.

 Evidence and limits:
 `doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md`.

 @module
 */

import type { TranscriptRecord, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  isHumanTurnRecord,
  parseRecord,
  UNPARSABLE,
} from './continuation-depth.ts';
import {
  dispatchReceipts,
  endedEvalNumber,
  mentionsQuestionEvidence,
  QUESTION_TOOL_NAME,
  questionHosts,
  settledEvalNumbers,
} from './open-question.ts';

//region Record shapes

/**
 Opening of an error element.
 */
const ERROR_START = '<error>' as const;

/**
 Start of the error element Claude Code writes into a script's end when the script reached its wall-clock limit.
 */
const LIMIT_ERROR_START = '<error>Error: REPL execution exceeded its wall-clock limit' as const;

/**
 Start of the error element Claude Code writes into a script's end when the user declined a tool call's permission
 prompt.
 */
const DECLINED_ERROR_START = '<error>The user doesn\'t want to proceed with this tool use.' as const;

/**
 End of an error element.
 */
const ERROR_END = '</error>' as const;

/**
 Words of that error naming a question tool call the limit stopped before the user answered.
 */
const QUESTION_CALL_WAITING = `while its ${QUESTION_TOOL_NAME} call was waiting to run` as const;

/**
 Words of the declined call's error naming the question tool as the call the user declined.
 */
const QUESTION_CALL_DECLINED = `declined the permission prompt for ${QUESTION_TOOL_NAME}(` as const;

/**
 Position of a record kind the transcript does not hold.
 */
const NOT_SEEN = -1;

/**
 Attachment kind of a command queued while a turn runs, such as a message the user typed then.
 */
const QUEUED_COMMAND = 'queued_command' as const;

/**
 Producer kind Claude Code gives a record or queued command the user typed.
 */
const HUMAN_KIND = 'human' as const;

/**
 Text that only a record naming a speaker can hold, used to skip lines that cannot be a typed turn.
 */
const HUMAN_ORIGIN = `"${HUMAN_KIND}"` as const;

//endregion Record shapes

//region Record readers

/**
 Reports whether an envelope's body holds an error that closed a question tool call unanswered.

 Only the first error element is read, from its opening to its end, so words of an error quoted in escaped script
 output elsewhere in the body never count.

 @param body - envelope text after its opening tag

 @returns whether the script ended at its limit while its question tool call waited, or because the user declined it

 @example
 ```ts
 closesAQuestion('\n<error>Error: REPL execution exceeded its wall-clock limit of 2h while its AskUserQuestion call was waiting to run.</error>'); // true
 ```
 */
function closesAQuestion(body: string,): boolean {
  if (!body.includes(ERROR_START,))
    return false;
  /**
   Body from the first error's opening onward.
   */
  const fromError = body.slice(body.indexOf(ERROR_START,),);
  /**
   The error element alone, or the rest of the body when Claude Code wrote no end for it.
   */
  const error = fromError.includes(ERROR_END,)
    ? fromError.slice(
      0,
      fromError.indexOf(ERROR_END,),
    )
    : fromError;
  if (error.startsWith(LIMIT_ERROR_START,))
    return error.includes(QUESTION_CALL_WAITING,);
  if (error.startsWith(DECLINED_ERROR_START,))
    return error.includes(QUESTION_CALL_DECLINED,);
  return false;
}

/**
 Eval numbers of the scripts one record reports as closing a question tool call unanswered.

 @param record - parsed transcript record

 @returns eval number of each such script the record carries

 @example
 ```ts
 unansweredCloseEvalNumbers({ type: 'attachment', attachment: { type: 'poll_events', envelopes: [envelope] } }); // [1745]
 ```
 */
function unansweredCloseEvalNumbers(record: TranscriptRecord,): readonly number[] {
  /**
   Attachment payload, absent on every other record kind.
   */
  const { attachment, } = record;
  if ((record.type !== 'attachment') || (attachment?.type !== 'poll_events'))
    return [];
  return (attachment.envelopes ?? []).flatMap(function closed(envelope,): readonly number[] {
    if ((typeof envelope) !== 'string')
      return [];
    /**
     Eval number of the script this envelope reports as ended, or the sentinel.
     */
    const evalNumber = endedEvalNumber(envelope as string,);
    if ((typeof evalNumber) === 'symbol')
      return [];
    /**
     Envelope text after its opening tag.
     */
    const body = (envelope as string).slice((envelope as string).indexOf('>',) + 1,);
    return closesAQuestion(body,) ? [evalNumber as number,] : [];
  },);
}

/**
 Reports whether a record is a turn the user typed, whether it opened a turn or arrived while one ran.

 A message typed while a turn runs is written as a `queued_command` attachment whose origin is `human`, not as a
 user record, so the reader of opening turns alone misses it; on 2026-12-05 the owner's reply to a closed question
 arrived that way.

 @param record - parsed transcript record

 @returns whether the user spoke in this record

 @example
 ```ts
 isTypedTurn({ type: 'attachment', attachment: { type: 'queued_command', origin: { kind: 'human' } } }); // true
 ```
 */
function isTypedTurn(record: TranscriptRecord,): boolean {
  if (isHumanTurnRecord(record,))
    return true;
  /**
   Attachment payload, absent on every other record kind.
   */
  const { attachment, } = record;
  if ((record.type !== 'attachment')
    || (record.isSidechain === true)
    || (attachment?.type !== QUEUED_COMMAND))
    return false;
  /**
   Who queued the command.
   */
  const { origin, } = attachment;
  return origin?.kind === HUMAN_KIND;
}

//endregion Record readers

//region Detection

/**
 Reports whether a question tool call was closed unanswered since the user last typed a turn: its Code Mode script
 reached its limit, or the user declined its permission prompt.

 Reads the transcript oldest first in one pass. The newest close counts unless a typed turn follows it, or a question
 tool call whose script ended without such a close does: the user has then spoken, or answered a later question, and the
 reminders that say to ask apply again. No running task is required, because the script has already ended.

 @param transcriptLines - transcript tail, oldest first

 @returns whether the question tool just closed unanswered, so asking through it again only gets in the way of a reply

 @example
 ```ts
 hasQuestionClosedUnanswered({ transcriptLines: lines });
 ```
 */
function hasQuestionClosedUnanswered(
  {
    transcriptLines,
  }: {
    readonly transcriptLines: readonly string[];
  },
): boolean {
  /**
   Lines of the closes, oldest first.
   */
  const closePositions: number[] = [];
  /**
   Lines of the turns the user typed, oldest first.
   */
  const humanTurnPositions: number[] = [];
  /**
   Eval numbers of the scripts that closed their question unanswered.
   */
  const closedEvals = new Set<number>();
  /**
   Eval number of each `REPL` call's script, from its receipt.
   */
  const evalByCall = new Map<string, number>();
  /**
   `REPL` calls whose script called the question tool.
   */
  const questionCalls = new Set<string>();
  /**
   Line of the newest end reported per eval number.
   */
  const lastEndByEval = new Map<number, number>();

  for (let position = 0; position < transcriptLines.length; position++) {
    /**
     Raw line under inspection.
     */
    const line = transcriptLines[position] ?? '';
    if ((!mentionsQuestionEvidence(line,)) && (!line.includes(HUMAN_ORIGIN,)))
      continue;
    /**
     Parsed record, or the sentinel for an unreadable line.
     */
    const record = parseRecord(line,);
    if (record === UNPARSABLE)
      continue;
    if (isTypedTurn(record,))
      humanTurnPositions.push(position,);
    for (const found of dispatchReceipts(record,)) {
      evalByCall.set(
        found.toolUseId,
        found.evalNumber,
      );
    }
    for (const toolUseId of questionHosts(record,))
      questionCalls.add(toolUseId,);
    for (const evalNumber of settledEvalNumbers(record,)) {
      lastEndByEval.set(
        evalNumber,
        position,
      );
    }
    for (const evalNumber of unansweredCloseEvalNumbers(record,)) {
      closedEvals.add(evalNumber,);
      closePositions.push(position,);
    }
  }

  /**
   Line of the newest close, or {@link NOT_SEEN}.
   */
  const lastClose = closePositions.at(-1,) ?? NOT_SEEN;
  /**
   Line of the newest turn the user typed, or {@link NOT_SEEN}.
   */
  const lastHumanTurn = humanTurnPositions.at(-1,) ?? NOT_SEEN;
  if ((lastClose === NOT_SEEN) || (lastHumanTurn > lastClose))
    return false;
  for (const toolUseId of questionCalls) {
    /**
     Eval number of the script that asked, when the tail holds its receipt.
     */
    const evalNumber = evalByCall.get(toolUseId,);
    if ((evalNumber === undefined) || closedEvals.has(evalNumber,))
      continue;
    if ((lastEndByEval.get(evalNumber,) ?? NOT_SEEN) > lastClose)
      return false;
  }
  return true;
}

//endregion Detection

export {
  hasQuestionClosedUnanswered,
  LIMIT_ERROR_START,
};
