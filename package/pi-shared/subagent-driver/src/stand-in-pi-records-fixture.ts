/**
 The records the stand-in Pi writes: one JSON line each, the runs a scenario makes of a prompt, and the texts those runs carry.
 Kept apart from what each scenario does with a prompt, so both files stay within the code budget a file is allowed.

 @module
 */

import {
  exit,
  stdout,
} from 'node:process';
import {
  FEED_PREVIEW_CHARACTERS,
  type PiRecord,
} from '../dist/final/node/index.mjs';
import { seen, } from './stand-in-pi-log-fixture.ts';

/**
 The error text the model-error scenarios end with.
 */
export const MODEL_ERROR_TEXT = 'no key for this provider';

/**
 The reply of the retry that recovers from a model error.
 */
export const RECOVERED_REPLY = 'recovered';

/**
 What Pi 1.5.2 answers a prompt with while its agent is streaming and the prompt named no streaming behaviour, word for word
 (`prompt()` in `dist/core/agent-session.js` of `@earendil-works/pi-coding-agent`). It says the agent is busy, never that the
 message is unacceptable.
 */
export const ALREADY_PROCESSING_TEXT: string = 'Agent is already processing. Specify streamingBehavior (\'steer\' or \'followUp\') to queue the message.';

/**
 The error `@earendil-works/pi-agent-core` 1.5.2 gives a prompt that meets a running agent, word for word (`agent.js` of that
 package): it opens with the session's own words and goes on to name neither a streaming behaviour nor a turn of the session's
 own, so a driver that read it as busy would wait for a turn nobody started.
 */
export const CORE_ALREADY_PROCESSING_TEXT: string = 'Agent is already processing a prompt. Use steer() or followUp() to queue messages, or wait for completion.';

/**
 The error Pi 1.5.2 throws for a prompt that arrives while a manual compaction or a branch summary runs, word for word
 (`prompt()` in `dist/core/agent-session.js` of `@earendil-works/pi-coding-agent`). The guard is read before the prompt is
 prepared, so a named streaming behaviour does not queue the message either; it refuses the moment, never the message.
 */
export const COMPACTION_REFUSAL_TEXT: string = 'Cannot submit a prompt while compaction is in progress. Wait for compaction to finish and retry.';

/**
 A provider failure a retry can fix, shaped as one real run's feed recorded it on 2026-11-09
 (`pi-runs/repo-read-and-index-route-findings-on-main-1/summary.json`).
 */
export const TRANSIENT_ERROR_TEXT = 'Request timed out.';

/**
 The refusal for size four runs of 2026-11-29 ended on, word for word from each of their `summary.json` files' `modelError`: the
 first is `pi-runs/git-policy-cli-a-failure-in-the-forced-acts-detached-child-is-printed-by-the-next-command-that-reads-the-slot-1`,
 and the same text stands in the three beside it. It names no word of Pi's own overflow list
 (`dist/utils/overflow.js` in `@earendil-works/pi-ai` 1.7.0), so Pi compacts the session for it and asks no turn again.
 */
export const REFUSAL_FOR_SIZE_TEXT = '400 "Context limit exceeded"';

/**
 A failure no retry can fix, shaped as three real runs' feeds recorded it on 2026-11-09
 (`pi-runs/toml-edit-wrapped-values-validated-1/summary.json`): the provider is not configured, so another attempt cannot
 reach a different answer.
 */
export const PERMANENT_ERROR_TEXT = 'Provider is not configured: neuralwatt';

/**
 A server error that asks for a wait longer than a retry takes, so no attempt is made inside its window.
 */
export const LONG_WAIT_ERROR_TEXT = '503 {"error":{"message":"Service Unavailable"},"retry_after":3600}';

/**
 Why Pi begins the compactions a scenario reports: the session is over the part of its model's window Pi keeps for a reply, which
 is the reason the real runs' feeds name, `{"type":"compaction_start","reason":"threshold"}`
 (`pi-runs/git-policy-cli-a-failure-in-the-forced-acts-detached-child-is-printed-by-the-next-command-that-reads-the-slot-1/feed.jsonl`).
 */
export const THRESHOLD_REASON = 'threshold';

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
 The record of a compaction Pi began, in the shape Pi writes it: `{"type":"compaction_start","reason":"threshold"}` in the same
 run's feed.

 @returns the `compaction_start` record

 @example
 ```ts
 emit(compactionStart(),);
 ```
 */
export function compactionStart(): PiRecord {
  return {
    type: 'compaction_start',
    reason: THRESHOLD_REASON,
  };
}

