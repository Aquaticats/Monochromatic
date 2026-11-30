/**
 What the stand-in Pi does with a prompt or a steer in a scenario about a failed attempt: the model error texts, each attempt
 after one, the recovery a reply makes, and the prompts Pi handles without running. The plays for the other scenarios, and the
 dispatcher that chooses between them, are beside this file.

 @module
 */

import { exit, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { POLL_MILLISECONDS, } from '../dist/final/node/index.mjs';
import { seen, } from './stand-in-pi-log-fixture.ts';
import { COMPACTION_FAILURE_TEXT, } from './stand-in-pi-compaction-plays-fixture.ts';
import {
  ALREADY_PROCESSING_TEXT,
  answer,
  assistantFailure,
  assistantReply,
  compactionStart,
  emit,
  emitErrorWithoutSettling,
  emitInOneWrite,
  failedCompaction,
  finishRun,
  finishRunInError,
  finishedCompaction,
  LONG_WAIT_ERROR_TEXT,
  MODEL_ERROR_TEXT,
  modelErrorPlay,
  PERMANENT_ERROR_TEXT,
  RECOVERED_REPLY,
  REFUSAL_FOR_SIZE_TEXT,
  TRANSIENT_ERROR_TEXT,
} from './stand-in-pi-records-fixture.ts';

/**
 Status a scenario exits with when it leaves on its own terms.
 */
const CLEAN_EXIT_STATUS = 0;

/**
 How many looks at the run Pi's leaving leaves room for, so a retry the driver scheduled is on its feed before Pi's exit is seen.
 */
const LOOKS_BEFORE_LEAVING = 3;

/**
 Milliseconds after the failed attempt at which Pi leaves, long enough for the driver to have scheduled the retry it owes and
 short enough that the wait is nowhere near the retry's own delay.
 */
const LEAVE_AFTER_FAILURE_MILLISECONDS = POLL_MILLISECONDS * LOOKS_BEFORE_LEAVING;

/**
 How many prompts Pi answers with a failed run before it is given a prompt that starts a run of its own.
 */
const FAILING_ATTEMPTS_BEFORE_A_LONG_RUN = 2;

/**
 Which prompt starts a run of its own, above the failing attempts.
 */
const PROMPT_THAT_STARTS_A_LONG_RUN = FAILING_ATTEMPTS_BEFORE_A_LONG_RUN + 1;

/**
 Which prompt a run that takes a few looks to reply answers, which the prompt before it hands to a Pi at rest.
 */
const PROMPT_ANSWERED_AFTER_A_FEW_LOOKS = 3;

/**
 Which prompt the driver sends as the retry that answers the first failed attempt, counting from one.
 */
const RETRY_AFTER_THE_FIRST_FAILED_ATTEMPT = 2;

/**
 The scenario whose retry prompt meets a turn the agent started by itself, and whose turn recovers the error that retry answers.
 */
export const RETRY_MEETS_ITS_OWN_TURN_SCENARIO = 'retry-meets-its-own-turn';

/**
 The scenario whose retry prompt meets a turn the agent started by itself, and whose turn ends on the same error again, so the
 retry the run owed goes after it.
 */
export const RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO = 'retry-meets-a-turn-that-failed-again';

/**
 Leaves this process after a delay, so a test can watch what the driver does in the wait before it goes.

 @param milliseconds - how long to stay
 */
async function leaveAfter(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
  exit(CLEAN_EXIT_STATUS,);
}

/**
 Finishes a run after a delay, so a test can see what the driver does while that run is still going.

 @param text - assistant's reply
 */
async function finishRunLater(text: string,): Promise<void> {
  await wait(LEAVE_AFTER_FAILURE_MILLISECONDS,);
  finishRun(text,);
}

/**
 Starts the agent's turn of its own, which is open when the retry prompt reaches Pi, and answers that prompt the way Pi answers one
 that meets a running turn: the agent is already processing.

 Pi had already begun that turn when the prompt arrived, so its events are written before the answer, which is the order Pi's own
 stream holds them in.

 @param id - command's identifier
 */
function startATurnOfItsOwnAndAnswerBusy(id: unknown,): void {
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit({
    type: 'response',
    id,
    success: false,
    error: ALREADY_PROCESSING_TEXT,
  },);
}

/**
 Ends the agent's own turn after a delay, with the reply that recovers the error.

 @param text - assistant's reply
 */
async function finishOwnTurnLater(text: string,): Promise<void> {
  await wait(LEAVE_AFTER_FAILURE_MILLISECONDS,);
  emit(assistantReply(text,),);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 Ends the agent's own turn after a delay, on the error the retry answers again.

 @param error - what the model said
 */
async function failOwnTurnLater(error: string,): Promise<void> {
  await wait(LEAVE_AFTER_FAILURE_MILLISECONDS,);
  emit(assistantFailure(error,),);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 The scenario whose turn ended on a refusal for size, which Pi then compacted the session after: the case the driver asks the
 session to go on after.
 */
export const REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO = 'refusal-for-size-then-compaction';

/**
 The scenario whose turn ended on a refusal for size that the same compaction could not get past, which keeps the ending a
 refusal nothing compacted after has.
 */
export const REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO = 'refusal-for-size-then-a-failed-compaction';

/**
 The scenario whose session met the same refusal again once the driver had asked it to go on.
 */
export const REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO = 'refusal-for-size-again-after-asking';

/**
 Writes a run whose turn ended on a refusal for size, followed by the compaction Pi makes after one and then by its settle, in the
 order the real feeds of 2026-11-29 hold them: `assistant` with `stop:error`, `compaction_start`, `compaction_end`, `settled`.

 @param ended - how the compaction that followed the refusal ended

 @example
 ```ts
 finishRefusedRun({ ended: 'finished', },);
 ```
 */
function finishRefusedRun({
  ended,
}: {
  readonly ended: 'finished' | 'failed'
},): void {
  emitErrorWithoutSettling(REFUSAL_FOR_SIZE_TEXT,);
  emit(compactionStart(),);
  emit((ended === 'finished') ? finishedCompaction() : failedCompaction({ errorMessage: COMPACTION_FAILURE_TEXT, },),);
  emit({ type: 'agent_settled', },);
}

/**
 The answer to a prompt the driver should never send, finished as a run that came back, so a test that expects an ending sees the
 one an ask nobody should have made earns.

 @param id - command's identifier
 */
function answerAnAskNobodyShouldMake(id: unknown,): void {
  answer({ id, },);
  finishRun(RECOVERED_REPLY,);
}

/**
 What each scenario about a failed attempt does with a prompt or a steer. A scenario missing from every map finishes a normal run.
 */
export const modelErrorPlays: ReadonlyMap<string, (id: unknown,) => void> = new Map<string, (id: unknown,) => void>([
  [
    'model-error',
    function endInError(id,): void {
      answer({ id, },);
      finishRunInError(MODEL_ERROR_TEXT,);
    },
  ],
  [
    'transient-error-then-success',
    modelErrorPlay({
      error: TRANSIENT_ERROR_TEXT,
      recovers: true,
    }),
  ],
  [
    'always-transient-error',
    modelErrorPlay({
      error: TRANSIENT_ERROR_TEXT,
      recovers: false,
    }),
  ],
  [
    'permanent-error',
    modelErrorPlay({
      error: PERMANENT_ERROR_TEXT,
      recovers: false,
    }),
  ],
  [
    'long-wait-error',
    modelErrorPlay({
      error: LONG_WAIT_ERROR_TEXT,
      recovers: false,
    }),
  ],
  [
    REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO,
    function goOnOnceTheSessionIsSmall(id: unknown,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRefusedRun({ ended: 'finished', },);
        return;
      }
      // The ask the driver makes once the transcript is compacted, which this session answers with work that carries on.
      answer({ id, },);
      finishRun(RECOVERED_REPLY,);
    },
  ],
  [
    REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO,
    function refuseWhereNoCompactionGotPastIt(id: unknown,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRefusedRun({ ended: 'failed', },);
        return;
      }
      answerAnAskNobodyShouldMake(id,);
    },
  ],
  [
    REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO,
    function refuseTheSameSizeAgain(id: unknown,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRefusedRun({ ended: 'finished', },);
        return;
      }
      if (seen.prompts === RETRY_AFTER_THE_FIRST_FAILED_ATTEMPT) {
        // The ask went, and the transcript Pi compacted to is still more than the member takes: the same refusal again, and no
        // compaction after this one.
        answer({ id, },);
        emitErrorWithoutSettling(REFUSAL_FOR_SIZE_TEXT,);
        emit({ type: 'agent_settled', },);
        return;
      }
      answerAnAskNobodyShouldMake(id,);
    },
  ],
  [
    'handled-retry',
    function handleTheRetry(id,): void {
      // The first attempt fails, and every retry after it is a prompt Pi consumes without starting a run or replying.
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      emit({
        type: 'response',
        id,
        success: true,
        data: { disposition: 'handled', },
      },);
    },
  ],
  [
    'busy-after-inbox',
    function startARunAndRefuseTheNextPrompt(id,): void {
      if (seen.prompts <= FAILING_ATTEMPTS_BEFORE_A_LONG_RUN) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      if (seen.prompts === PROMPT_THAT_STARTS_A_LONG_RUN) {
        // What a message from the inbox starts: a run that produces no assistant message and does not settle.
        answer({ id, },);
        emit({ type: 'agent_start', },);
        return;
      }
      emit({
        type: 'response',
        id,
        success: false,
        error: 'a run is already going',
      },);
    },
  ],
  [
    'exits-after-error',
    function endInErrorThenLeave(id,): void {
      answer({ id, },);
      finishRunInError(TRANSIENT_ERROR_TEXT,);
      void leaveAfter(LEAVE_AFTER_FAILURE_MILLISECONDS,);
    },
  ],
  [
    'spent-retries-then-inbox',
    function failTheAttemptsThenAnswerTheInbox(id,): void {
      if (seen.prompts < PROMPT_ANSWERED_AFTER_A_FEW_LOOKS) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      // What a message from the inbox starts: a run that takes a few looks to reply, so a driver that ended the run on the
      // retries it had spent would abort it before its reply arrived.
      answer({ id, },);
      emit({ type: 'agent_start', },);
      void finishRunLater(RECOVERED_REPLY,);
    },
  ],
  [
    'recovers-then-fails',
    function replyThenFailInOneRead(id,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      // One read holds Pi's answer and the whole run that followed it: a reply, and then a failure of the same run.
      emitInOneWrite([
        {
          type: 'response',
          id,
          success: true,
          data: {},
        },
        { type: 'agent_start', },
        { type: 'turn_start', },
        assistantReply(RECOVERED_REPLY,),
        { type: 'agent_end', },
        { type: 'turn_start', },
        assistantFailure(TRANSIENT_ERROR_TEXT,),
        { type: 'agent_settled', },
      ],);
    },
  ],
  [
    'recovered-error',
    function retryAfterError(id,): void {
      answer({ id, },);
      // The retry answers the error before Pi settles on it, which is what a recovering retry is: a settle in between would
      // leave the run's failure standing until the retry's reply cleared it, and a watch looking in that gap would end the run.
      emitErrorWithoutSettling(MODEL_ERROR_TEXT,);
      emit({ type: 'auto_retry_start', },);
      finishRun(RECOVERED_REPLY,);
    },
  ],
  [
    RETRY_MEETS_ITS_OWN_TURN_SCENARIO,
    function startATurnThatRecoversTheError(id,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      // The driver answered the settled failure with its retry prompt, and Pi had started a turn of its own by then. That turn
      // replies a few looks after the busy answer, and its reply is what recovers the error.
      startATurnOfItsOwnAndAnswerBusy(id,);
      void finishOwnTurnLater(RECOVERED_REPLY,);
    },
  ],
  [
    RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO,
    function startATurnThatFailsTheSameWayAgain(id,): void {
      if (seen.prompts === 1) {
        answer({ id, },);
        finishRunInError(TRANSIENT_ERROR_TEXT,);
        return;
      }
      if (seen.prompts === RETRY_AFTER_THE_FIRST_FAILED_ATTEMPT) {
        // The retry prompt meets the agent's own turn, which ends on the same error again a few looks later.
        startATurnOfItsOwnAndAnswerBusy(id,);
        void failOwnTurnLater(TRANSIENT_ERROR_TEXT,);
        return;
      }
      // The attempt the run owed, now that the turn that met it ended on the error it answers.
      answer({ id, },);
      finishRun(RECOVERED_REPLY,);
    },
  ],
],);
