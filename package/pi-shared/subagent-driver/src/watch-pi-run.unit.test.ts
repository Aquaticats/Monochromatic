/**
 The watch of a run, after its prompt was sent, against a connection and a feed a test owns. The bounds that keep a stalled
 delivery from holding a run are judged here, where no process starts and no start-up can spend the run's own clock, so a busy
 host cannot decide the outcome.

 @module
 */

import { writeFileSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  answerModelError,
  CALL_WRITTEN_AS_TEXT_LINE_KIND,
  CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
  LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,
  type CommandRequest,
  type ConnectionToPi,
  COMMAND_ANSWER_MILLISECONDS,
  type DriverOptions,
  isRecord,
  type PiRecord,
  POLL_MILLISECONDS,
  type RecordOfPiRun,
  type RetryWaiting,
  startRecordOfPiRun,
  START_PAUSE_MILLISECONDS,
  STOP_FILE_NAME,
  type WatchRequest,
  watchUntilEnded,
  MASKING_NOTHING,
  promptThatSendsTheSessionOn,
} from '../dist/final/node/index.mjs';
import {
  THE_BASH_CALL_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_WRITTEN_AS_TEXT,
} from './a-call-written-as-text-fixture.ts';
import {
  ALREADY_PROCESSING_TEXT,
  assistantReply,
  CORE_ALREADY_PROCESSING_TEXT,
  compactionStart,
  failedCompaction,
  finishedCompaction,
  REFUSAL_FOR_SIZE_TEXT,
} from './stand-in-pi-records-fixture.ts';

/**
 Milliseconds in a second, so a limit the options state in seconds is derived from the deadline a test passes.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds a run here may last: enough for the watch to take one look, deliver one message and take another look. The watch
 looks every `POLL_MILLISECONDS`, so no part of this is a sleep whose length a test guessed.
 */
const RUN_MILLISECONDS = 2 * POLL_MILLISECONDS;

/**
 Milliseconds a run here may last when the watch must take a further look: one look to see the failure, one to answer it, and
 one to look again. Derived from the poll so no part of it is a sleep a test guessed.
 */
const HOLD_MILLISECONDS = 3 * POLL_MILLISECONDS;

/**
 Milliseconds the longest wait a look of the watch can be handed may take.

 A look is one `wait(POLL_MILLISECONDS)` of the watch's loop and then the work before the next look: the reads of the limits, the
 inbox and the feed, the delivery of a message, and the wait for Pi's answer to it. The reads take what the host makes them take.
 The wait is bounded: every send inside a look is given the run's own deadline and the connection's own bound for an answer, which
 is `COMMAND_ANSWER_MILLISECONDS` (`deliverMessage` in `watch-pi-run.ts`, `answerWithAnotherAttempt` in `answer-a-model-error.ts`).

 Read with {@link patienceOf}, which is where a case's bound comes from.
 */
const LOOK_WORK_MILLISECONDS = COMMAND_ANSWER_MILLISECONDS;

/**
 Milliseconds a case's watch may run, when the end the case asserts is an event rather than the wall clock: the looks the case
 needs, each with its own wait and the longest wait a look can be handed.

 `looks * POLL_MILLISECONDS` is not that bound, because it counts the waits and leaves every step between two of them out, and those
 steps are not free. Measured in one whole run of this suite on 2026-11-27, the look that delivers an inbox message spent 100 ms on
 its own work out of the 300 ms the two-look bound of the case "delivers an inbox message a turn Pi started after the read can take"
 left over, and a run of that case on a loaded host ended it at its wall clock instead of at the idle end it asserts
 (`doc/troubleshooting/testing.md`, "Bug 6", and issue 6631).

 A case that asserts an event is not measuring the wall clock, so this is the bound against a watch that never reaches the event:
 it must not be able to arrive before the event, and a watch that never arrives is reported rather than hung. What it costs is that
 a watch which reaches its event only after seconds is not caught here, which is the price of a bound no loaded host can decide.

 @param looks - how many looks the watch takes before the end the case asserts, counted in a run of the case

 @returns the bound a case's watch is given, in milliseconds

 @example
 ```ts
 const bound = patienceOf({ looks: 2, },);
 const deadline = Date.now() + bound;
 ```
 */
function patienceOf({
  looks,
}: {
  readonly looks: number
},): number {
  return looks * (POLL_MILLISECONDS + LOOK_WORK_MILLISECONDS);
}

/**
 Seconds of silence after which a settled run can end, if no work or failure still holds it.
 */
const IDLE_SECONDS = 0;

/**
 Text of the message a test drops in the inbox.
 */
const MESSAGE_TEXT = 'a message nothing answers';

/**
 Name the message is published under.
 */
const MESSAGE_NAME = 'message.txt';

/**
 The failure a test's attempt ended on: the timeout one real run recorded, which another attempt may fix, so the watch has a
 retry to schedule for it.
 */
const FAILURE_TEXT = 'Request timed out.';

/**
 The failure no attempt can fix, shaped as three real runs' feeds recorded it on 2026-11-09: the provider is not configured, so
 another attempt reaches the same answer.
 */
const PERMANENT_FAILURE_TEXT = 'Provider is not configured: neuralwatt';

/**
 The 429 a real run met on 2026-11-11, in the shape gateways send it: a rate limit Pi's own automatic retry answers, which the
 watch has nothing of its own to do about.
 */
const RATE_LIMIT_FAILURE_TEXT = '429 {"error":{"message":"Too many requests"}}';

/**
 The reply a recovering turn produces here, whose settle is what a woken run waits for.
 */
const RECOVERED_REPLY_TEXT = 'recovered';

/**
 Milliseconds the turn the agent started itself takes to reply: longer than one look, so a run that ended on the busy answer
 alone would end before that reply and its settle.
 */
const OWN_TURN_REPLY_MILLISECONDS = 2 * POLL_MILLISECONDS;

/**
 How many attempts may follow a model error, for a run whose retries are spent before the error even settles.
 */
const NO_RETRIES = 0;

/**
 Seconds before the first attempt, longer than one look and shorter than two, so a reply can land between the look that
 schedules the attempt and the look that would send it.
 */
const WAIT_LONGER_THAN_ONE_LOOK_SECONDS = ((POLL_MILLISECONDS * 3) / 2) / MILLISECONDS_PER_SECOND;

/**
 Seconds before the first attempt at a failure, for a test that wants the wait over on the very next look.
 */
const NO_WAIT_SECONDS = 0;

/**
 Seconds before the first attempt at a failure, chosen to outlast every run here, so no attempt is ever reached.
 */
const WAIT_PAST_THE_RUN_SECONDS = 600;

/**
 Seconds of silence after which a run that rests with nothing answering its prompt ends: shorter than one look, so the look
 after the one that sent the prompt is the one that sees the silence.
 */
const RESTING_IDLE_SECONDS = (POLL_MILLISECONDS / 2) / MILLISECONDS_PER_SECOND;

/**
 The line that names the work a control's run left running, in the shape the `process` tool records one: its name, the number it
 started with, and the command it runs.
 */
const WORK_LINE_TEXT = 'proc_7adb (native-build-2) 486667 systemd-run --user --scope';

/**
 Seconds of silence a run here waits out before it may ask about the work it left running, for the control of a read that fails
 while such a window stands: the failure's own feed line puts the silence back to nothing.
 */
const IDLE_WINDOW_SECONDS = 1;

/**
 That window in milliseconds, which the record's clock counts in.
 */
const IDLE_WINDOW_MILLISECONDS = IDLE_WINDOW_SECONDS * MILLISECONDS_PER_SECOND;

/**
 The failure a control's read of the run's work ends with: the text a read of a process folder that is not one answers, which is what
 `drive-pi-subagent.unit.test.ts` produces by naming `/dev/null` as the folder, and the shape a real run of 2026-11-14 recorded
 under `workProblem` (`ESRCH: no such process`).
 */
const UNREADABLE_WORK_TEXT = "ENOTDIR: not a directory, scandir '/proc'";

/**
 How many attempts a control's run may make after a model error, so the attempt it owes waits out its delay rather than being its
 last: one attempt is enough for the state, and the number is what a run of this file is given beside a wait past its end.
 */
const RETRY_CAP_OF_A_WAITING_ATTEMPT = 3;

/**
 How many looks a control waits out while a wake about the run's work could go but must not, which a look that sent one would have
 used.
 */
const LOOKS_WITH_A_WAKE_IN_REACH = 2;

/**
 How many looks a control lets pass before it settles the run's turn on a failure another attempt may fix: the look whose read of
 the run's work fails.
 */
const LOOKS_BEFORE_THE_FAILED_ATTEMPT = 2;

/**
 Milliseconds the reads of a run's work may fail for before the run ends, which is shorter than the shipped span so no control waits
 one out: the span is counted on a clock the control moves, so the length is spent in the count alone.
 */
const UNREADABLE_WORK_SPAN_MILLISECONDS = 4 * POLL_MILLISECONDS;

/**
 The last answers four runs of 2026-12-08 ended on, which the record page
 `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md` names and `a-call-written-as-text-fixture.ts` copies, each with
 the name its control carries: a `bash` call and three `edit` calls, written out as characters, the third of them after one sentence
 of prose.
 */
const CALLS_WRITTEN_AS_TEXT: readonly (readonly [name: string, text: string])[] = [
  ['the bash call written as text', THE_BASH_CALL_WRITTEN_AS_TEXT,],
  ['the edit call written as text', THE_EDIT_CALL_WRITTEN_AS_TEXT,],
  ['the edit call written as text after one sentence of prose', THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT,],
  ['the third run\'s edit call written as text', THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT,],
];

/**
 A last answer that is a report quoting one of the captured calls and going on with words of its own after it, which says something
 about the run and does not end in a call written as text: the control of the reading's scope, green before the state was read and
 after it.

 The markup in it is the captured one, so no markup is written here by hand.
 */
const A_REPORT_QUOTING_A_CALL_WRITTEN_AS_TEXT = `The last answer of the earlier run was this, and nothing ran:

${THE_BASH_CALL_WRITTEN_AS_TEXT}

Nothing about the tree changed, and the report is whole.`;

/**
 A last answer that is a report whose last words are a quoted call: the call stands at the very end of a text that begins with words, so
 the text ends in a call written as text, and the run is sent the line once although the report may be whole. The control of the
 cost the README states: such a report answers the line and ends `idle` one turn later.

 The markup in it is the captured one, so no markup is written here by hand.
 */
const A_REPORT_THAT_ENDS_BY_QUOTING_A_CALL_WRITTEN_AS_TEXT = `The last answer of the earlier run was this call, and nothing ran:

${THE_BASH_CALL_WRITTEN_AS_TEXT}`;

/**
 Milliseconds a run here may last when the end the case asserts is the wall clock: the look that sends the line, and the looks
 after it that must leave the run up while the reply to it is owed.
 */
const WALL_CLOCK_AFTER_THE_LINE_MILLISECONDS = 2 * HOLD_MILLISECONDS;

/**
 What a run that truly finished answers the line with, when the call its report ends on was only quoted: the way out the line gives
 it, said in its own words.

 A stand-in written by hand: no run has answered the line with a report of its own yet, so no capture stands for this text, and no
 claim about a real model's answer rests on it.
 */
const AN_ANSWER_THAT_ITS_WORK_IS_FINISHED = 'The work of this round is finished, and the call above was only quoted: no call is to be made.';

