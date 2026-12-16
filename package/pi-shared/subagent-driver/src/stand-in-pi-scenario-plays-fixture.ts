/**
 What the stand-in Pi does with a prompt or a steer in a scenario that answers at once and fails on nothing: a refused prompt, a
 prompt handled without a run, a dialog, a tool run, a tool answer longer than a feed line keeps, a noisy line, and a slow
 answer. The plays for a failed attempt are in
 `stand-in-pi-model-error-plays-fixture.ts`, and the dispatcher that chooses between all of them is in
 `stand-in-pi-prompt-plays-fixture.ts`.

 @module
 */

import { stdout, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  FEED_PREVIEW_CHARACTERS,
  POLL_MILLISECONDS,
} from '../dist/final/node/index.mjs';
import { THE_BASH_CALL_WRITTEN_AS_TEXT, } from './a-call-written-as-text-fixture.ts';
import {
  seen,
  writeLogLine,
} from './stand-in-pi-log-fixture.ts';
import {
  answer,
  assistantReply,
  COMPACTION_REFUSAL_TEXT,
  emit,
  finishRun,
  LONG_REPLY,
} from './stand-in-pi-records-fixture.ts';
/**
 How many looks at the inbox a delayed answer spans, so a driver that sends the next message without waiting for this answer has
 sent it before the answer comes.
 */
const LOOKS_A_DELAYED_ANSWER_SPANS = 3;

/**
 Milliseconds a delayed answer takes.
 */
const SLOW_ANSWER_MILLISECONDS: number = POLL_MILLISECONDS * LOOKS_A_DELAYED_ANSWER_SPANS;

/**
 Turns the many-turns scenario starts, above any cap the tests set.
 */
const MANY_TURNS = 5;

/**
 The scenario of a run that wrote its report and then answered a notice a Pi extension sent, as the run of 2026-11-21 did: a
 custom message of role `custom` triggers the later turn, which is no prompt the driver delivered.
 */
export const REPORT_THEN_A_NOTICE_ANSWER_SCENARIO = 'report-then-a-short-answer-to-a-notice';

/**
 The report the run of that scenario wrote before the notice came.
 */
export const REPORT_BEFORE_A_NOTICE = 'the work is done, and the branch is pushed';

/**
 The one-paragraph answer the run of that scenario gave the notice after that report.
 */
export const SHORT_ANSWER_TO_A_NOTICE = 'as read above and in the earlier report';

/**
 The name the stand-in's long answer gives the process it is about, which a reader of the feed matches against.
 */
export const REPORTED_PROCESS_ID = 'proc_long1';

/**
 A `process` tool answer longer than a feed line keeps, about a process that has already ended, so the run has no work to wait
 for.

 A real answer of this kind carries the tail of a build's log, and the feed keeps only a preview of it: text cut inside a JSON
 string, which a reader that parses it back cannot read. The record the driver writes beside that line holds the answer whole.

 @returns the answer, as the tool gives it
 */
function aLongAnswerAboutEndedWork(): Readonly<Record<string, unknown>> {
  return {
    content: [{
      type: 'text',
      text: 'x'.repeat(FEED_PREVIEW_CHARACTERS.toolResult * 2,),
    },],
    details: {
      action: 'list',
      processes: [{
        id: REPORTED_PROCESS_ID,
        name: 'native-build',
        command: 'cargo build',
        cwd: '/',
        status: 'exited',
      },],
    },
  };
}

/**
 Answers a command after a delay, without holding up the reading of the next one, so a test can see whether the driver waited.

 @param id - command's identifier
 */
async function answerSlowly(id: unknown,): Promise<void> {
  await wait(SLOW_ANSWER_MILLISECONDS,);
  seen.answering -= 1;
  answer({ id, },);
}

/**
 What each scenario that answers at once does with a prompt or a steer, apart from the ones that fail on a model error. A scenario
 missing from every map finishes a normal run.
 */