/**
 The record of a compaction Pi finished, in the shape Pi writes it on success: the reason, the result it summarised the session
 into, no abort and no retry (`_emit({ type: "compaction_end", reason, result, aborted: false, willRetry })` at
 `dist/core/agent-session.js:2714` of `@earendil-works/pi-coding-agent` 1.7.0). The same run's feed holds the first two fields,
 `{"type":"compaction_end","reason":"threshold","result":{"summary":...`.

 The counts inside the result stand for no provider's: nothing here compares one with a limit.

 @returns the `compaction_end` record of a compaction that finished

 @example
 ```ts
 emit(finishedCompaction(),);
 ```
 */
export function finishedCompaction(): PiRecord {
  return {
    type: 'compaction_end',
    reason: THRESHOLD_REASON,
    result: {
      summary: 'a summary of the session',
      firstKeptEntryId: 'kept-1',
      tokensBefore: 900_000,
      estimatedTokensAfter: 30_000,
    },
    aborted: false,
    willRetry: false,
  };
}

/**
 The record of a compaction Pi could not finish, in the shape Pi writes it when it fails: no result, and the failure in
 `errorMessage` (`dist/core/agent-session.js:2731` of `@earendil-works/pi-coding-agent` 1.7.0 writes `result: undefined,
 aborted, willRetry: false, errorMessage`).

 @param errorMessage - what Pi said of the failure

 @returns the `compaction_end` record of a compaction that failed

 @example
 ```ts
 emit(failedCompaction({ errorMessage: 'Auto-compaction failed: no reply' },),);
 ```
 */
export function failedCompaction({ errorMessage, }: { readonly errorMessage: string },): PiRecord {
  return {
    type: 'compaction_end',
    reason: THRESHOLD_REASON,
    aborted: false,
    willRetry: false,
    errorMessage,
  };
}

/**
 A rate limit, which the coordinator measures apart from other failures.
 */
export const RATE_LIMIT_ERROR_TEXT = '429 {"error":{"message":"Too many requests"}}';

/**
 How many attempts Pi's own automatic retry makes at a failed turn, which is the `retry.maxRetries` default of Pi 1.5.2
 (`docs/settings.md`). A scenario writes them so the driver meets what a real Pi's retry leaves behind.
 */
export const PI_AUTOMATIC_RETRIES = 3;

/**
 The error Pi printed when an extension could not be loaded, word for word as `stderr.log` held it in the runs of 2026-11-11
 (`pi-runs/qwen-review-tests-that-fail-only-on-this-host-review-findings-1/stderr.log`). A stand-in that will not start writes it
 before it exits, so the tests read the shape a real failing start leaves.
 */
export const START_FAILURE_TEXT: string = 'Error: Failed to load extension '
  + '"/stand-in/package/pi-plugin/agent-settled-notification/dist/final/node/index.mjs": '
  + "Failed to load extension: Cannot find module '@monochromatic-dev/async-time-core/ts'";

/**
 The advice line Pi prints after that error. It is never the reason a run did not start, so a summary that presented it as one
 would send a reader to the wrong place.
 */
export const START_FAILURE_ADVICE = 'Hint: Start without extensions using "pi -ne".';

/**
 The text the standard-error scenario writes, so a test can see the copy reach its file.
 */
export const STANDARD_ERROR_TEXT = 'the stand-in wrote this to its standard error';

/**
 One sentence of the long reply.
 */
const LONG_REPLY_SENTENCE = 'a reply long enough to need cutting.';

/**
 A reply longer than a feed line keeps, so a summary that held only the preview would show.
 */
export const LONG_REPLY: string = `${LONG_REPLY_SENTENCE} `.repeat(
  Math.ceil((FEED_PREVIEW_CHARACTERS.assistantText * 2) / (LONG_REPLY_SENTENCE.length + 1),),
);

/**
 Writes one record.

 @param record - fields of the record

 @example
 ```ts
 emit({ type: 'agent_settled', },);
 ```
 */
export function emit(record: PiRecord,): void {
  stdout.write(`${JSON.stringify(record,)}\n`,);
}

/**
 Answers a command successfully.

 @param id - command's identifier

 @param data - answer's data

 @example
 ```ts
 answer({ id: 'c1', },);
 ```
 */
export function answer({
  id,
  data = {},
}: {
  readonly id: unknown;
  readonly data?: PiRecord
},): void {
  emit({
    type: 'response',
    id,
    success: true,
    data,
  },);
}

/**
 The record of an assistant message that replied with text.

 @param text - assistant's reply

 @returns the `message_end` record

 @example
 ```ts
 emit(assistantReply('done',),);
 ```
 */
