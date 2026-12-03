/**
 The guardrail's poll check:
 a tool call identical to its thread's previous tool call,
 with no entry written to the transcript between them,
 is a poll and is denied.

 The transcript's end alone cannot answer the question.
 Between two calls nested in one Code Mode script the transcript does not grow at all,
 so the check keeps one small record per thread
 and reads only the bytes the transcript gained since the previous call.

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
  onlyOwnRowsAdded,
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
 What the denial says.
 It begins with `poll blocked`, the words the owner asked for,
 and every remedy in it holds in any kind of session:
 a plain one, a Code Mode one, and a subagent.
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
  'If something did happen between the two calls, the harness had not written it to the transcript yet:',
  'change the input (another `description`, for example) and the call goes through.',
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
    /**
     Digest naming this call by its tool and its whole input.
     */
    const callKey = callKeyOf({
      toolName: event.tool_name,
      toolInput: event.tool_input,
    },);
    await writePreviousCall({
      path,
      isNewThread: previous === NO_RECORD,
      call: {
        callKey,
        toolUseId: event.tool_use_id,
        transcriptBytes: size,
      },
    },);
    if ((previous === NO_RECORD) || (previous.callKey !== callKey))
      return false;
    // A transcript that shrank was rewritten, and one that grew past the cap holds more than the call's own rows.
    if ((size < previous.transcriptBytes) || ((size - previous.transcriptBytes) > DELTA_MAX_BYTES))
      return false;
    return await onlyOwnRowsAdded({
      transcript,
      fromByte: previous.transcriptBytes,
      toByte: size,
      toolUseId: previous.toolUseId,
    },);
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