export const scenarioPlays: ReadonlyMap<string, (id: unknown,) => void> = new Map<string, (id: unknown,) => void>([
  [
    'reject',
    function rejectPrompt(id,): void {
      emit({
        type: 'response',
        id,
        success: false,
        error: 'no key for this provider',
      },);
    },
  ],
  [
    REPORT_THEN_A_NOTICE_ANSWER_SCENARIO,
    function writeAReportThenAnswerANotice(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      emit(assistantReply(REPORT_BEFORE_A_NOTICE,),);
      // A notice a Pi extension sends is a message of role `custom`, as `sendCustomMessage` appends one, so no prompt the driver
      // delivered stands between the report and the answer.
      emit({
        type: 'message_end',
        message: {
          role: 'custom',
          customType: 'ad-process:notification',
          content: [{ type: 'text', text: 'the gate process ended', },],
        },
      },);
      emit(assistantReply(SHORT_ANSWER_TO_A_NOTICE,),);
      emit({ type: 'agent_end', },);
      emit({ type: 'agent_settled', },);
    },
  ],
  [
    'empty-answer',
    function finishWithAnEmptyReply(id,): void {
      // A model that answers with no text, as a turn cut by the provider leaves it: the run's last assistant message says nothing.
      answer({ id, },);
      finishRun('',);
    },
  ],
  [
    'call-written-as-text',
    function answerWithACallWrittenAsTextAndThenWithAReport(id,): void {
      // The turn of the first prompt ends on a call the model wrote out as characters, which made none. The line that asks for it
      // again as a call is answered by a report, which is what a model that then does its work ends with.
      answer({ id, },);
      finishRun((seen.prompts === 1) ? THE_BASH_CALL_WRITTEN_AS_TEXT : 'the report',);
    },
  ],
  [
    'call-written-as-text-every-time',
    function answerWithACallWrittenAsTextEveryTime(id,): void {
      // A model that writes its call out as characters again after the line that asks for it as a call.
      answer({ id, },);
      finishRun(THE_BASH_CALL_WRITTEN_AS_TEXT,);
    },
  ],
  [
    'reject-inbox',
    function rejectLaterMessages(id,): void {
      if (seen.prompts > 1) {
        emit({
          type: 'response',
          id,
          success: false,
          error: 'refused',
        },);
        return;
      }
      answer({ id, },);
      finishRun('done',);
    },
  ],
  [
    'compaction-refuses-the-inbox-message',
    function refuseWhileTheSessionCompacts(id,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRun('done',);
        return;
      }
      if (seen.prompts === 2) {
        // A manual compaction or a branch summary holds the session, so Pi refuses before it prepares the prompt at all.
        emit({
          type: 'response',
          id,
          success: false,
          error: COMPACTION_REFUSAL_TEXT,
        },);
        void writeLogLine('marker prompt-refused-while-compacting',);
        return;
      }
      // The compaction ended, so the same message goes through on the look after it.
      answer({ id, },);
      void writeLogLine('marker message-taken-after-compacting',);
      finishRun('done',);
    },
  ],
  [
    'handled',
    function handlePrompt(id,): void {
      answer({
        id,
        data: { disposition: 'handled', },
      },);
    },
  ],
  [
    'never-settles',
    function neverSettle(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
    },
  ],
  [
    'silent-inbox',
    function acceptThenStaySilent(id,): void {
      if (seen.prompts > 1) {
        return;
      }
      answer({ id, },);
      emit({ type: 'agent_start', },);
    },
  ],
  [
    'settle-gap',
    function endWithoutSettling(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'agent_end', },);
      void writeLogLine('marker agent_end',);
    },
  ],
  [
    'many-turns',
    function startManyTurns(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      for (let turn = 0; turn < MANY_TURNS; turn += 1) {
        emit({ type: 'turn_start', },);
      }
    },
  ],
  [
    'dialog',
    function askDialog(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({
        type: 'extension_ui_request',
        id: 'dialog-1',
        method: 'select',
        title: 'Pick one',
        message: 'Which?',
      },);
      emit({
        type: 'extension_ui_request',
        id: 'notice-1',
        method: 'notify',
        message: 'hello',
      },);
    },
  ],
  [
    'tools',
    function useTools(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({
        type: 'tool_execution_start',
        toolName: 'bash',
        args: { command: 'ls', },
      },);
      emit({
        type: 'tool_execution_end',
        toolName: 'bash',
        isError: false,
        result: 'ok',
      },);
      emit({
        type: 'tool_execution_start',
        toolName: 'bash',
        args: { command: 'false', },
      },);
      emit({
        type: 'tool_execution_end',
        toolName: 'bash',
        isError: true,
        result: 'failed',
      },);
      emit({ type: 'auto_retry_start', },);
      emit({ type: 'agent_settled', },);
    },
  ],
  [
    'noise',
    function writeNoise(id,): void {
      answer({ id, },);
      stdout.write('this line is not JSON\n',);
      finishRun('after the noise',);
    },
  ],
  [
    'process-answer-longer-than-a-line',
    function reportLongAnswerAboutEndedWork(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      emit({
        type: 'tool_execution_start',
        toolName: 'process',
        args: { action: 'list', },
      },);
      emit({
        type: 'tool_execution_end',
        toolName: 'process',
        isError: false,
        result: aLongAnswerAboutEndedWork(),
      },);
      finishRun('the build ended and I read what it said',);
    },
  ],
  [
    'call-never-returns',
    function leaveACallOpen(id,): void {
      // Pi took the prompt and started a call whose end never comes, which is the shape a run of 2026-11-30 had for eleven hours:
      // the stand-in is no real Pi, and it says nothing about what a hung tool does beyond leaving the call open in the feed.
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      emit({
        type: 'tool_execution_start',
        toolName: 'bash',
        args: { command: 'mise run //package/x:test', },
      },);
    },
  ],
  [
    'long-reply',
    function finishLong(id,): void {
      answer({ id, },);
      finishRun(LONG_REPLY,);
    },
  ],
  [
    'crash-on-inbox-message',
    function startThenWait(id,): void {
      answer({ id, },);
      emit({ type: 'agent_start', },);
    },
  ],
  [
    'slow-answer',
    function answerAfterWaiting(id,): void {
      seen.answering += 1;
      emit({ type: 'agent_start', },);
      void answerSlowly(id,);
    },
  ],
],);