export function assistantReply(text: string,): PiRecord {
  return {
    type: 'message_end',
    message: {
      role: 'assistant',
      content: [{
        type: 'text',
        text,
      },],
      stopReason: 'stop',
      usage: {
        input: 1,
        output: 1,
        cost: { total: 0, },
      },
    },
  };
}

/**
 The record of an assistant message that ended in an error.

 @param error - what the model said

 @returns the `message_end` record

 @example
 ```ts
 emit(assistantFailure('Request timed out.',),);
 ```
 */
export function assistantFailure(error: string,): PiRecord {
  return {
    type: 'message_end',
    message: {
      role: 'assistant',
      content: [],
      stopReason: 'error',
      errorMessage: error,
      usage: {
        input: 1,
        output: 0,
        cost: { total: 0, },
      },
    },
  };
}

/**
 Answers a command and ends the stand-in once the answer has left, so a test reads a Pi that took the prompt and then exited rather
 than one that died while its answer was being written.

 @param id - command's identifier

 @param status - status to exit with

 @example
 ```ts
 answerAndExit({ id: 'c1', status: 3, },);
 ```
 */
export function answerAndExit({
  id,
  status,
}: {
  readonly id: unknown;
  readonly status: number
},): void {
  answer({ id, },);
  // The callback runs once every write before it has left, which a process that exited at once could cut short.
  stdout.write(
    '',
    function leaveAfterTheAnswer() {
      exit(status,);
    },
  );
}

/**
 Writes a finished run.

 @param text - assistant's reply

 @example
 ```ts
 finishRun('done',);
 ```
 */
export function finishRun(text: string,): void {
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit(assistantReply(text,),);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 Answers a prompt and writes a run that reported its work and then answered a notice a Pi extension sent, as the run of 2026-11-21
 did.

 @param id - command's identifier

 @example
 ```ts
 finishRunWithAReportThenANoticeAnswer('c1',);
 ```
 */
export function finishRunWithAReportThenANoticeAnswer(id: unknown,): void {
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
      content: [
        {
          type: 'text',
          text: 'the gate process ended',
        },
      ],
    },
  },);
  emit(assistantReply(SHORT_ANSWER_TO_A_NOTICE,),);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 Writes an assistant message that ended in a model error, with no settle after it, so a retry that answers it can follow in the
 same burst. Only a settle takes the error as the run's own; a reply that succeeds after one clears it
 (`record-of-pi-run.unit.test.ts`, "a later reply that succeeded clears a model error Pi settled on"), and a retry after a
 settle is a new run rather than this one recovering.

 @param error - what the model said

 @example
 ```ts
 emitErrorWithoutSettling('Request timed out.',);
 ```
 */
export function emitErrorWithoutSettling(error: string,): void {
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit(assistantFailure(error,),);
  emit({ type: 'agent_end', },);
}

/**
 Writes several records in one write, so a test sees the driver read Pi's answer to a command and the events of the run it started
 in the same read, which is what a real Pi does when a run fails or replies before its answer is read.

 @param records - records to write, in order

 @example
 ```ts
 emitInOneWrite([{ type: 'response', id: 'c1', success: true, }, { type: 'agent_settled', },],);
 ```
 */
export function emitInOneWrite(records: readonly PiRecord[],): void {
  /**
   Each record as a line of its own, which one write carries together.
   */
  const lines = records.map(function asLine(record,) {
    return `${JSON.stringify(record,)}\n`;
  },);
  stdout.write(lines.join('',),);
}

/**
 Writes a whole run that ended in a model error, which Pi settles on.

 @param error - what the model said

 @example
 ```ts
 finishRunInError('Request timed out.',);
 ```
 */
export function finishRunInError(error: string,): void {
  emitErrorWithoutSettling(error,);
  emit({ type: 'agent_settled', },);
}

/**
 Plays a prompt as a run that ended in an error, and as a run that ends well after it when the scenario recovers.

 @param error - what the model said when the attempt failed

 @param recovers - whether the attempt after the first one ends well

 @returns what the scenario does with a prompt or a steer

 @example
 ```ts
 const play = modelErrorPlay({ error: 'Request timed out.', recovers: true, },);
 ```
 */
export function modelErrorPlay({
  error,
  recovers,
}: {
  readonly error: string;
  readonly recovers: boolean
},): (id: unknown,) => void {
  return function playModelError(id,) {
    answer({ id, },);
    if (recovers && (seen.prompts > 1)) {
      finishRun(RECOVERED_REPLY,);
      return;
    }
    finishRunInError(error,);
  };
}
