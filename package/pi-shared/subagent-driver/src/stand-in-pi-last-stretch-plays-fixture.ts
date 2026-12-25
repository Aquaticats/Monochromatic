/**
 The stand-in Pi's plays for the last stretch of a run: a run steered in time that writes its report, a call cut at the report
 reserve that then reports, and a cut call that stays silent to the wall clock.

 These are stand-ins written for these tests: no capture of a real run's answer to the last-stretch message or to the report prompt
 stands for their text, and no claim about a real model's answers rests on them.

 @module
 */

import type { PiRecord, } from '../dist/final/node/index.mjs';
import {
  scenario,
  seen,
  writeLogLine,
} from './stand-in-pi-log-fixture.ts';
import {
  answer,
  assistantReply,
  emit,
  finishRun,
} from './stand-in-pi-records-fixture.ts';

/**
 The scenario whose run is steering its last stretch between calls and reports after that message.
 */
export const REPORTS_AFTER_LAST_STRETCH_SCENARIO = 'reports-after-last-stretch';

/**
 The scenario whose run is stuck in a call when the report reserve cuts it, and then reports.
 */
export const CUT_CALL_THEN_REPORTS_SCENARIO = 'cut-call-then-reports';

/**
 The scenario whose run is stuck in a call when the report reserve cuts it, and then stays silent to the wall clock.
 */
export const CUT_CALL_THEN_SILENT_SCENARIO = 'cut-call-then-silent';

/**
 The tool call the cut scenarios leave open.
 */
const CUT_CALL_ID = 'call-cut-1';

/**
 The command the open call runs, as a real long build was recorded in the measured runs.
 */
const CUT_CALL_COMMAND = 'cargo build --release';

/**
 Answers a prompt as Pi answers one queued into a running turn: the command is taken at once, and the turn goes on to its end.

 @param id - command's identifier

 @param message - text of the message that arrived, logged as a marker so a test sees which one it was
 */
async function takeIntoTheRunningTurn({
  id,
  message,
}: {
  readonly id: unknown;
  readonly message: string;
},): Promise<void> {
  answer({
    id,
    data: { disposition: 'queued', },
  },);
  await writeLogLine(`marker took ${message}`,);
}

/**
 Sends the aborted result and settle a real Pi writes when its tool call is aborted.

 @param abortedToolCallId - the call's own identifier, when Pi gave it one
 */
function endTheOpenCall(abortedToolCallId: unknown,): void {
  emit({
    type: 'tool_execution_end',
    ...(abortedToolCallId === undefined
      ? {}
      : { toolCallId: abortedToolCallId, }),
    toolName: 'bash',
    isError: true,
    result: {
      content: [
        {
          type: 'text',
          text: 'Command aborted',
        },
      ],
      details: {},
    },
  },);
  emit({
    type: 'message_end',
    message: {
      role: 'assistant',
      content: [],
      stopReason: 'aborted',
      errorMessage: 'This operation was aborted',
      usage: {
        input: 0,
        output: 0,
        cost: { total: 0, },
      },
    },
  },);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 Whether the abort that cuts the open call of a cut scenario has gone, so the next prompt is the report prompt rather than the
 last-stretch steering message queued into the running turn.
 */
const cutScenario: { aborted: boolean } = { aborted: false, };

/**
 Starts the open call the cut scenarios leave running, after the first prompt is taken.
 */
function startTheOpenCall(): void {
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit({
    type: 'tool_execution_start',
    toolCallId: CUT_CALL_ID,
    toolName: 'bash',
    args: { command: CUT_CALL_COMMAND, },
  },);
  void writeLogLine('marker open-call-started',);
}

/**
 What each last-stretch scenario does with a prompt or steer.

 @param command - the prompt or steer Pi was sent

 @returns whether a play here handled it
 *
 * @example
 * ```ts
 * const handled = await playLastStretchPrompt({ id: 'c1', message: 'a message', },);
 * ```
 */
export async function playLastStretchPrompt(command: PiRecord,): Promise<boolean> {
  /**
   The command's identifier.
   */
  const { id, } = command;
  /**
   The message's text.
   */
  const message = ((typeof command.message) === 'string') ? command.message : '';
  if (scenario === REPORTS_AFTER_LAST_STRETCH_SCENARIO) {
    if (seen.prompts === 1) {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      await writeLogLine('marker working',);
      return true;
    }
    await takeIntoTheRunningTurn({
      id,
      message,
    },);
    emit(assistantReply('the report written after the last stretch message',),);
    emit({ type: 'agent_end', },);
    emit({ type: 'agent_settled', },);
    return true;
  }
  if ((scenario === CUT_CALL_THEN_REPORTS_SCENARIO) || (scenario === CUT_CALL_THEN_SILENT_SCENARIO)) {
    if (seen.prompts === 1) {
      answer({ id, },);
      startTheOpenCall();
      return true;
    }
    answer({
      id,
      data: { disposition: 'queued', },
    },);
    if (!cutScenario.aborted) {
      // The last-stretch steering message, queued into the turn that holds the open call; Pi reads it only between calls, so it is
      // not the report prompt.
      await writeLogLine(`marker took ${message}`,);
      return true;
    }
    if (scenario === CUT_CALL_THEN_REPORTS_SCENARIO) {
      finishRun('the report written after the cut',);
    }
    else {
      // The prompt starts a turn that never replies, so the wall clock is what ends the run.
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
    }
    return true;
  }
  return false;
}

/**
 What each last-stretch scenario does with an `abort` command.

 @param command - the command Pi was sent

 @returns whether a play here handled it
 *
 * @example
 * ```ts
 * const handled = await playLastStretchAbort({ id: 'c1', },);
 * ```
 */
export async function playLastStretchAbort(command: PiRecord,): Promise<boolean> {
  if ((scenario !== CUT_CALL_THEN_REPORTS_SCENARIO) && (scenario !== CUT_CALL_THEN_SILENT_SCENARIO)) {
    return false;
  }
  // Pi's `abort` ends the open call and waits for the session to become idle before it answers.
  cutScenario.aborted = true;
  endTheOpenCall(command.toolCallId,);
  answer({ id: command.id, },);
  await writeLogLine('marker aborted',);
  return true;
}