/**
 The last sentence of the line that asks for the call again, which is where a run that only quoted the call and has finished its work
 is told its way out: it makes no call, and answers in words that it is finished.

 Read out of the line rather than copied from it, so a control of the way out points at whatever sentence the line ends with: a line
 whose ending only asks for the call again fails the control, and a line reworded keeps the control on its own ending.

 @returns the sentence of the line that gives the way out
 */
function theWayOutSentence(): string {
  /**
   What separates one sentence of the line from the next.
   */
  const sentenceBreak = '. ';
  return LINE_THAT_ASKS_FOR_THE_CALL_AGAIN.slice(
    LINE_THAT_ASKS_FOR_THE_CALL_AGAIN.lastIndexOf(sentenceBreak,) + sentenceBreak.length,
  );
}

type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 One run's record, its feed, and the folder they live in.
 */
type RunUnderTest = {
  readonly runFolder: string;
  readonly inbox: string;
  readonly record: RecordOfPiRun;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

async function makeFolder(): Promise<DisposableFolder> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-watch-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The options of a run, which the watch reads for its turn cap, its retry bounds and its idle limit; the wall clock a test
 passes is the deadline the watch keeps, and these carry the same number so a reader cannot find two answers to one question.

 @param runFolder - folder of the run

 @param milliseconds - how long the run may last, in milliseconds

 @param retryCap - how many attempts may follow a model error

 @param retryBaseSeconds - seconds before the first attempt at a model error

 @param idleSeconds - seconds of silence after which a settled run ends

 @returns options of this run
 */
function optionsOf({
  runFolder,
  milliseconds = RUN_MILLISECONDS,
  retryCap = 0,
  retryBaseSeconds = 1,
  idleSeconds = IDLE_SECONDS,
}: {
  readonly runFolder: string;
  readonly milliseconds?: number;
  readonly retryCap?: number;
  readonly retryBaseSeconds?: number;
  readonly idleSeconds?: number
},): DriverOptions {
  return {
    runFolder,
    workingFolder: runFolder,
    promptFile: join(runFolder, 'prompt.md',),
    provider: 'stand-in',
    model: 'stand-in-model',
    piArguments: [],
    wallSeconds: milliseconds / MILLISECONDS_PER_SECOND,
    idleSeconds,
    // This file judges other watch paths, so its runs name a last stretch and reserve no short test reaches: the defaults are
    // judged in `parse-driver-options.unit.test.ts`.
    lastStretchSeconds: Number.POSITIVE_INFINITY,
    reportReserveSeconds: Number.POSITIVE_INFINITY,
    turnCap: Number.MAX_SAFE_INTEGER,
    retryCap,
    retryBaseSeconds,
    startPauseSeconds: START_PAUSE_MILLISECONDS / MILLISECONDS_PER_SECOND,
  };
}

/**
 Starts a run's record, and a folder to hold its feed and its inbox.

 @returns the run, and the folder that goes with it
 */
async function startRun(now?: () => number,): Promise<RunUnderTest> {
  const folder = await makeFolder();
  const runFolder = folder.path;
  const inbox = join(runFolder, 'inbox',);
  await mkdir(inbox,);
  const record = startRecordOfPiRun({
    feedFile: join(runFolder, 'feed.jsonl',),
    ...(now === undefined ? {} : { now, }),
    mask: MASKING_NOTHING,
  },);
  return {
    runFolder,
    inbox,
    record,
    async [Symbol.asyncDispose]() {
      await record.close();
      await folder[Symbol.asyncDispose]();
    },
  };
}

/**
 A run's record whose clock the test moves, and the reads of a run's work that move it.

 A span of failed reads is counted on the record's own clock, so a control that moves that clock reaches the span in a few looks
 instead of waiting the span out.

 @returns the clock the record reads, and a way to move it on

 @example
 ```ts
 const clock = clockOfTheTest();
 clock.advance(2 * POLL_MILLISECONDS,);
 ```
 */
function clockOfTheTest(): {
  readonly now: () => number;
  readonly advance: (milliseconds: number) => void;
} {
  /**
   Where the clock stands, which the reads move on.
   */
  const at: { milliseconds: number } = { milliseconds: 0, };
  return {
    now: function now() {
      return at.milliseconds;
    },
    advance: function advance(milliseconds,) {
      at.milliseconds += milliseconds;
    },
  };
}

/**
 Starts a run whose Pi is at work on the prompt the driver sent.

 @param now - where the run's record reads the time, which a control of a span of failed reads moves itself

 @returns the run, and the folder that goes with it
 */
async function startRunAtWork(now?: () => number,): Promise<RunUnderTest> {
  const run = await startRun(now,);
  run.record.observe({
    event: { type: 'agent_start', },
    declineDialog: refuseDialog,
  },);
  return run;
}

/**
 Starts a run whose Pi is at work, with a message waiting in the inbox.

 @returns the run, and the folder that goes with it
 */
async function startRunWithAMessage(): Promise<RunUnderTest> {
  const run = await startRunAtWork();
  await writeFile(join(run.inbox, MESSAGE_NAME,), MESSAGE_TEXT,);
  return run;
}

/**
 Starts a run whose Pi ended its turn with nothing open, which is the state a run may end from.

 @param now - where the run's record reads the time, which a control of a span of failed reads moves itself

 @returns the run, and the folder that goes with it

 @example
 ```ts
 await using run = await startRunThatSettled();
 ```
 */
async function startRunThatSettled(now?: () => number,): Promise<RunUnderTest> {
  const run = await startRunAtWork(now,);
  run.record.observe({
    event: { type: 'agent_settled', },
    declineDialog: refuseDialog,
  },);
  return run;
}

/**
 Starts a run whose Pi answered with a text and then settled, which is the state a run whose answer is the question ends from.

 @param text - what the answer said

 @returns the run, and the folder that goes with it

 @example
 ```ts
 await using run = await startRunThatAnswered('the report',);
 ```
 */
async function startRunThatAnswered(text: string,): Promise<RunUnderTest> {
  const run = await startRunAtWork();
  observeAnAnswer({
    record: run.record,
    text,
  },);
  return run;
}

/**
 Observes one assistant message that said the text, and the settle after it, which is what an agent's turn ends with.

 @param record - the run's record

 @param text - what the message said
 */
function observeAnAnswer({
  record,
  text,
}: {
  readonly record: RecordOfPiRun;
  readonly text: string
},): void {
  record.observe({
    event: assistantReply(text,),
    declineDialog: refuseDialog,
  },);
  record.observe({
    event: { type: 'agent_settled', },
    declineDialog: refuseDialog,
  },);
}

/**
 Starts a run whose Pi settled on a failure another attempt may fix, and then is at work again, which is what a message it took
 from the inbox starts.

 @param atWork - whether Pi is at work on a run that did not produce an assistant message

 @param text - what the model said when the message ended in the error

 @returns the run, and the folder that goes with it
 */
async function startRunThatFailed({
  atWork,
  text = FAILURE_TEXT,
}: {
  readonly atWork: boolean;
  readonly text?: string
},): Promise<RunUnderTest> {
  const run = await startRunAtWork();
  observeFailedAttempt(run.record, text,);
  if (atWork) {
    run.record.observe({
      event: { type: 'agent_start', },
      declineDialog: refuseDialog,
    },);
  }
  return run;
}

/**
 Observes an attempt that ended in a failure Pi settled on, which is what the watch answers with another attempt.

 @param record - the run's record

 @param text - what the model said when the message ended in the error
 */
function observeFailedAttempt(record: RecordOfPiRun, text: string,): void {
  record.observe({
    event: {
      type: 'message_end',
      message: {
        role: 'assistant',
        content: [],
        stopReason: 'error',
        errorMessage: text,
      },
    },
    declineDialog: refuseDialog,
  },);
  record.observe({
    event: { type: 'agent_settled', },
    declineDialog: refuseDialog,
  },);
}

/**
 Observes the reply that recovers a failure: an assistant message that did not end in an error, and the settle after it.

 @param record - the run's record
 */
function observeSuccessfulReply(record: RecordOfPiRun,): void {
  record.observe({
    event: {
      type: 'message_end',
      message: {
        role: 'assistant',
        content: [{
          type: 'text',
          text: RECOVERED_REPLY_TEXT,
        },],
        stopReason: 'stop',
      },
    },
    declineDialog: refuseDialog,
  },);
  record.observe({
    event: { type: 'agent_settled', },
    declineDialog: refuseDialog,
  },);
}

/**
 Observes the events Pi writes around one compaction, in the order it writes them.

 @param record - the run's record

 @param records - the `compaction_start` and `compaction_end` records
 */
function observeCompaction(record: RecordOfPiRun, records: readonly PiRecord[],): void {
  for (const event of records) {
    record.observe({
      event,
      declineDialog: refuseDialog,
    },);
  }
}

/**
 Declines a dialog a test's events never ask, so a fixture mistake fails the test instead of passing quietly.
 */
function refuseDialog(): void {
  throw new Error('no dialog was expected',);
}

/**
 A connection that never answers, stalling for exactly the bound a wait has, and recording that bound.

 @param boundsAsked - where the bounds the wait was given are recorded

 @returns the connection a watch reads
 */
function stallingConnection({ boundsAsked, }: { readonly boundsAsked: number[]; },): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function stall({ answerMilliseconds = COMMAND_ANSWER_MILLISECONDS, deadline, }: CommandRequest,) {
      // A wait with no deadline could last for ever, which is exactly what this file is about.
      if (!Number.isFinite(deadline,)) {
        throw new Error('the watch asked for an answer with no deadline',);
      }
      /**
       The bound this stall waits out: the silence the watch allows, or what the run has left, whichever ends first.
       */
      const bound = Math.min(answerMilliseconds, deadline - Date.now(),);
      boundsAsked.push(bound,);
      if (bound <= 0) {
        return {
          ending: 'deadline',
          problem: 'no answer before the deadline',
        };
      }
      // The timer holds this process up while it stalls, so a wait given a long bound is waited out and judged, never left to a
      // process that ran out of work and exited.
      await wait(bound,);
      return {
        ending: 'silence',
        problem: `no answer in ${String(bound,)} ms`,
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose commands are all answered at once, which records the messages it was asked to send.

 @param sent - where the messages the watch sends are recorded

 @param disposition - what Pi says it did with each prompt, or nothing when it says nothing about it

 @param refuses - whether Pi refuses each prompt instead of taking it

 @param refusal - what Pi refused with, or nothing for a plain refusal

 @returns the connection a watch reads
 */
function answeringConnection({
  sent = [],
  disposition,
  refuses = false,
  refusal = 'refused',
}: {
  readonly sent?: string[];
  readonly disposition?: string;
  readonly refuses?: boolean;
  readonly refusal?: string
} = {},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      if (refuses) {
        return {
          ending: 'answered',
          record: {
            success: false,
            error: refusal,
          },
        };
      }
      return {
        ending: 'answered',
        record: {
          success: true,
          data: disposition === undefined ? {} : { disposition, },
        },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose every command is answered at once, and whose Pi then shows the reply it produced, which is what a run sent
 back to work it can now read does.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, which the reply is observed on

 @returns the connection a watch reads
 */
function connectionWhosePiReplies({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      // Pi takes the message and starts a turn on it, which is a reply and the settle after it.
      observeSuccessfulReply(record,);
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose every command is answered at once, and whose Pi then answers with the text it is given, which is what a run
 sent back to its task does with the line it was sent.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, which the answer and the settle after it are observed on

 @param text - what the answer says

 @returns the connection a watch reads
 */
function connectionWhosePiAnswersWith({
  sent,
  record,
  text,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun;
  readonly text: string
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      // Pi takes the message and starts a turn on it, which ends in the answer and the settle after it.
      observeAnAnswer({
        record,
        text,
      },);
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi answers the wait for a message with silence at once: the answer the driver's own wait gives when Pi says
 nothing inside the silence it allows, with that silence's own length left out here.

 The silence is the driver's bound on a run that says nothing (`COMMAND_ANSWER_MILLISECONDS`, thirty seconds), and the text is the
 one that wait writes (`src/wait-for-an-answer.ts`), so a control of what an unanswered line ends as spends no half minute of the
 suite to learn it.

 @param sent - where the messages the watch sends are recorded

 @returns the connection a watch reads
 */
function connectionWhosePiStaysSilent({ sent, }: { readonly sent: string[]; },): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      return {
        ending: 'silence',
        problem: `no answer in ${String(COMMAND_ANSWER_MILLISECONDS,)} ms`,
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi answers a message only once the run's own deadline has passed: a line whose turn never settles before the run
 must be over.

 Its answer is the deadline the driver's own wait gives (`src/connection-to-pi.ts`), which is what a real wait reports when the bound
 arrives before Pi's answer does.

 @param sent - where the messages the watch sends are recorded

 @returns the connection a watch reads
 */
function connectionWhosePiAnswersAtTheDeadline({ sent, }: { readonly sent: string[]; },): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, deadline, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      await wait(Math.max(0, deadline - Date.now(),),);
      return {
        ending: 'deadline',
        problem: 'no answer before the deadline',
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi leaves while a message waits for its answer: the send answers that Pi exited, and every look after it reads
 `hasExited`, which is how the driver learns the agent program went (`progressAgainstLimits` in `src/watch-pi-run.ts`).

 Its answer is the one a real wait gives when Pi goes (`src/connection-to-pi.ts`).

 @param sent - where the messages the watch sends are recorded

 @returns the connection a watch reads
 */
function connectionWhosePiExitsWithTheLine({ sent, }: { readonly sent: string[]; },): ConnectionToPi {
  /**
   Whether Pi has left, which the wait for the line marks and every later look reads.

   The flag is an object's field rather than a binding the function body reassigns, which this package's lint refuses at a
   function's own root: the same shape `clockOfTheTest` uses for the clock its reads move.
   */
  const piHasLeft: { exited: boolean } = { exited: false, };
  return {
    hasExited: () => piHasLeft.exited,
    exitDetails: () => ({ code: 0, }),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      piHasLeft.exited = true;
      return {
        ending: 'pi-exited',
        problem: 'pi exited',
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi answers the wake with the error it gives a prompt that meets a running agent, and whose own turn then
 replies and settles, which is the state the wake of 2026-11-19 found.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the turn's own reply and settle are observed

 @returns the connection a watch reads
 */
function connectionWhosePiIsAlreadyProcessing({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      // The agent was already in a turn of its own when the message went: that turn replies and settles a few looks later, so a
      // run that ended on the busy answer alone would end before the turn it was waiting for.
      void (async function replyWhenTheTurnEnds() {
        await wait(OWN_TURN_REPLY_MILLISECONDS,);
        observeSuccessfulReply(record,);
      })();
      return {
        ending: 'answered',
        record: {
          success: false,
          error: ALREADY_PROCESSING_TEXT,
        },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi starts a turn of its own as the watch's message arrives, which is the race the driver's own read cannot
 see: the record said Pi rested when the driver chose the delivery, and Pi opened a turn before it read the message.

 Pi queues a prompt that names a streaming behaviour into that turn and refuses one that names none, which is what Pi 1.5.2 does
 (`prompt()` in `dist/core/agent-session.js` of `@earendil-works/pi-coding-agent`).

 @param record - the run's record, where the turn and the reply that ends it are observed

 @returns the connection a watch reads
 */
function connectionWhosePiStartedItsOwnTurn({
  record,
}: {
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      // Pi started this turn between the driver's read and its message, so the record the read saw said nothing of it.
      record.observe({
        event: { type: 'agent_start', },
        declineDialog: refuseDialog,
      },);
      record.observe({
        event: { type: 'turn_start', },
        declineDialog: refuseDialog,
      },);
      if (command.streamingBehavior === undefined) {
        return {
          ending: 'answered',
          record: {
            success: false,
            error: ALREADY_PROCESSING_TEXT,
          },
        };
      }
      // The message is queued into the turn, whose reply and settle follow.
      observeSuccessfulReply(record,);
      return {
        ending: 'answered',
        record: {
          success: true,
          data: { disposition: 'queued', },
        },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A stand-in connection whose Pi answers the watch's message a whole poll after it arrives, and opens its turn of its own then.

 It is the case beside it with one named step made slower: the delivery's answer takes `POLL_MILLISECONDS` longer than the watch's
 own wait between two looks. A host under a whole suite run puts that kind of time under a look (issue 6631), and a bound that
 counts only polls then ends the run at its wall clock instead of at the idle end the case asserts.

 @param record - the run's record, where the turn and the reply that ends it are observed

 @returns the connection a watch reads
 */
function connectionWhosePiAnswersAPollLate({
  record,
}: {
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  /**
   The stand-in this one is, with the one step made slower.
   */
  const inner = connectionWhosePiStartedItsOwnTurn({ record, },);
  return {
    ...inner,
    send: async function send(request: CommandRequest,) {
      await wait(POLL_MILLISECONDS,);
      return await inner.send(request,);
    },
  };
}

/**
 A connection whose Pi answers the first attempts as busy and takes the one after them, which is what a Pi that read a delivery
 naming steering as busy anyway would do: the message is neither refused nor delivered until Pi takes it.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the reply to the taking send is observed

 @param betweenAttempts - what happens while the driver holds the message under its claim, before its answer is read

 @param busyAttempts - how many attempts Pi answers as busy before it takes one

 @returns the connection a watch reads
 */
function connectionWhosePiIsBusyFor({
  sent,
  record,
  betweenAttempts,
  busyAttempts = 1,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun;
  readonly betweenAttempts?: () => Promise<void>;
  readonly busyAttempts?: number
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      /**
       Which message this is, counted from the ones already sent.
       */
      const attempt = sent.length;
      if (attempt <= busyAttempts) {
        await betweenAttempts?.();
        return {
          ending: 'answered',
          record: {
            success: false,
            error: ALREADY_PROCESSING_TEXT,
          },
        };
      }
      observeSuccessfulReply(record,);
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose retry prompt meets a turn the agent started by itself, and whose turn replies and settles a few looks after the
 busy answer, recovering the error the retry answers.

 Pi had already begun that turn when the prompt arrived, so its start is observed before Pi's answer, which is the order Pi's own
 stream holds them in.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the turn's own reply and settle are observed

 @returns the connection a watch reads
 */
function connectionWhoseRetryMeetsAnOwnTurnThatRecovers({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      record.observe({
        event: { type: 'agent_start', },
        declineDialog: refuseDialog,
      },);
      void (async function replyWhenTheTurnEnds() {
        await wait(OWN_TURN_REPLY_MILLISECONDS,);
        observeSuccessfulReply(record,);
      })();
      return {
        ending: 'answered',
        record: {
          success: false,
          error: ALREADY_PROCESSING_TEXT,
        },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose retry prompt meets a turn the agent started by itself, which ends on the same error a few looks later, and
 whose every later prompt is the attempt the run owed, whose own turn ends on that error again.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the turn's own failure and settle are observed

 @returns the connection a watch reads
 */
function connectionWhoseRetryMeetsAnOwnTurnThatFailsAgain({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      /**
       How many prompts this connection has taken, which the messages it recorded tell, so the first is told from the attempts
       after it.
       */
      const taken = sent.length;
      if (taken === 1) {
        // The turn that met the retry prompt was already running, and it ends on the error the retry answers.
        record.observe({
          event: { type: 'agent_start', },
          declineDialog: refuseDialog,
        },);
        void (async function failWhenTheTurnEnds() {
          await wait(OWN_TURN_REPLY_MILLISECONDS,);
          observeFailedAttempt(record, FAILURE_TEXT,);
        })();
        return {
          ending: 'answered',
          record: {
            success: false,
            error: ALREADY_PROCESSING_TEXT,
          },
        };
      }
      // The attempt Pi took starts its own turn, which ends on the same error again.
      void (async function failWhenTheAttemptEnds() {
        await wait(OWN_TURN_REPLY_MILLISECONDS,);
        observeFailedAttempt(record, FAILURE_TEXT,);
      })();
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi takes the driver's ask, and whose turn ends with a reply that carries the task on: the session the ask was
 made for.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the turn's reply and settle are observed

 @returns the connection a watch reads
 */
function connectionWhoseAskIsCarriedOn({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      record.observe({
        event: { type: 'agent_start', },
        declineDialog: refuseDialog,
      },);
      void (async function replyWhenTheTurnEnds() {
        await wait(OWN_TURN_REPLY_MILLISECONDS,);
        observeSuccessfulReply(record,);
      })();
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 A connection whose Pi takes every prompt, and whose turn after the driver's ask ends on the same refusal for size and compacts the
 session again: a session that keeps meeting the refusal, however small Pi makes the transcript.

 @param sent - where the messages the watch sends are recorded

 @param record - the run's record, where the turn's failure, compaction and settle are observed

 @returns the connection a watch reads
 */
function connectionWhoseSessionRefusesAgainAndCompacts({
  sent,
  record,
}: {
  readonly sent: string[];
  readonly record: RecordOfPiRun
},): ConnectionToPi {
  return {
    hasExited: () => false,
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command, }: CommandRequest,) {
      const { message } = command;
      sent.push((typeof message) === 'string' ? message : '',);
      // The turn the ask started ends on the same refusal, and Pi compacts the session after it as it did after the first one.
      observeFailedAttempt(record, REFUSAL_FOR_SIZE_TEXT,);
      observeCompaction(record, [compactionStart(), finishedCompaction(),],);
      return {
        ending: 'answered',
        record: { success: true, },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 Milliseconds a control run is given, long enough that its report reserve is reached well before its end and the looks after that
 still have the whole run's clock left.
 */
const CUT_REPORT_CONTROL_WALL_MILLISECONDS = 20 * POLL_MILLISECONDS;

/**
 Seconds before that wall clock the report reserve is due: four polls after the watch starts, so the cut is reached on a look
 while the wall clock is still far away.
 */
const CUT_REPORT_CONTROL_RESERVE_SECONDS =
  (CUT_REPORT_CONTROL_WALL_MILLISECONDS - (4 * POLL_MILLISECONDS)) / MILLISECONDS_PER_SECOND;

/**
 A connection whose abort settles Pi with an empty assistant message, whose report prompt is answered before the turn it starts is
 observed, and whose report turn's events arrive on the second look after that prompt went.

 That orders the settling, the look and the prompt's answer by events: the look that sends the report prompt runs while the record
 still holds the abort's empty settle, and the report turn is observed only after that look has passed its chance to end the run.

 @param record - the run's record

 @param sent - where the messages the watch sends are recorded

 @returns the connection a watch reads
 */
function connectionWhoseCutSettlesBeforeTheReportTurn({
  record,
  sent,
}: {
  readonly record: RecordOfPiRun;
  readonly sent: string[]
},): ConnectionToPi {
  /**
   Where the report prompt and the looks after it stand, so the report turn is observed after the look that sent the prompt.
   */
  const state: {
    reportPromptSent: boolean;
    looksAfterReportPrompt: number;
  } = {
    reportPromptSent: false,
    looksAfterReportPrompt: 0,
  };
  return {
    hasExited: function hasExited() {
      if (state.reportPromptSent) {
        state.looksAfterReportPrompt += 1;
        if (state.looksAfterReportPrompt === 2) {
          record.observe({
            event: { type: 'agent_start', },
            declineDialog: refuseDialog,
          },);
          record.observe({
            event: { type: 'turn_start', },
            declineDialog: refuseDialog,
          },);
          observeAnAnswer({
            record,
            text: RECOVERED_REPLY_TEXT,
          },);
        }
      }
      return false;
    },
    exitDetails: () => ({}),
    write: function write() {
      throw new Error('the watch was not expected to write without waiting for an answer',);
    },
    send: async function send({ command }: CommandRequest,) {
      if (command.type === 'abort') {
        record.observe({
          event: {
            type: 'tool_execution_end',
            toolName: 'bash',
            isError: true,
            result: {
              content: [{ type: 'text', text: 'Command aborted', },],
              details: {},
            },
          },
          declineDialog: refuseDialog,
        },);
        record.observe({
          event: {
            type: 'message_end',
            message: {
              role: 'assistant',
              content: [],
              stopReason: 'aborted',
              errorMessage: 'This operation was aborted',
            },
          },
          declineDialog: refuseDialog,
        },);
        record.observe({
          event: { type: 'agent_end', },
          declineDialog: refuseDialog,
        },);
        record.observe({
          event: { type: 'agent_settled', },
          declineDialog: refuseDialog,
        },);
        return {
          ending: 'answered',
          record: { success: true, },
        };
      }
      const { message } = command;
      /**
       The message's text.
       */
      const text = (typeof message) === 'string' ? message : '';
      sent.push(text,);
      if (text.includes('Write your report',)) {
        state.reportPromptSent = true;
      }
      return {
        ending: 'answered',
        record: {
          success: true,
          data: { disposition: 'queued', },
        },
      };
    },
    shutDown: async () => ({ stopped: true, }),
  };
}

/**
 One feed line as a record, so a test reads the feed the way the driver wrote it and nothing else.

 @param line - text of one feed line

 @returns the record it holds
 */
function recordOf(line: string,): PiRecord {
  const parsed: unknown = JSON.parse(line,);
  if (!isRecord(parsed,)) {
    throw new Error(`the feed line ${line} is not a record`,);
  }
  return parsed;
}

/**
 The whole feed of a run, which is read only once the run's record has closed it.

 A feed line goes to a write stream, so the record's `note` returns before the line lands: a read taken while the record is
 still open can stop short of the last line the run noted, and a control that asserts on that line would then read the line
 before it as the run's last word. Closing the record is the flush boundary the driver itself takes at the end of a run
 (`feed-of-a-run.ts`, whose `close` waits for the stream to finish), so a control that reads a feed takes it too. A feed
 that could not be written is named here rather than read as a run whose last line says something else.

 @param run - the run whose feed this reads, and whose record stops writing it

 @returns the feed's records, in the order they were written

 @example
 ```ts
 const feed = await wholeFeedOf(run,);
 ```
 */
async function wholeFeedOf(run: RunUnderTest,): Promise<readonly PiRecord[]> {
  await run.record.close();
  /**
   Why the feed is incomplete, when writing it failed.
   */
  const failure = run.record.feedProblem();
  if (failure.failed) {
    throw new Error(`the feed of the run could not be written, so it is not what a control reads: ${failure.problem}`,);
  }
  return (await readFile(join(run.runFolder, 'feed.jsonl',), 'utf8',)).split('\n',)
    .filter((line,) => line !== '')
    .map(recordOf,);
}

await describe({
  name: watchUntilEnded.name,
  children: [
    it({
      name: 'bounds a stalled delivery by what the run has left, and still ends at the wall clock',
      fn: async () => {
        await using run = await startRunWithAMessage();
        /**
         The bounds the watch asked Pi for, in the order it asked.
         */
        const boundsAsked: number[] = [];
        /**
         When the run must be over, counted from before the watch starts so the whole run is inside it.
         */
        const deadline = Date.now() + RUN_MILLISECONDS;
        /**
         What the run had left when the watch started, which no bound the watch asks for can exceed.
         */
        const leftAtStart = deadline - Date.now();
        const endReason = await watchUntilEnded({
          connection: stallingConnection({ boundsAsked, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('wall-clock',);
        // One message, asked for within the run's own limit: a delivery that waited for its answer by an ordinary command
        // bound would outlast the run it is part of.
        expect(boundsAsked,).toHaveLength(1,);
        expect(boundsAsked[0],).toBeLessThanOrEqual(leftAtStart,);
        /**
         What the feed says about the delivery.
         */
        const delivered = (await wholeFeedOf(run,)).find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(false,);
        expect(String(delivered?.error,),).toContain('no answer',);
        // The keep-it-aside path is what makes a stalled message neither lost nor sent again.
        expect(await readdir(run.inbox,),).toEqual([`.failed-${MESSAGE_NAME}`,],);
        expect(await readFile(join(run.inbox, `.failed-${MESSAGE_NAME}`,), 'utf8',),).toBe(MESSAGE_TEXT,);
      },
    },),
    it({
      name: 'ends with a zero idle window even when the settle and the idle check share a clock tick',
      fn: async () => {
        const settledAt = Date.now();
        // Keep only the record's clock still. The watch's real deadline still bounds a run that does not end idle.
        await using run = await startRun(function sameTick() {
          return settledAt;
        },);
        run.record.observe({
          event: { type: 'agent_settled', },
          declineDialog: refuseDialog,
        },);
        expect(run.record.silentMilliseconds(),).toBe(0,);
        const bound = patienceOf({ looks: 1, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection(),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'asks the session to go on after a refusal for size Pi compacted the transcript after',
      fn: async () => {
        await using run = await startRunThatFailed({
          atWork: false,
          text: REFUSAL_FOR_SIZE_TEXT,
        },);
        observeCompaction(run.record, [compactionStart(), finishedCompaction(),],);
        /**
         The messages the watch sent, which is the run's ask to go on.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 4, },);
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: connectionWhoseAskIsCarriedOn({
            sent,
            record: run.record,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // The transcript Pi compacted is what the ask answers with, and the reply carries the task on, so the run ends as one that
        // came back rather than on the refusal.
        expect(endReason,).toBe('idle',);
        expect(sent,).toHaveLength(1,);
        expect(sent[0],).toBe(promptThatSendsTheSessionOn({ problem: REFUSAL_FOR_SIZE_TEXT, },),);
        expect(run.record.asksToGoOnTaken(),).toBe(1,);
        /**
         What a reader of the summary finds: the refusal and the ask it earned, where a run that finished keeps them.
         */
        const summary = run.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.modelError,).toBeUndefined();
        expect(summary.asksToGoOn,).toEqual([{
          problem: REFUSAL_FOR_SIZE_TEXT,
          compactionReason: 'threshold',
        },],);
        expect(summary.askToGoOnProblem,).toBeUndefined();
        expect(summary.retries,).toBe(1,);
        /**
         What the feed holds of the attempt: the refusal's own kind, no wait, and the compaction it answers with.
         */
        const attempts = (await wholeFeedOf(run,)).filter((entry,) => entry.kind === 'retry',);
        expect(attempts,).toHaveLength(1,);
        expect(attempts[0]?.errorKind,).toBe('refused-for-size',);
        expect(attempts[0]?.delayMilliseconds,).toBe(0,);
        expect(attempts[0]?.compactionAfterTheRefusal,).toBe('threshold',);
      },
    },),
    it({
      name: 'ends a run whose session compacts again and refuses the same size again, rather than asking a second time',
      fn: async () => {
        await using run = await startRunThatFailed({
          atWork: false,
          text: REFUSAL_FOR_SIZE_TEXT,
        },);
        observeCompaction(run.record, [compactionStart(), finishedCompaction(),],);
        /**
         The messages the watch sent, which must stay at the one ask.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 4, },);
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: connectionWhoseSessionRefusesAgainAndCompacts({
            sent,
            record: run.record,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // A second compaction leaves a small transcript and the same answer, so the run ends rather than spending another ask on
        // it: the bound is the transcript, not the number of compactions Pi makes.
        expect(endReason,).toBe('model-error',);
        expect(sent,).toHaveLength(1,);
        expect(run.record.asksToGoOnTaken(),).toBe(1,);
        expect(run.record.retriesTaken(),).toBe(1,);
        /**
         What the run tells a reader of its summary: both attempts, and why no further ask was made.
         */
        const summary = run.record.summarize({
          endReason: 'model-error',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.modelErrorAttempts,).toBe(2,);
        expect(summary.asksToGoOn,).toEqual([{
          problem: REFUSAL_FOR_SIZE_TEXT,
          compactionReason: 'threshold',
        },],);
        expect(String(summary.askToGoOnProblem,),).toContain(REFUSAL_FOR_SIZE_TEXT,);
        expect(String(summary.askToGoOnProblem,),).toContain('threshold',);
        /**
         The note the feed holds of the ask that was not made.
         */
        expect((await wholeFeedOf(run,)).filter((entry,) => entry.kind === 'problem')
          .map((entry,) => String(entry.problem,),)
          .some((problem,) => problem.includes('no further ask was made')),).toBe(true,);
      },
    },),
    it({
      name: 'ends on a refusal for size that no compaction finished after, without asking anything',
      fn: async () => {
        await using run = await startRunThatFailed({
          atWork: false,
          text: REFUSAL_FOR_SIZE_TEXT,
        },);
        observeCompaction(run.record, [
          compactionStart(),
          failedCompaction({ errorMessage: 'Auto-compaction failed: no reply', },),
        ],);
        /**
         The messages the watch sent, which must be none: the request a new attempt builds is the one that was refused.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('model-error',);
        expect(sent,).toEqual([],);
        expect(run.record.asksToGoOnTaken(),).toBe(0,);
        /**
         What the feed holds: no attempt, which is the ending a refusal for size had before any of this existed.
         */
        expect((await wholeFeedOf(run,)).some((entry,) => entry.kind === 'retry'),).toBe(false,);
      },
    },),
    it({
      name: 'checks the inbox again when Pi settled after the watch read it',
      fn: async () => {
        await using run = await startRunAtWork();
        /**
         Messages the watch delivered before deciding the run had ended.
         */
        const sent: string[] = [];
        /**
         Whether the answer-to-model-error check has already seen Pi at work.
         */
        let checkedForModelError = false;
        /**
         Pi settles after the first inbox scan, with a message published just before the settle.
         */
        const record: RecordOfPiRun = {
          ...run.record,
          isRunning: function isRunning() {
            if (!checkedForModelError) {
              checkedForModelError = true;
              return true;
            }
            if (run.record.isRunning()) {
              // Publish synchronously to place the event between the inbox scan and the idle decision, without a timer race.
              writeFileSync(
                join(run.inbox, MESSAGE_NAME,),
                MESSAGE_TEXT,
              );
              observeSuccessfulReply(run.record,);
            }
            return false;
          },
        };
        const bound = patienceOf({ looks: 3, },);
        /**
         Why the watch ended, with enough time for an inbox scan after the settle and after the reply.
         */
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiReplies({ sent, record: run.record, },),
          record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(endReason,).toBe('idle',);
        expect(sent,).toEqual([MESSAGE_TEXT,],);
      },
    },),
    it({
      name: 'takes what Pi answered off the inbox and goes on watching',
      fn: async () => {
        await using run = await startRunWithAMessage();
        /**
         When the run must be over.
         */
        const deadline = Date.now() + RUN_MILLISECONDS;
        const endReason = await watchUntilEnded({
          connection: answeringConnection(),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('wall-clock',);
        /**
         What the feed says about the delivery.
         */
        const delivered = (await wholeFeedOf(run,)).find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(true,);
        expect(await readdir(run.inbox,),).toEqual([],);
      },
    },),
    it({
      name: 'delivers an inbox message a turn Pi started after the read can take, instead of keeping it aside',
      fn: async () => {
        await using run = await startRunThatSettled();
        await writeFile(join(run.inbox, MESSAGE_NAME,), MESSAGE_TEXT,);
        const bound = patienceOf({ looks: 2, },);
        /**
         Why the watch ended, with enough looks for the delivery and the idle end after it.
         */
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiStartedItsOwnTurn({ record: run.record, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The turn Pi opened after the read took the message, so nothing of it was kept aside as one Pi refused.
        expect(await readdir(run.inbox,),).toEqual([],);
        /**
         What the feed says about the delivery.
         */
        const delivered = (await wholeFeedOf(run,)).find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(true,);
        // The driver's own read said Pi rested, which is the state in which the plain prompt met the turn.
        expect(delivered?.sentAs,).toBe('prompt',);
        expect(endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'ends idle when the delivery the watch makes takes a whole poll longer, instead of on its wall clock',
      fn: async () => {
        await using run = await startRunThatSettled();
        await writeFile(join(run.inbox, MESSAGE_NAME,), MESSAGE_TEXT,);
        const bound = patienceOf({ looks: 2, },);
        /**
         Why the watch ended: the same two looks as the case beside it, with the one step that answers the message made a poll
         slower, which is the room issue 6631's whole suite run grew past in the case beside it.
         */
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiAnswersAPollLate({ record: run.record, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The late answer changed nothing about where the run ends: the turn Pi opened took the message, and the run ended idle.
        expect(endReason,).toBe('idle',);
        expect(await readdir(run.inbox,),).toEqual([],);
        /**
         What the feed says about the delivery.
         */
        const delivered = (await wholeFeedOf(run,)).find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a busy answer leaves an inbox message for the next look rather than keeping it aside as refused',
      fn: async () => {
        await using run = await startRunWithAMessage();
        /**
         The messages the watch sent, of which a busy answer owes another.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        /**
         Why the watch ended, with enough looks for both attempts and the idle end after them.
         */
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiIsBusyFor({ sent, record: run.record, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // Pi said only that its agent was busy, so the message went back to the inbox and was sent again, never kept aside.
        expect(sent,).toEqual([MESSAGE_TEXT, MESSAGE_TEXT,],);
        // The look that sent it again replaced the copy the busy answer left, and Pi took the message, so the inbox is empty.
        expect(await readdir(run.inbox,),).toEqual([],);
        /**
         What the feed says about the two attempts.
         */
        const attempts = (await wholeFeedOf(run,)).filter((entry,) => entry.kind === 'inbox',);
        expect(attempts.map((entry,) => entry.success,),).toEqual([false, true,],);
        expect(endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'never puts a message a busy answer returned back over a newer one of its name',
      fn: async () => {
        await using run = await startRunWithAMessage();
        /**
         The messages the watch sent.
         */
        const sent: string[] = [];
        /**
         The newer message a producer publishes under the name while the older one is held as the driver's claim.
         */
        const newer = 'a newer message of the same name';
        const bound = patienceOf({ looks: 3, },);
        await watchUntilEnded({
          connection: connectionWhosePiIsBusyFor({
            sent,
            record: run.record,
            betweenAttempts: async function publishANewerMessage() {
              await writeFile(join(run.inbox, MESSAGE_NAME,), newer,);
            },
          },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The newer message kept the name and went to Pi; the older one stays readable under its claim rather than replacing it.
        expect(sent,).toEqual([MESSAGE_TEXT, newer,],);
        /**
         What the inbox holds once the run is over.
         */
        const kept = await readdir(run.inbox,);
        expect(kept,).toHaveLength(1,);
        /**
         The name the older message was kept under.
         */
        const [keptName,] = kept;
        if (keptName === undefined) {
          throw new Error('the inbox held no entry for the message the busy answer returned',);
        }
        // A busy answer is not a refusal, so the message is not kept under the name that marks one.
        expect(keptName.startsWith('.failed-',),).toBe(false,);
        expect(await readFile(join(run.inbox, keptName,), 'utf8',),).toBe(MESSAGE_TEXT,);
      },
    },),
    it({
      name: 'a busy answer on every look leaves the message under one claim at a time, never one per look',
      fn: async () => {
        await using run = await startRunWithAMessage();
        /**
         The messages the watch sent.
         */
        const sent: string[] = [];
        /**
         How many attempts Pi answers as busy before it takes the message: enough rounds that a claim kept per look would show.
         */
        const busyAttempts = 2;
        const bound = patienceOf({ looks: busyAttempts + 2, },);
        /**
         Why the watch ended, with enough looks for every attempt and the idle end after the last.
         */
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiIsBusyFor({ sent, record: run.record, busyAttempts, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // Each busy answer sent the message again, and Pi took the last attempt.
        expect(sent,).toEqual(Array.from({ length: busyAttempts + 1, }, () => MESSAGE_TEXT,),);
        // Every look's claim replaced the one before it, so no dot entry of an earlier round is left behind.
        expect(await readdir(run.inbox,),).toEqual([],);
        expect(endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'holds a retry back while Pi is at work on a run the retry did not start',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: true, },);
        /**
         The messages the watch sent, which a retry sent into the run Pi is at work on would join.
         */
        const sent: string[] = [];
        /**
         When the run must be over.
         */
        const deadline = Date.now() + HOLD_MILLISECONDS;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: HOLD_MILLISECONDS,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('wall-clock',);
        // A prompt sent to a Pi that is at work is refused or queued behind the run it interrupts, and either way the attempt
        // answers an error that run may yet recover.
        expect(sent,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the failure standing when the retry Pi was sent only handles the prompt',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        const bound = patienceOf({ looks: 3, },);
        /**
         When the run must be over: after the looks that send the prompt and see Pi resting with nothing answering it.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ disposition: 'handled', },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 1,
            retryBaseSeconds: NO_WAIT_SECONDS,
            idleSeconds: RESTING_IDLE_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // No run started for the prompt and no reply came, so nothing recovered the failure: the run ends on it, not idle.
        expect(endReason,).toBe('model-error',);
        const summary = run.record.summarize({
          endReason: 'model-error',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.modelError,).toBe(FAILURE_TEXT,);
        expect(summary.retries,).toBe(1,);
        expect(summary.modelErrorAttempts,).toBe(2,);
      },
    },),
    it({
      name: 'keeps a retry whose prompt met a turn the agent started itself, and sends no attempt when that turn recovers the error',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which a turn that recovered the error leaves at the one retry.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 4, },);
        /**
         When the run must be over: after the retry met the turn, and after that turn's reply and settle.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: connectionWhoseRetryMeetsAnOwnTurnThatRecovers({
            sent,
            record: run.record,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // Pi answered that its agent was already processing, which refused nothing: the run ends with the reply of the turn
        // that met the retry, and the attempt it was about to make was never counted.
        expect(endReason,).toBe('idle',);
        expect(sent,).toHaveLength(1,);
        expect(run.record.retriesTaken(),).toBe(0,);
        /**
         What the feed holds of the prompt Pi did not take.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        const askedBack = feed.filter((entry,) => entry.kind === 'retry_prompt',);
        expect(askedBack,).toHaveLength(1,);
        expect(askedBack[0]?.success,).toBe(false,);
        expect(String(feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('already in a turn',);
        /**
         What the run's summary says, which names the turn the run waited for rather than an attempt it never made.
         */
        const summary = run.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.settled,).toBe(2,);
        expect(summary.lastAssistantText,).toBe(RECOVERED_REPLY_TEXT,);
        expect(summary.retries,).toBe(0,);
        expect(summary.modelError,).toBeUndefined();
      },
    },),
    it({
      name: 'sends the retry it owed once the turn that met it ended on the same error, and counts that attempt once',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent: the retry that met the agent's own turn, and the attempt that turn's own failure earned.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 6, },);
        /**
         When the run must be over: after both turns, the retry cap leaving no further attempt.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: connectionWhoseRetryMeetsAnOwnTurnThatFailsAgain({
            sent,
            record: run.record,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 1,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // The turn ended on the same error, so the attempt the run already owed went, and that attempt's own turn ended on it
        // too, which leaves the cap spent and the failure standing.
        expect(endReason,).toBe('model-error',);
        expect(sent,).toHaveLength(2,);
        expect(run.record.retriesTaken(),).toBe(1,);
        /**
         What the feed holds: one counted attempt, and the prompt Pi turned back before it.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'retry').map((entry,) => entry.attempt),).toEqual([1,],);
        expect(feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.success),)
          .toEqual([false, true,],);
        /**
         What the run's summary says, whose one retry answers the error that stands.
         */
        const summary = run.record.summarize({
          endReason: 'model-error',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.retries,).toBe(1,);
        expect(summary.modelErrorAttempts,).toBe(2,);
        expect(summary.modelError,).toBe(FAILURE_TEXT,);
      },
    },),
    it({
      name: 'ends a run whose retry prompt Pi refused for its own reason as one Pi refused, not as one it was busy with',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which is the one retry Pi turned back.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        /**
         When the run must be over: a refusal ends it at once.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({
            sent,
            refuses: true,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // Only Pi's answer that its agent is already processing is read as busy: any other refusal is the run's end, as it was.
        expect(endReason,).toBe('prompt-rejected',);
        expect(sent,).toHaveLength(1,);
        expect(run.record.retriesTaken(),).toBe(1,);
      },
    },),
    it({
      name: 'ends a run as one Pi refused when its retry prompt meets the agent library\'s busy wording, which names no turn',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which is the one retry Pi turned back.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        /**
         When the run must be over: a refusal ends it at once.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          // This answer comes from the agent library, not from the session that started a turn: it names no streaming behaviour
          // and no turn of its own, so it refused the message and the run ends rather than waiting for a settle nobody will produce.
          connection: answeringConnection({
            sent,
            refuses: true,
            refusal: CORE_ALREADY_PROCESSING_TEXT,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // The attempt went, so it is counted as the README says: its `retry` line stands, and Pi's answer to it is no success.
        expect(endReason,).toBe('prompt-rejected',);
        expect(sent,).toHaveLength(1,);
        expect(run.record.retriesTaken(),).toBe(1,);
        /**
         What the feed holds of the attempt that went and the refusal it met.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'retry').map((entry,) => entry.attempt),).toEqual([1,],);
        expect(feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.success),).toEqual([false,],);
        /**
         What the run's summary says, whose one retry stands with the refusal that ended the run.
         */
        const summary = run.record.summarize({
          endReason: 'prompt-rejected',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.retries,).toBe(1,);
      },
    },),
    it({
      name: 'ends a run on a 429 with no attempt of its own, whatever retries the run would allow',
      fn: async () => {
        await using run = await startRunThatFailed({
          atWork: false,
          text: RATE_LIMIT_FAILURE_TEXT,
        },);
        /**
         The messages the watch sent, which a 429 leaves to Pi's own retry.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 1, },);
        /**
         When the run must be over: past the looks an attempt would have gone in, had the watch scheduled one.
         */
        const deadline = Date.now() + bound;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: NO_WAIT_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('model-error',);
        expect(sent,).toEqual([],);
        expect(run.record.retriesTaken(),).toBe(0,);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        // The hand-off is written plainly, so a person reading the run sees why the driver made no attempt at it.
        expect(String(feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('rate limit',);
        const summary = run.record.summarize({
          endReason: 'model-error',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.modelError,).toBe(RATE_LIMIT_FAILURE_TEXT,);
        expect(summary.retries,).toBe(0,);
        expect(summary.rateLimitErrors,).toBe(1,);
      },
    },),
    it({
      name: 'a wait the run ends before leaves the failure standing and counts no retry',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which a wait cut off before its end never puts one in.
         */
        const sent: string[] = [];
        /**
         When the run must be over, before the wait it scheduled is.
         */
        const deadline = Date.now() + HOLD_MILLISECONDS;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: HOLD_MILLISECONDS,
            retryCap: 3,
            retryBaseSeconds: WAIT_PAST_THE_RUN_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('wall-clock',);
        expect(sent,).toEqual([],);
        // A retry the run never reached is not an attempt it made.
        expect(run.record.retriesTaken(),).toBe(0,);
        expect((await wholeFeedOf(run,)).some((entry,) => entry.kind === 'retry'),).toBe(false,);
        const summary = run.record.summarize({
          endReason: 'wall-clock',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.retries,).toBe(0,);
        expect(summary.modelError,).toBe(FAILURE_TEXT,);
        expect(summary.modelErrorAttempts,).toBe(1,);
      },
    },),
    it({
      name: 'sends no attempt that fell due once the run wall clock had passed, which is the moment a look can straddle',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which an attempt sent past the run's own clock would join.
         */
        const sent: string[] = [];
        /**
         Where the watch stands: one attempt owed to the failure, and due now.
         */
        const retry: RetryWaiting = {
          owed: {
            at: Date.now() - 1,
            problem: FAILURE_TEXT,
          },
        };
        /**
         The watch, whose run's wall clock has already passed: a look reads the limits and then answers the error it found, and
         a folder read that straddles the deadline is what let one go on 2026-11-12.
         */
        const watch: WatchRequest = {
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: HOLD_MILLISECONDS,
            retryCap: 3,
          },),
          inbox: run.inbox,
          deadline: Date.now() - 1,
        };
        expect(await answerModelError({
          watch,
          retry,
        },),).toBe('wall-clock',);
        expect(sent,).toEqual([],);
        // A prompt nobody sent is no attempt the run made.
        expect(run.record.retriesTaken(),).toBe(0,);
      },
    },),
    it({
      name: 'holds the ending on a failure while Pi is at work on a run that may still reply',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: true, },);
        /**
         The messages the watch sent, which no attempt at this failure is left to send.
         */
        const sent: string[] = [];
        /**
         When the run must be over.
         */
        const deadline = Date.now() + HOLD_MILLISECONDS;
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: HOLD_MILLISECONDS,
            retryCap: NO_RETRIES,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // The retries are spent, but the run Pi is at work on may still reply, and a reply that succeeds recovers the error:
        // ending the run now would abort work whose message is already off the inbox.
        expect(endReason,).toBe('wall-clock',);
        expect(sent,).toEqual([],);
      },
    },),
    it({
      name: 'drops an owed attempt whose failure a reply recovered before it went',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which a recovered failure owes nothing to.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        /**
         When the run must be over.
         */
        const deadline = Date.now() + bound;
        /**
         What the watch does, which runs while the reply arrives.
         */
        const watching = watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: WAIT_LONGER_THAN_ONE_LOOK_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        // The attempt is scheduled on the first look and would go on the next one, so the reply lands in between.
        await wait(POLL_MILLISECONDS + (POLL_MILLISECONDS / 2),);
        observeSuccessfulReply(run.record,);
        const endReason = await watching;
        expect(endReason,).toBe('idle',);
        expect(sent,).toEqual([],);
        expect(run.record.retriesTaken(),).toBe(0,);
      },
    },),
    it({
      name: 'drops an owed attempt whose failure another one replaced, and reads the new one afresh',
      fn: async () => {
        await using run = await startRunThatFailed({ atWork: false, },);
        /**
         The messages the watch sent, which the failure that replaced the first one earns none of.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        /**
         When the run must be over.
         */
        const deadline = Date.now() + bound;
        /**
         What the watch does, which runs while the second failure arrives.
         */
        const watching = watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: 3,
            retryBaseSeconds: WAIT_LONGER_THAN_ONE_LOOK_SECONDS,
          },),
          inbox: run.inbox,
          deadline,
        },);
        await wait(POLL_MILLISECONDS + (POLL_MILLISECONDS / 2),);
        observeFailedAttempt(run.record, PERMANENT_FAILURE_TEXT,);
        const endReason = await watching;
        // What stands now is a failure no attempt can fix, whatever the failure the owed attempt was scheduled for.
        expect(endReason,).toBe('model-error',);
        expect(sent,).toEqual([],);
        expect(run.record.retriesTaken(),).toBe(0,);
      },
    },),
    it({
      name: 'keeps a run whose own work still runs, then sends the agent back when that work ends',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which the one that sends the agent back to its work joins.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after two looks.
         */
        let looks = 0;
        /**
         The line that names the work the run left running.
         */
        const work = ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'];
        const bound = patienceOf({ looks: 4, },);
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiReplies({ sent, record: run.record, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 2) ? work : [];
          },
        },);
        // The run was kept for as long as its work ran, sent a message once it ended, and ended after the reply to it.
        expect(endReason,).toBe('idle',);
        expect(sent.length,).toBe(1,);
        expect(sent[0],).toContain('proc_7adb (native-build-2) 486667 systemd-run --user --scope',);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'waiting').length,).toBe(1,);
        expect(String(feed.find((entry,) => entry.kind === 'waiting')?.problem,),).toContain('native-build-2',);
        expect(feed.some((entry,) => (entry.kind === 'wake') && (entry.success === true)),).toBe(true,);
      },
    },),
    it({
      name: 'ends on its wall clock while its work still runs, and its feed says what it waited for',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which a kept run must not send while it waits.
         */
        const sent: string[] = [];
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, },),
          inbox: run.inbox,
          deadline: Date.now() + HOLD_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            return ['proc_7adb (native-build-2) 486667 systemd-run --user --scope',];
          },
        },);
        expect(endReason,).toBe('wall-clock',);
        expect(sent,).toEqual([],);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.some((entry,) => entry.kind === 'waiting'),).toBe(true,);
        // A run the wall clock ended while it waited for work did not end with nothing to do, and the feed says so.
        expect(String(feed.at(-1)?.problem,),).toContain('waited for the work it left running',);
      },
    },),
    it({
      name: 'does not end a run as idle before the agent answers the message that woke it, and ends it on the wall clock'
        + ' instead',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which is the one that wakes the agent.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after one look.
         */
        let looks = 0;
        const endReason = await watchUntilEnded({
          // Pi takes the message and says nothing more, which is the state a driver that ended a woken run as idle left it
          // in: the agent's turn never opened, so the report it would have written was never read.
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: HOLD_MILLISECONDS * 2,
          },),
          inbox: run.inbox,
          deadline: Date.now() + (HOLD_MILLISECONDS * 2),
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 1) ? ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'] : [];
          },
        },);
        // The message went, and the run stayed up after it rather than ending as one that had nothing left to do.
        expect(sent.length,).toBe(1,);
        expect(endReason,).toBe('wall-clock',);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.some((entry,) => (entry.kind === 'wake') && (entry.success === true)),).toBe(true,);
      },
    },),
    it({
      name: 'ends a run as idle when Pi handled the message that woke it without starting a turn',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which is the one that wakes the agent.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after one look.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({
            sent,
            disposition: 'handled',
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 1) ? ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'] : [];
          },
        },);
        // Nothing was started, so nothing is owed a reply: waiting for one would keep the run up for no reason.
        expect(sent.length,).toBe(1,);
        expect(endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'ends a run whose wake message Pi refused as one Pi refused a prompt, not as one that finished',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which is the one that wakes the agent.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after one look.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 2, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({
            sent,
            refuses: true,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 1) ? ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'] : [];
          },
        },);
        // The agent was never told its work ended, so the run is not one that came back with nothing to say.
        expect(sent.length,).toBe(1,);
        expect(endReason,).toBe('prompt-rejected',);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.find((entry,) => entry.kind === 'wake')?.success,).toBe(false,);
      },
    },),
    it({
      name: 'keeps a run whose wake met a turn the agent had already started, and ends it after that turn settles rather than'
        + ' reading the busy answer as a refusal',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which is the one that wakes the agent.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after one look.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 4, },);
        const endReason = await watchUntilEnded({
          // Pi answers that its agent is already processing, which says the agent is awake in a turn of its own, and that turn
          // replies and settles a few looks after the answer.
          connection: connectionWhosePiIsAlreadyProcessing({ sent, record: run.record, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 1) ? ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'] : [];
          },
        },);
        // The message went, and the run ended after the turn the agent had already started, never as one Pi refused a prompt.
        expect(sent.length,).toBe(1,);
        expect(endReason,).toBe('idle',);
        /**
         What the run's summary says, which names the turn the run waited for rather than one it ended before.
         */
        const summary = run.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.settled,).toBe(2,);
        expect(summary.lastAssistantText,).toBe(RECOVERED_REPLY_TEXT,);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.find((entry,) => entry.kind === 'wake')?.success,).toBe(false,);
        expect(String(feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('already in a turn',);
      },
    },),
    it({
      name: 'ends a run as one Pi refused when the busy wording is pi-agent-core\'s, which names no turn of its own',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which is the one that wakes the agent.
         */
        const sent: string[] = [];
        /**
         How many times the work was asked about, which is how the test ends it after one look.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 2, },);
        const endReason = await watchUntilEnded({
          // This answer comes from the agent library, not from the session that started a turn: it says the message was refused,
          // so the run ends as one Pi refused rather than waiting for a settle no turn will produce.
          connection: answeringConnection({
            sent,
            refuses: true,
            refusal: CORE_ALREADY_PROCESSING_TEXT,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return (looks <= 1) ? ['proc_7adb (native-build-2) 486667 systemd-run --user --scope'] : [];
          },
        },);
        expect(sent.length,).toBe(1,);
        expect(endReason,).toBe('prompt-rejected',);
      },
    },),
    it({
      name: 'ends a run with nothing running as it always did, sending nothing',
      fn: async () => {
        await using run = await startRunThatSettled();
        /**
         The messages the watch sent, which nothing running must not produce.
         */
        const sent: string[] = [];
        /**
         The deadlines the work was asked under, which must be none at all when there is nothing to wait for.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 1, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            return [];
          },
        },);
        expect(endReason,).toBe('idle',);
        expect(sent,).toEqual([],);
        expect(looks,).toBeGreaterThan(0,);
        /**
         What the run's feed holds, which must name no wait and no wake.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.some((entry,) => entry.kind === 'waiting'),).toBe(false,);
        expect(feed.some((entry,) => entry.kind === 'wake'),).toBe(false,);
      },
    },),
    it({
      name: 'ends the run as a failed one once the reads of its work have failed for the span, naming the work it knew of',
      fn: async () => {
        /**
         The clock the record reads, moved on by each failed read so the span is counted rather than waited out.
         */
        const clock = clockOfTheTest();
        await using run = await startRunThatSettled(clock.now,);
        /**
         The messages the watch sent, which a kept or failed run sends none of.
         */
        const sent: string[] = [];
        /**
         How many times the work was read: one look that found it running, then the reads that fail.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 4, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          unreadableWorkMilliseconds: UNREADABLE_WORK_SPAN_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            // The first look finds the work, and the run is kept for it; every failure after that stands in for the same scan of a
            // process folder that cannot be read, and moves the clock on by the span so the next look spends it.
            if (looks === 1) {
              return [WORK_LINE_TEXT,];
            }
            clock.advance(UNREADABLE_WORK_SPAN_MILLISECONDS,);
            throw new Error(UNREADABLE_WORK_TEXT,);
          },
        },);
        // The reads failed for the whole span, so nothing says the work of the run ended: the run is a failed one, and it was kept
        // until the span passed rather than ending on its first failed read.
        expect(endReason,).toBe('driver-failed',);
        expect(sent,).toEqual([],);
        expect(looks,).toBe(3,);
        /**
         What the run's summary says, which names the work the driver knew of and the read that last failed.
         */
        const summary = run.record.summarize({
          endReason,
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(String(summary.driverError,),).toContain(WORK_LINE_TEXT,);
        expect(String(summary.driverError,),).toContain(UNREADABLE_WORK_TEXT,);
        expect(String(summary.workProblem,),).toContain(UNREADABLE_WORK_TEXT,);
        /**
         What the run's feed holds: the work named once, the failure named once, and the driver's own failure beside them.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'waiting').length,).toBe(1,);
        expect(feed.filter((entry,) => entry.kind === 'work-unreadable').length,).toBe(1,);
        expect(feed.filter((entry,) => entry.kind === 'driver-failed').length,).toBe(1,);
      },
    },),
    it({
      name: 'keeps the run when a read answers again inside the span, and counts a later failure from its own instant',
      fn: async () => {
        /**
         The clock the record reads, moved on by each failed read.
         */
        const clock = clockOfTheTest();
        await using run = await startRunThatSettled(clock.now,);
        /**
         The messages the watch sent, which no look here sends one.
         */
        const sent: string[] = [];
        /**
         How many times the work was read, which says which read each look took.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 6, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          unreadableWorkMilliseconds: UNREADABLE_WORK_SPAN_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            // Two reads fail for less than the span between them, the third answers with the work, and the fourth and fifth fail
            // again. The clock has moved on by more than the span since the first failure, so a span counted from that one would
            // end the run on the fourth read; a span counted from the failure that now stands keeps it until the fifth.
            if (looks === 3) {
              return [WORK_LINE_TEXT,];
            }
            clock.advance(UNREADABLE_WORK_SPAN_MILLISECONDS / 2,);
            if ((looks === 4) || (looks === 5)) {
              clock.advance(UNREADABLE_WORK_SPAN_MILLISECONDS / 2,);
            }
            throw new Error(UNREADABLE_WORK_TEXT,);
          },
        },);
        expect(endReason,).toBe('driver-failed',);
        expect(sent,).toEqual([],);
        expect(looks,).toBe(5,);
        /**
         What the run's feed holds: a failure that repeats one already reported is news again once a read that answered stood
         between them.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'work-unreadable').length,).toBe(2,);
      },
    },),
    it({
      name: 'reads the work again on every look while a read fails, so the idle silence the failure resets cannot stretch the span',
      fn: async () => {
        /**
         The clock the record reads, moved on past the run's idle window before the watch starts and by that window on each failed
         read.
         */
        const clock = clockOfTheTest();
        await using run = await startRunThatSettled(clock.now,);
        // Two windows of silence after the run's own last record, so the watch's first look is one a run may ask about its work
        // from: with no window passed, nothing would be read to fail.
        clock.advance(2 * IDLE_WINDOW_MILLISECONDS,);
        /**
         The messages the watch sent, which no look here sends one.
         */
        const sent: string[] = [];
        /**
         How many times the work was read.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 2, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            idleSeconds: IDLE_WINDOW_SECONDS,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          unreadableWorkMilliseconds: POLL_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            // The failure's own feed line puts the run's silence back to nothing, so a look that waited the window out before asking
            // again would never reach the span: the clock only moves on when a read is made.
            clock.advance(IDLE_WINDOW_MILLISECONDS,);
            throw new Error(UNREADABLE_WORK_TEXT,);
          },
        },);
        expect(endReason,).toBe('driver-failed',);
        expect(looks,).toBe(2,);
      },
    },),
    it({
      name: 'keeps a settled run up after one failed read, and leaves the failure in the summary beside the end the run earned',
      fn: async () => {
        /**
         The clock the record reads, moved on by the one failed read.
         */
        const clock = clockOfTheTest();
        await using run = await startRunThatSettled(clock.now,);
        /**
         The messages the watch sent, which no look here sends one.
         */
        const sent: string[] = [];
        /**
         How many times the work was read: the look that failed, and the looks whose reads answered with nothing running.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 4, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({ runFolder: run.runFolder, milliseconds: bound, },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          unreadableWorkMilliseconds: UNREADABLE_WORK_SPAN_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            if (looks === 1) {
              clock.advance(UNREADABLE_WORK_SPAN_MILLISECONDS,);
              throw new Error(UNREADABLE_WORK_TEXT,);
            }
            return [];
          },
        },);
        // One failed read never ends a settled run at once: the run was kept, the reads that followed answered, and the run ended
        // as the run it was.
        expect(endReason,).toBe('idle',);
        expect(sent,).toEqual([],);
        // The look that failed is not the look the run ended on: the failure kept it, and two more looks read the work before its
        // end, which is what a run ended on its first failed read never takes.
        expect(looks,).toBe(3,);
        /**
         What the run's summary says, which keeps the failure beside the end reason rather than in its place.
         */
        const summary = run.record.summarize({
          endReason,
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(String(summary.workProblem,),).toContain(UNREADABLE_WORK_TEXT,);
        expect(summary.driverError,).toBeUndefined();
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.filter((entry,) => entry.kind === 'work-unreadable').length,).toBe(1,);
      },
    },),
    it({
      name: 'sends no wake about work whose read failed while an attempt after a model error is owed',
      fn: async () => {
        /**
         The clock the record reads, moved on by the one failed read.
         */
        const clock = clockOfTheTest();
        await using run = await startRunThatSettled(clock.now,);
        /**
         The messages the watch sent, which the attempt the run owes is not one of here: it waits out a delay longer than the run,
         so what a look must not send is the wake about the run's work.
         */
        const sent: string[] = [];
        /**
         How many times the work was read.
         */
        let looks = 0;
        const bound = patienceOf({ looks: 6, },);
        const watching = watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
            retryCap: RETRY_CAP_OF_A_WAITING_ATTEMPT,
            retryBaseSeconds: WAIT_PAST_THE_RUN_SECONDS,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
          unreadableWorkMilliseconds: UNREADABLE_WORK_SPAN_MILLISECONDS,
          workLeftRunning: async function workLeftRunning() {
            looks += 1;
            // The work is named once, the read of it fails once, and every read after that answers with nothing running: a look
            // that asked then would send the wake about that work, which is what must wait for the attempt the run owes.
            if (looks === 1) {
              return [WORK_LINE_TEXT,];
            }
            if (looks === 2) {
              clock.advance(UNREADABLE_WORK_SPAN_MILLISECONDS / 2,);
              throw new Error(UNREADABLE_WORK_TEXT,);
            }
            return [];
          },
        },);
        // The read that fails is the second look's, so this wait lets that look pass and then settles the turn on a failure another
        // attempt may fix: the watch owes that attempt and waits out its delay while the run's reads keep failing. Nothing of the
        // driver's own may go before that attempt, because two prompts at once reach Pi in an order the run did not choose.
        await wait((POLL_MILLISECONDS * LOOKS_BEFORE_THE_FAILED_ATTEMPT) + (POLL_MILLISECONDS / 2),);
        observeFailedAttempt(run.record, FAILURE_TEXT,);
        await wait(POLL_MILLISECONDS * LOOKS_WITH_A_WAKE_IN_REACH,);
        await writeFile(join(run.runFolder, STOP_FILE_NAME,), '',);
        const endReason = await watching;
        expect(endReason,).toBe('stop-file',);
        expect(sent,).toEqual([],);
      },
    },),

    //region A last answer that is only a call written as text

    ...CALLS_WRITTEN_AS_TEXT.map(function controlOfACallWrittenAsText([name, text,],) {
      return it({
        name: `sends one line asking for the call again, and keeps the run up for the reply, when its last answer is ${name}`,
        fn: async () => {
          await using run = await startRunThatAnswered(text,);
          /**
           The messages the watch sent, which is the one line that asks for the call again.
           */
          const sent: string[] = [];
          const endReason = await watchUntilEnded({
            // Pi takes the line and says nothing more, which is the state a driver that ended the run at that look left it in:
            // the agent's turn never opened, so the call it meant was never made.
            connection: answeringConnection({ sent, },),
            record: run.record,
            options: optionsOf({
              runFolder: run.runFolder,
              milliseconds: WALL_CLOCK_AFTER_THE_LINE_MILLISECONDS,
            },),
            inbox: run.inbox,
            deadline: Date.now() + WALL_CLOCK_AFTER_THE_LINE_MILLISECONDS,
          },);
          // The one line went, and the run stayed up for its reply instead of ending as the idle of a run that finished.
          expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
          expect(sent[0],).toBe(LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,);
          // The line says in words that no call was made and asks for the call again as a call.
          expect(sent[0],).toContain('no call was made',);
          expect(sent[0],).toContain('as a real tool call',);
          // The line names no call markup of its own: the model that wrote one is shown the words, never the characters again.
          expect(sent[0],).not.toContain('｜',);
          expect(endReason,).toBe('wall-clock',);
          expect(run.record.continuationsAfterACallWrittenAsText(),).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
          /**
           The lines the feed holds for that line.
           */
          const lines = (await wholeFeedOf(run,)).filter((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND);
          expect(lines.length,).toBe(1,);
          expect(lines[0]?.success,).toBe(true,);
        },
      },);
    },),
    it({
      name: 'ends the run idle when the answer to that line is a real answer, as any answer does',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiAnswersWith({
            sent,
            record: run.record,
            text: RECOVERED_REPLY_TEXT,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // A continuation cannot hold a run to its wall clock: the answer it got is a real one, so the run ends as any answer does.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('idle',);
        /**
         What the run's summary says, which names the answer the line got.
         */
        const summary = run.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.lastAssistantText,).toBe(RECOVERED_REPLY_TEXT,);
      },
    },),
    it({
      name: 'ends the run empty-answer when the answer to that line is a call written as text again, and sends no second line',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiAnswersWith({
            sent,
            record: run.record,
            text: THE_EDIT_CALL_WRITTEN_AS_TEXT,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The run answered the same way again, so nothing in it says its task was done: it is no run that came back.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('empty-answer',);
        expect((await wholeFeedOf(run,)).filter((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND).length,).toBe(1,);
      },
    },),
    it({
      name: 'ends the run empty-answer, waiting for no reply, when Pi handled that line without starting a turn',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({
            sent,
            disposition: 'handled',
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // Nothing was started, so nothing is owed a reply: waiting for one would keep the run up to its wall clock for no reason.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('empty-answer',);
        /**
         The line the feed holds for it, which carries what Pi did with the prompt.
         */
        const line = (await wholeFeedOf(run,)).find((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND);
        expect(line?.success,).toBe(true,);
        expect(line?.disposition,).toBe('handled',);
      },
    },),
    it({
      name: 'ends the run prompt-rejected, not as one that finished, when Pi refused that line',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({
            sent,
            refuses: true,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The agent was never asked for its call again, so the run is no run that came back with a report.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('prompt-rejected',);
        expect((await wholeFeedOf(run,)).find((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND)?.success,).toBe(false,);
      },
    },),
    it({
      name: 'keeps the run when that line met a turn the agent had already started, and ends it idle after that turn answers',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 4, },);
        const endReason = await watchUntilEnded({
          // Pi answers that its agent is already processing, which says the agent is awake in a turn of its own, and that turn
          // answers and settles a few looks after the answer.
          connection: connectionWhosePiIsAlreadyProcessing({
            sent,
            record: run.record,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The line went, and the run ended after the turn the agent had already started, never as one Pi refused a prompt.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('idle',);
        /**
         What the run's feed holds.
         */
        const feed = await wholeFeedOf(run,);
        expect(feed.find((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND)?.success,).toBe(false,);
        expect(String(feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('already in a turn',);
        // A line that met the agent's own turn was taken by nobody, so it spent nothing of the bound.
        expect(run.record.continuationsAfterACallWrittenAsText(),).toBe(0,);
      },
    },),
    it({
      name: 'sends one line, once, and ends the run idle when the answer to it is made of words, when its last answer is a report that'
        + ' ends by quoting a call written as text',
      fn: async () => {
        await using run = await startRunThatAnswered(A_REPORT_THAT_ENDS_BY_QUOTING_A_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          connection: connectionWhosePiAnswersWith({
            sent,
            record: run.record,
            text: RECOVERED_REPLY_TEXT,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // The report was whole and was taken for a call that was not made: it is sent the line once, answers it with words, and the run
        // ends one turn later as any run that answered does.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('idle',);
        expect((await wholeFeedOf(run,)).filter((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND).length,).toBe(1,);
      },
    },),
    it({
      name: 'sends one line once, ends the run idle when it is answered in words that the work is finished, and gives the way out in'
        + ' the sentence that line ends with, when its last answer is a report that ends by quoting a call written as text',
      fn: async () => {
        await using run = await startRunThatAnswered(A_REPORT_THAT_ENDS_BY_QUOTING_A_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          // A run that truly finished was sent the line because its report ended by quoting a call: it answers in words that its work
          // is finished, which is the way out the line gives it, and makes no call.
          connection: connectionWhosePiAnswersWith({
            sent,
            record: run.record,
            text: AN_ANSWER_THAT_ITS_WORK_IS_FINISHED,
          },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        // One line went, and the answer in words ended the run the way any answer does rather than holding it to its wall clock.
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('idle',);
        expect(sent[0],).toBe(LINE_THAT_ASKS_FOR_THE_CALL_AGAIN,);
        /**
         The sentence of the line that gives a run whose work is finished its way out, which is the line the run was sent.
         */
        const wayOut = theWayOutSentence();
        expect(sent[0],).toContain(wayOut,);
        // The sentence tells the run to make no call, which is what keeps a model from running a call it only quoted ...
        expect(wayOut,).toContain('no call',);
        // ... and to answer in words that it is finished, which is the answer this run gave.
        expect(wayOut,).toContain('finish',);
        /**
         What the run's summary says, which names the answer the line got.
         */
        const summary = run.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.lastAssistantText,).toBe(AN_ANSWER_THAT_ITS_WORK_IS_FINISHED,);
      },
    },),
    it({
      name: 'ends the run empty-answer, with the line counted once, when Pi answers nothing after the line',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          // The line went and Pi said nothing: the run's next look finds no answer to it, and no words of the run's own since.
          connection: connectionWhosePiStaysSilent({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(run.record.continuationsAfterACallWrittenAsText(),).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('empty-answer',);
        // Silence is no run that finished its task, whatever the run before the silence was doing.
        expect(endReason,).not.toBe('idle',);
      },
    },),
    it({
      name: 'ends the run wall-clock, with the line counted once, when the deadline passes while the line waits for its answer',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const endReason = await watchUntilEnded({
          // The line's turn never settles: its answer arrives only when the run's own deadline has passed.
          connection: connectionWhosePiAnswersAtTheDeadline({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: WALL_CLOCK_AFTER_THE_LINE_MILLISECONDS,
          },),
          inbox: run.inbox,
          deadline: Date.now() + WALL_CLOCK_AFTER_THE_LINE_MILLISECONDS,
        },);
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(run.record.continuationsAfterACallWrittenAsText(),).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('wall-clock',);
        // A run that ran out of time is no run that finished, however long it waited for the answer to its line.
        expect(endReason,).not.toBe('idle',);
      },
    },),
    it({
      name: 'ends the run pi-exited, with the line counted once, when the agent program exits after the line',
      fn: async () => {
        await using run = await startRunThatAnswered(THE_BASH_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which is the one line that asks for the call again.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 3, },);
        const endReason = await watchUntilEnded({
          // Pi leaves while the line waits for its answer, so no turn of the run's own is left to end it as one that finished.
          connection: connectionWhosePiExitsWithTheLine({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(sent.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(run.record.continuationsAfterACallWrittenAsText(),).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(endReason,).toBe('pi-exited',);
        // Pi's exit is no answer to the line, so the run cannot read as one whose agent finished its task.
        expect(endReason,).not.toBe('idle',);
      },
    },),
    it({
      name: 'sends nothing and ends idle when its last answer is a report that quotes a call written as text and goes on with words'
        + ' after it (guards the reading\'s scope, not the mend)',
      fn: async () => {
        await using run = await startRunThatAnswered(A_REPORT_QUOTING_A_CALL_WRITTEN_AS_TEXT,);
        /**
         The messages the watch sent, which a report that is whole must not draw.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(sent,).toEqual([],);
        expect(endReason,).toBe('idle',);
        expect((await wholeFeedOf(run,)).filter((entry,) => entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND),).toEqual([],);
      },
    },),
    it({
      name: 'sends nothing and ends empty-answer when its last answer said nothing, which is no call written as text',
      fn: async () => {
        await using run = await startRunThatAnswered('',);
        /**
         The messages the watch sent, which an answer of no words must not draw.
         */
        const sent: string[] = [];
        const bound = patienceOf({ looks: 2, },);
        const endReason = await watchUntilEnded({
          connection: answeringConnection({ sent, },),
          record: run.record,
          options: optionsOf({
            runFolder: run.runFolder,
            milliseconds: bound,
          },),
          inbox: run.inbox,
          deadline: Date.now() + bound,
        },);
        expect(sent,).toEqual([],);
        expect(endReason,).toBe('empty-answer',);
      },
    },),
    it({
      name: 'reads the last assistant message for a call written as text and no earlier one, and no message that made a call',
      fn: async () => {
        await using run = await startRun();
        observeAnAnswer({
          record: run.record,
          text: THE_BASH_CALL_WRITTEN_AS_TEXT,
        },);
        expect(run.record.lastAnswerEndedInACallWrittenAsText(),).toBe(true,);
        // The message held words, so it is not the empty answer the same record tells apart.
        expect(run.record.lastAnswerWasEmpty(),).toBe(false,);
        observeAnAnswer({
          record: run.record,
          text: RECOVERED_REPLY_TEXT,
        },);
        expect(run.record.lastAnswerEndedInACallWrittenAsText(),).toBe(false,);
        observeAnAnswer({
          record: run.record,
          text: THE_EDIT_CALL_WRITTEN_AS_TEXT,
        },);
        expect(run.record.lastAnswerEndedInACallWrittenAsText(),).toBe(true,);
        // The same text beside a call the message made is a call that was made, which nothing is sent for.
        run.record.observe({
          event: {
            type: 'message_end',
            message: {
              role: 'assistant',
              content: [
                {
                  type: 'text',
                  text: THE_EDIT_CALL_WRITTEN_AS_TEXT,
                },
                {
                  type: 'toolCall',
                  id: 'call_1',
                  name: 'bash',
                  arguments: { command: 'ls', },
                },
              ],
              stopReason: 'toolUse',
            },
          },
          declineDialog: refuseDialog,
        },);
        expect(run.record.lastAnswerEndedInACallWrittenAsText(),).toBe(false,);
      },
    },),

    //endregion A last answer that is only a call written as text

    //region A last stretch a quick run and a run with no wall clock never notice
    it({
      name: 'notices no last stretch on a run that finishes quickly, or one watched with no wall clock',
      fn: async () => {
        await using quick = await startRunThatAnswered('done',);
        const quickEnd = await watchUntilEnded({
          connection: answeringConnection(),
          record: quick.record,
          options: optionsOf({ runFolder: quick.runFolder, },),
          inbox: quick.inbox,
          deadline: Date.now() + RUN_MILLISECONDS,
        },);
        expect(quickEnd,).toBe('idle',);
        const quickSummary = quick.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(quickSummary.lastStretch,).toBeUndefined();
        expect(quickSummary.reportAfterCallCut,).toBeUndefined();
        await using noWallClock = await startRunThatAnswered('done',);
        const noWallClockEnd = await watchUntilEnded({
          connection: answeringConnection(),
          record: noWallClock.record,
          options: optionsOf({ runFolder: noWallClock.runFolder, },),
          inbox: noWallClock.inbox,
          deadline: Number.POSITIVE_INFINITY,
        },);
        expect(noWallClockEnd,).toBe('idle',);
        const noWallClockSummary = noWallClock.record.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(noWallClockSummary.lastStretch,).toBeUndefined();
        expect(noWallClockSummary.reportAfterCallCut,).toBeUndefined();
      },
    },),

    //endregion A last stretch a quick run and a run with no wall clock never notice

    //region A cut call's report is asked for before anything ends the run empty-answer
    it({
      name: 'does not end a run empty-answer after the abort settles it, and ends idle once the report the cut asked for arrives',
      fn: async () => {
        await using run = await startRunAtWork();
        run.record.observe({
          event: { type: 'turn_start', },
          declineDialog: refuseDialog,
        },);
        run.record.observe({
          event: {
            type: 'tool_execution_start',
            toolCallId: 'call-cut-1',
            toolName: 'bash',
            args: { command: 'cargo build --release', },
          },
          declineDialog: refuseDialog,
        },);
        /**
         The messages the watch sent, in order.
         */
        const sent: string[] = [];
        const deadline = Date.now() + CUT_REPORT_CONTROL_WALL_MILLISECONDS;
        const endReason = await watchUntilEnded({
          connection: connectionWhoseCutSettlesBeforeTheReportTurn({
            record: run.record,
            sent,
          },),
          record: run.record,
          options: {
            ...optionsOf({
              runFolder: run.runFolder,
              milliseconds: CUT_REPORT_CONTROL_WALL_MILLISECONDS,
            },),
            lastStretchSeconds: CUT_REPORT_CONTROL_RESERVE_SECONDS,
            reportReserveSeconds: CUT_REPORT_CONTROL_RESERVE_SECONDS,
          },
          inbox: run.inbox,
          deadline,
        },);
        expect(endReason,).toBe('idle',);
        expect(sent.some((message,) => message.includes('Write your report')),).toBe(true,);
        /**
         What the run's summary says of the cut and the report that followed it.
         */
        const summary = run.record.summarize({
          endReason,
          piExit: {},
          piHasExited: true,
          sessionStats: null,
        },);
        expect(summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(summary.reportAfterCallCut,).toBe(true,);
      },
    },),

    //endregion A cut call's report is asked for before anything ends the run empty-answer
  ],
},);
