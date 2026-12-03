/**
 The guardrail's poll check:
 a tool call identical to its thread's previous tool call, with nothing written to the transcript between them, is a poll.

 @module
 */

import type { PreToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { stat, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import type { ReadonlyDeep, } from 'type-fest';

import { callKeyOf, } from './guardrail-poll-call-key.ts';
import { DELTA_MAX_BYTES, onlyOwnRowsAdded, } from './guardrail-poll-transcript-delta.ts';
import {
  readPreviousCall,
  recordFileName,
  recordFolder,
  writePreviousCall,
} from './guardrail-poll-record.ts';

/**
 Module logger, so a transcript the check cannot read leaves one line on standard error.
 */
const loggerForPoll = tagged({ tag: 'guardrail-poll', },);

/**
 Characters an id may hold before it is joined into a path.
 */
const SAFE_ID = /^[A-Za-z0-9_\-]+$/v;

/**
 Reason a poll is denied.
 */
const POLL_BLOCKED_REASON = [
  'poll blocked: this is the same tool with the same input as your previous tool call,',
  'and nothing was written to the transcript between the two (no message, no notification, no text of yours),',
  'so asking again cannot show anything new.',
  'To wait for something, run one command that ends when it has happened',
  '(for example `until test -e <file>; do sleep 5; done`, or `timeout 600 tail --pid=<pid> --follow /dev/null`)',
  'and let its end tell you; a loop in a script that repeats this call every few seconds is the same poll.',
  'If you did not mean to repeat it, change the call or do other work first.',
]
  .join(' ',);

/**
 Finds the transcript that grows between a thread's calls:
 the session's own file for the main thread,
 the subagent's own file for a subagent (its hook input names the parent's file).

 @param event - hook input of the call

 @returns transcript path, or `undefined` when the ids cannot name one safely

 @example
 ```ts
 transcriptOfThread(event);
 ```
 */
function transcriptOfThread(event: ReadonlyDeep<PreToolUseInput>,): string | undefined {
  if (event.agent_id === undefined)
    return event.transcript_path;
  if (!SAFE_ID.test(event.agent_id,) || !SAFE_ID.test(event.session_id,))
    return undefined;
  return join(dirname(event.transcript_path,), event.session_id, 'subagents', `agent-${event.agent_id}.jsonl`,);
}

/**
 Judges one tool call and keeps it as its thread's previous call.

 @param event - hook input of the call

 @returns the denial reason when the call is a poll, otherwise `undefined`

 @example
 ```ts
 await pollReasonOf(event);
 ```
 */
async function pollReasonOf(event: ReadonlyDeep<PreToolUseInput>,): Promise<string | undefined> {
  const transcript = transcriptOfThread(event,);
  try {
    if (transcript === undefined)
      throw new Error('no transcript path can be built from the session and agent ids',);
    const { size, } = await stat(transcript,);
    const path = join(recordFolder(), recordFileName({ sessionId: event.session_id, agentId: event.agent_id, },),);
    const previous = await readPreviousCall(path,);
    const callKey = callKeyOf({ toolName: event.tool_name, toolInput: event.tool_input, },);
    await writePreviousCall({
      path,
      isNewThread: previous === undefined,
      call: { callKey, toolUseId: event.tool_use_id, transcriptBytes: size, },
    },);
    if (previous?.callKey !== callKey)
      return undefined;
    // A transcript that shrank was rewritten, and one that grew past the cap holds more than the call's own rows.
    if (size < previous.transcriptBytes || size - previous.transcriptBytes > DELTA_MAX_BYTES)
      return undefined;
    return (await onlyOwnRowsAdded({
      transcript,
      fromByte: previous.transcriptBytes,
      toByte: size,
      toolUseId: previous.toolUseId,
    },))
      ? POLL_BLOCKED_REASON
      : undefined;
  } catch (error) {
    loggerForPoll.warn(`poll check skipped, the call goes through: ${String(error,)}`,);
    return undefined;
  }
}

export {
  POLL_BLOCKED_REASON,
  pollReasonOf,
};
