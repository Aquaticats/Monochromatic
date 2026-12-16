/**
 The guardrail's poll check:
 a tool call identical to its thread's previous tool call,
 with no entry written to the transcript between them,
 is a poll and is denied.

 The transcript's end alone cannot answer the question.
 Between two calls nested in one Code Mode script the transcript does not grow at all,
 so the check keeps one small record per thread
 and reads only the bytes the transcript gained since the previous call.

 What those bytes hold depends on the order the harness writes its transcript in,
 which the bytes themselves tell:
 the previous call's own `tool_use` row opens them where the harness wrote that call's message after its hook read,
 and this call's own row ends them where the harness wrote its message before this call's hook read.
 Both cases answer the same call the same way, and the other module
 names which rows stand before the previous call's own row and are no entry.

 The record holds the answer this check gave for its call,
 and a hook input naming that record's own `tool_use_id` is answered from the record,
 which is left as it is:
 a harness that runs the hook twice for one call is answered the same way twice,
 and what the next call is judged against does not move.

 @module
 */

import type { PreToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { stat, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import type { ReadonlyDeep, } from 'type-fest';

import { callKeyOf, } from './guardrail-poll-call-key.ts';
import {
  NO_RECORD,
  readPreviousCall,
  recordFileName,
  recordFolder,
  writePreviousCall,
} from './guardrail-poll-record.ts';
import {
  DELTA_MAX_BYTES,
  type PreviousCallRowStanding,
  rowsBetweenCalls,
} from './guardrail-poll-transcript-delta.ts';

//region Constants

/**
 Module logger, so a transcript the check cannot read leaves one line on standard error.
 */
const loggerForPoll = tagged({ tag: 'guardrail-poll', },);

/**
 Characters a session or subagent id may hold before it is joined into a path.
 */
const SAFE_ID_CHARACTERS: ReadonlySet<string> = new Set([
  'abcdefghijklmnopqrstuvwxyz',
  'ABCDEFGHIJKLMNOPQRSTUVWXYZ',
  '0123456789',
  '_-',
].join('',),);

/**
 Folder name Claude Code gives a session's subagent transcripts, inside the session's folder.
 */
const SUBAGENT_FOLDER_NAME = 'subagents';

/**
 Standing of the previous call's own `tool_use` row when the check finds it in neither place it can be.
 */
const WRITTEN_IN_NEITHER_PLACE: PreviousCallRowStanding = 'in-neither-place';

/**
 What the denial says.
 It begins with `poll blocked`, the words the owner asked for,
 and every remedy in it holds in any kind of session:
 a plain one, a Code Mode one, and a subagent.
 It names no way to make the same call pass:
 a call that repeats itself with nothing written between the two cannot show anything new,
 and a guard that says how to get round itself is not a guard.
 */
const POLL_BLOCKED_REASON: string = [
  'poll blocked: this call names the same tool with the same whole input as the previous tool call of this thread,',
  'and the transcript holds no entry between the two, so asking again cannot show anything new.',
  'What to do instead depends on what you are waiting for.',
  'A command or a state that outlives one call: start one command that ends when it has happened',
  '(for example `until test -e <path>; do sleep 5; done`) and end your turn,',
  'and the notification the harness sends when that command ends starts your next turn with its result.',
  'In a Code Mode session a command moves to the background after a second and the script goes on without it,',
  'so end the script as well; the same notification then carries the command\'s result to the next turn.',
  'An agent you are waiting on notifies you when it finishes.',
  'If something did happen between the two calls, the harness had not written it to the transcript when this check read the file:',
  'this denial is then about that lag and not about the call, so go on from what happened rather than from this call.',
].join(' ',);

//endregion Constants

//region Threads

/**
 Reports whether one id may be joined into a path as a single segment.

 @param id - session or subagent id taken from the hook input

 @returns whether every character of the id is one an id may hold

 @example
 ```ts
 isPathSegmentId('agent-a4157e30aa11a8487'); // true
 ```
 */
function isPathSegmentId(id: string,): boolean {
  if (id.length === 0)
    return false;
  for (const character of id) {
    if (!SAFE_ID_CHARACTERS.has(character,))
      return false;
  }
  return true;
}

/**
 Finds the transcript that grows between a thread's calls:
 the session's own file for the main thread,
 the subagent's own file for a subagent,
 whose hook input names the parent session's file instead.

 @param agentId - `agent_id` of the hook input, absent on the main thread

 @param sessionId - `session_id` of the hook input

 @param transcriptPath - `transcript_path` of the hook input

 @returns path of the file this thread writes its rows to

 @throws when a subagent's ids cannot name a path safely

 @example
 ```ts
 transcriptOfThread({ sessionId: 's', transcriptPath: '/p/s.jsonl' });
 ```
 */
function transcriptOfThread({
  agentId,
  sessionId,
  transcriptPath,
}: {
  readonly agentId: string | typeof NO_RECORD;
  readonly sessionId: string;
  readonly transcriptPath: string;
},): string {
  if (agentId === NO_RECORD)
    return transcriptPath;
  if ((!isPathSegmentId(agentId,)) || (!isPathSegmentId(sessionId,)))
    throw new Error('a subagent id cannot name a transcript path',);
  return join(
    dirname(transcriptPath,),
    sessionId,
    SUBAGENT_FOLDER_NAME,
    `agent-${agentId}.jsonl`,
  );
}

//endregion Threads

//region Verdict

/**
 Writes one line to standard error for each transcript row kind this check has never seen,
 and answers the kinds this thread has now been warned about.

 A kind is warned about once in a record's life: a session that writes such a row on every turn
 would otherwise fill its log with the same line.
 Standard output carries the hook's answer to the harness and nothing else,
 so an unseen kind can never reach it.

 @param unseenKinds - kinds this read found that this check does not classify

 @param alreadyWarned - kinds this thread was warned about before

 @returns every kind this thread has now been warned about

 @example
 ```ts
 warnAboutUnseenKinds({ unseenKinds: ['data-flow-records'], alreadyWarned: [] });
 ```
 */
function warnAboutUnseenKinds({
  unseenKinds,
  alreadyWarned,
}: {
  readonly unseenKinds: readonly string[];
  readonly alreadyWarned: readonly string[];
},): readonly string[] {
  /**
   Kinds this thread has been warned about, this read's included.
   */
  const warned: string[] = [...alreadyWarned,];
  for (const kind of unseenKinds) {
    if (warned.includes(kind,))
      continue;
    warned.push(kind,);
    loggerForPoll.warn(
      `a transcript row of kind "${kind}" is one this check has never seen, so it is no entry between two calls;`
        + ' classify that kind in guardrail-poll-row-kinds.ts',
    );
  }
  return warned;
}

/**
 Writes one line to standard error when the check could not place the previous call's own `tool_use` row.

 That row stands in the added bytes when the harness wrote the previous call's message after its hook read,
 and behind them when it wrote the message before that read.
 In neither place it is nowhere the check can see:
 the transcript holds no row the check can read as the previous call's message,
 so every added row is judged by its kind and none is taken for that message.
 The line says so, and it is never on standard output,
 which carries the hook's answer to the harness and nothing else.

 The check cannot look behind the added bytes to prove where the row stands, because that scan has no bound;
 this call's own row in the added bytes is what proves the other order, and without it the line is written.

 @param previousToolUseId - `tool_use_id` of the call the thread made before this one

 @param toolUseId - `tool_use_id` of the call being judged

 @example
 ```ts
 warnAboutTheMissingPreviousCallRow({ previousToolUseId: 'toolu_0', toolUseId: 'toolu_1' });
 ```
 */
function warnAboutTheMissingPreviousCallRow({
  previousToolUseId,
  toolUseId,
}: {
  readonly previousToolUseId: string;
  readonly toolUseId: string;
},): void {
  loggerForPoll.warn(
    `the previous call's own tool_use row stands in neither the added bytes nor before them:`
      + ` no added row is read as ${previousToolUseId}'s own, and every one of them is judged by its kind`
      + ` (judging ${toolUseId})`,
  );
}

/**
 Judges one tool call, and keeps it as its thread's previous call.

 @param event - hook input of the call

 @returns whether the call is a poll of its thread's previous call

 @example
 ```ts
 await isPollOfItsThread(event);
 ```
 */
async function isPollOfItsThread(event: ReadonlyDeep<PreToolUseInput>,): Promise<boolean> {
  /**
   Path of the transcript named by the hook input,
   read defensively because an event of another harness may name none,
   and a call with no transcript is judged by nothing.
   */
  const transcriptPath: unknown = event.transcript_path;
  if (((typeof transcriptPath) !== 'string') || (transcriptPath.length === 0)) {
    loggerForPoll.debug('no transcript path in this event, so the call is not judged',);
    return false;
  }
  try {
    /**
     Transcript this thread writes its rows to.
     */
    const transcript = transcriptOfThread({
      agentId: event.agent_id ?? NO_RECORD,
      sessionId: event.session_id,
      transcriptPath,
    },);
    /**
     Transcript size when this call's hook runs, before its own row is written.
     */
    const { size, } = await stat(transcript,);
    /**
     Record file of this thread.
     */
    const path = join(
      recordFolder(),
      recordFileName({
        sessionId: event.session_id,
        agentId: event.agent_id ?? NO_RECORD,
      },),
    );
    /**
     The thread's previous call, which this call replaces.
     */
    const previous = await readPreviousCall(path,);
    // A hook asked a second time about the call its record holds, which the same `tool_use_id` names,
    // is answered from the record with the answer it gave the first time, and the record is left as it is.
    // A harness that runs the hook twice for one call would otherwise turn its own second ask into a poll,
    // and the record would move what the next call is judged against.
    // A record written before this answer was kept holds none, so its call is judged again.
    if ((previous !== NO_RECORD) && (previous.answered !== undefined)
      && (previous.toolUseId === event.tool_use_id))
      return previous.answered === 'denied';
    /**
     Digest naming this call by its tool and its whole input.
     */
    const callKey = callKeyOf({
      toolName: event.tool_name,
      toolInput: event.tool_input,
    },);
    /**
     Kinds this thread has already been warned about, which this call's record keeps.
     */
    let warnedKinds: readonly string[] = (previous === NO_RECORD)
      ? []
      : previous.warnedKinds;
    /**
     Whether every row between the two calls is the previous call's own,
     which is only asked of an identical call whose added bytes this check may read.
     */
    let everyRowIsTheCallsOwn = false;
    if ((previous !== NO_RECORD) && (previous.callKey === callKey)
      && (size >= previous.transcriptBytes)
      // A transcript that shrank was rewritten, and one that grew past the cap holds more than the call's own rows.
      && ((size - previous.transcriptBytes) <= DELTA_MAX_BYTES)) {
      /**
       What stands between the previous call and this one, which kinds this check has never seen,
       and where the previous call's own row stands.
       */
      const {
        everyRowIsTheCallsOwn: onlyOwnRows,
        unseenKinds,
        previousCallRowStanding,
      } = await rowsBetweenCalls({
        transcript,
        fromByte: previous.transcriptBytes,
        toByte: size,
        previousToolUseId: previous.toolUseId,
        toolUseId: event.tool_use_id,
        toolName: event.tool_name,
      },);
      everyRowIsTheCallsOwn = onlyOwnRows;
      if (previousCallRowStanding === WRITTEN_IN_NEITHER_PLACE)
        warnAboutTheMissingPreviousCallRow({
          previousToolUseId: previous.toolUseId,
          toolUseId: event.tool_use_id,
        },);
      warnedKinds = warnAboutUnseenKinds({
        unseenKinds,
        alreadyWarned: warnedKinds,
      },);
    }
    await writePreviousCall({
      path,
      isNewThread: previous === NO_RECORD,
      call: {
        callKey,
        toolUseId: event.tool_use_id,
        transcriptBytes: size,
        warnedKinds,
        answered: everyRowIsTheCallsOwn ? 'denied' : 'allowed',
      },
    },);
    return everyRowIsTheCallsOwn;
  } catch (error) {
    loggerForPoll.warn(`poll check skipped, this call goes through: ${String(error,)}`,);
    return false;
  }
}

//endregion Verdict

export {
  isPollOfItsThread,
  POLL_BLOCKED_REASON,
};
