/**
 The stand-in Pi's plays for the last stretch of a run: a run steered in time that writes its report, a call cut at the report
 reserve that then reports, and a cut call that stays silent to the wall clock.

 These are stand-ins written for these tests: no capture of a real run's answer to the last-stretch message or to the report prompt
 stands for their text, and no claim about a real model's answers rests on them.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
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
 The scenario whose run hears the turn-cap steering message and then writes its report.
 */
export const HEARS_TURN_STRETCH_SCENARIO = 'hears-turn-stretch';

/**
 The scenario whose run writes its report and settles inside the turn cap's last stretch, before the driver looks.
 */
export const SETTLES_IN_THE_TURN_STRETCH_SCENARIO = 'settles-in-the-turn-stretch';

/**
 The scenario whose run reaches its turn cap with a call open, has it cut, and writes the report the cap asks for.
 */
export const REPORTS_AT_TURN_CAP_SCENARIO = 'reports-at-turn-cap';

/**
 The scenario whose run reaches its turn cap and stays silent to the report prompt.
 */
export const SILENT_AT_TURN_CAP_SCENARIO = 'silent-at-turn-cap';

/**
 The scenario whose run hears the turn-cap message first and the wall-clock message later.
 */
export const TURN_NOTICE_THEN_CLOCK_SCENARIO = 'turn-notice-then-clock';

/**
 The scenario whose run hears the wall-clock message first and the turn-cap message later.
 */
export const CLOCK_NOTICE_THEN_TURN_SCENARIO = 'clock-notice-then-turn';

/**
 The scenario whose run has no call open at the reserve and starts a long call just after it.
 */
export const LATE_CALL_AFTER_RESERVE_SCENARIO = 'late-call-after-reserve';

/**
 The tool call the cut scenarios leave open.
 */
const CUT_CALL_ID = 'call-cut-1';

/**
 The command the open call runs, as a real long build was recorded in the measured runs.
 */
const CUT_CALL_COMMAND = 'cargo build --release';

/**
 How many turns a turn-stretch stand-in writes before it waits for the steering message, six, which at a cap of eight leaves two
 turns.
 */
const TURNS_BEFORE_THE_TURN_STRETCH = 6;

/**
 How many turns a turn-cap stand-in writes at once, four, which is the cap the cap scenarios pass.
 */
const TURNS_TO_THE_TURN_CAP = 4;

/**
 Milliseconds after the wall-clock steering message at which the late-call scenario starts its long call, so the reserve at two
 seconds before a twelve-second wall clock has passed by the time the call opens.
 */
const LATE_CALL_DELAY_MILLISECONDS = 3_500;

/**
 Milliseconds the clock-first scenario waits before writing its turns, after a wall-clock steering message at seven seconds of a
 twelve-second clock has gone.
 */
const CLOCK_FIRST_DELAY_MILLISECONDS = 7_500;

/**
 Milliseconds the silent cut scenario waits after answering the report prompt before it starts the turn that never replies, so a
 look after the answer is ordered before the turn's events rather than by host speed.
 */
const REPORT_PROMPT_TO_SILENT_TURN_DELAY_MILLISECONDS = 1_000;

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

 @example
 ```ts
 const handled = await playLastStretchPrompt({ id: 'c1', message: 'a message', },);
 ```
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
  if (scenario === HEARS_TURN_STRETCH_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      for (let turn = 0; turn < TURNS_BEFORE_THE_TURN_STRETCH; turn += 1) {
        emit({ type: 'turn_start', },);
      }
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    finishRun('the report written after the turn notice',);
    return true;
  }
  if (scenario === SETTLES_IN_THE_TURN_STRETCH_SCENARIO) {
    answer({ id, },);
    if (seen.prompts > 1) {
      finishRun('an answer to a message nobody needed',);
      return true;
    }
    emit({ type: 'agent_start', },);
    for (let turn = 0; turn < TURNS_BEFORE_THE_TURN_STRETCH; turn += 1) {
      emit({ type: 'turn_start', },);
    }
    finishRun('the report of a run that needs no notice',);
    return true;
  }
  if (scenario === REPORTS_AT_TURN_CAP_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      for (let turn = 0; turn < TURNS_TO_THE_TURN_CAP; turn += 1) {
        emit({ type: 'turn_start', },);
      }
      startTheOpenCall();
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    finishRun('the report written at the turn cap',);
    return true;
  }
  if (scenario === SILENT_AT_TURN_CAP_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      for (let turn = 0; turn < TURNS_TO_THE_TURN_CAP; turn += 1) {
        emit({ type: 'turn_start', },);
      }
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    // The report prompt starts a turn that never replies, so the cap report wait's bound is what ends the run.
    emit({ type: 'agent_start', },);
    emit({ type: 'turn_start', },);
    return true;
  }
  if (scenario === TURN_NOTICE_THEN_CLOCK_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      for (let turn = 0; turn < TURNS_BEFORE_THE_TURN_STRETCH; turn += 1) {
        emit({ type: 'turn_start', },);
      }
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    if (seen.prompts === 2) {
      return true;
    }
    finishRun('the report written after both notices',);
    return true;
  }
  if (scenario === CLOCK_NOTICE_THEN_TURN_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      void (async function writeTurnsLater(): Promise<void> {
        await wait(CLOCK_FIRST_DELAY_MILLISECONDS,);
        for (let turn = 0; turn < TURNS_BEFORE_THE_TURN_STRETCH; turn += 1) {
          emit({ type: 'turn_start', },);
        }
      })();
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    if (seen.prompts === 2) {
      return true;
    }
    finishRun('the report written after both notices',);
    return true;
  }
  if (scenario === LATE_CALL_AFTER_RESERVE_SCENARIO) {
    answer({ id, },);
    if (seen.prompts === 1) {
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      return true;
    }
    if (seen.prompts === 2) {
      await writeLogLine(`marker took ${message}`,);
      await wait(LATE_CALL_DELAY_MILLISECONDS,);
      startTheOpenCall();
      return true;
    }
    await writeLogLine(`marker took ${message}`,);
    finishRun('the report after the late call was cut',);
    return true;
  }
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
      // The prompt starts a turn that never replies, so the wall clock is what ends the run. The answer has gone before this
      // delay, so a look after the answer can meet the run while its settling from the abort is all the record still holds.
      await wait(REPORT_PROMPT_TO_SILENT_TURN_DELAY_MILLISECONDS,);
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

 @example
 ```ts
 const handled = await playLastStretchAbort({ id: 'c1', },);
 ```
 */
export async function playLastStretchAbort(command: PiRecord,): Promise<boolean> {
  if (
    (scenario !== CUT_CALL_THEN_REPORTS_SCENARIO)
      && (scenario !== CUT_CALL_THEN_SILENT_SCENARIO)
      && (scenario !== REPORTS_AT_TURN_CAP_SCENARIO)
      && (scenario !== LATE_CALL_AFTER_RESERVE_SCENARIO)
  ) {
    return false;
  }
  // Pi's `abort` ends the open call and waits for the session to become idle before it answers.
  cutScenario.aborted = true;
  endTheOpenCall(command.toolCallId,);
  answer({ id: command.id, },);
  await writeLogLine('marker aborted',);
  return true;
}
