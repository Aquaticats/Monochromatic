/**
 Answering one model error with another attempt, or ending the run on it: the delay, what Pi is sent, and how many attempts a run
 may make.

 One attempt answers no failure's wait: the ask that follows a refusal for size Pi compacted the transcript after. Nothing has to
 pass for it, so it goes at the next look, and the transcript Pi compacted is the whole difference it makes.

 @module
 */

import { foundTheAgentAlreadyAwake, } from './a-busy-answer-of-pi.ts';
import {
  ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE,
  MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS,
} from './driver-constants.ts';
import type {
  CommandAnswer,
  RecordOfPiRun,
  RetryTaken,
  RunProgress,
} from './driver-types.ts';
import {
  millisecondsLeftUntil,
} from './deadline.ts';
import { fieldsOf, } from './read-pi-fields.ts';
import { askToGoOnAfterARefusal, } from './asking-a-session-to-go-on-after-a-refusal.ts';
import {
  continuationPromptOf,
  driverRetries,
  isRateLimit,
  kindOfModelError,
  retryDelayMilliseconds,
  waitAskedByProvider,
} from './retries-of-a-model-error.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 Where the watch stands with a model error: nothing to answer, an attempt it owes and is waiting to send, or an attempt that has
 gone and has not ended.
 */
export type RetryWaiting = {
  /**
   The attempt this watch owes: when it may go, and the failure it answers. Its absence means no attempt is waiting.
   */
  owed?: {
    /**
     When the attempt may go, as milliseconds since the epoch.
     */
    readonly at: number;

    /**
     What the model said when its message ended in the error this attempt answers, kept so the prompt names the failure the
     attempt was scheduled for rather than whichever one a later settle names.
     */
    readonly problem: string;
  };

  /**
   How many settles Pi had produced when this attempt went. The attempt's own settle is the first one after that count, and
   until one comes the error the attempt answers is neither counted again nor answered again.
   */
  settlesAtAttempt?: number;
};

/**
 An attempt to answer a model error with: the prompt Pi is given, which attempt it is under the bound it sits in, and what it
 answers.
 */
type AttemptToSend = {
  /**
   The prompt Pi is given.
   */
  readonly prompt: string;

  /**
   Which attempt this is, counting from one, within the bound it sits in.
   */
  readonly number: number;

  /**
   How many attempts of this kind the run allows, so the feed line says which bound this one sits under.
   */
  readonly of: number;

  /**
   Milliseconds the driver waits before this attempt.
   */
  readonly delayMilliseconds: number;

  /**
   What Pi reported of the compaction that finished after the refusal this attempt answers, when this attempt is the ask that
   follows one. Absent for every other attempt.
   */
  readonly compactionAfterTheRefusal?: { readonly reason: string };
};

/**
 Sends the continuation prompt that answers a model error with another attempt, and counts the attempt once it has gone.

 @param watch - watch request

 @param retry - where the watch stands with the model error this attempt answers

 @param problem - what the model said when its message ended in an error

 @param attempt - the attempt to send: its prompt, its number, the bound it sits in, its wait, and the compaction it follows

 @returns why the run is over, or that it goes on
 */
async function answerWithAnotherAttempt(
  {
    watch,
    retry,
    problem,
    attempt: toSend,
  }: {
    readonly watch: WatchRequest;
    readonly retry: RetryWaiting;
    readonly problem: string;
    readonly attempt: AttemptToSend
  },
): Promise<RunProgress> {
  /**
   How many settles Pi had produced before this attempt was sent, so the attempt's own settle is told from the one before it.
   */
  const settlesBefore = watch.record
    .settledCount();
  /**
   How many replies had succeeded before this attempt was sent. Pi's answer to the command can arrive in the same read as the
   events of the run it started, so both counts are read before the send.
   */
  const answersBefore = watch.record
    .answersTaken();
  /**
   Pi's answer, waited for within the run's own deadline.
   */
  const answer = await watch.connection
    .send({
      command: {
        type: 'prompt',
        message: toSend.prompt,
      },
      deadline: watch.deadline,
    },);
  // A turn Pi started of its own between the look that found it resting and this prompt answers the prompt as its agent being
  // already processing. Nothing was refused and no attempt was made, so nothing is counted: the turn that met the prompt may
  // recover the error this attempt answers, which is exactly what the attempt was waiting for. The attempt stays owed, and the
  // look after that turn settles reads what stands then. Counting it here would spend an attempt on a prompt Pi did not take.
  if (foundTheAgentAlreadyAwake({ answer, },)) {
    noteRetryAnswer({
      answer,
      record: watch.record,
    },);
    watch.record
      .note({
        kind: 'problem',
        problem: 'Pi was already in a turn of its own when the retry prompt went, so the prompt was not taken and no attempt was '
          + 'counted for it: the run stays up until that turn settles, and the error is answered again then if it still stands',
      },);
    // The run stays up for that turn on the read above: Pi is at work until its settle, so no look sends another prompt into it.
    return 'still-running';
  }
  // The attempt is counted here rather than when it was scheduled: a wait the wall clock, the stop file or Pi's exit cuts short
  // leaves a model error standing with no attempt behind it, and the summary must not name an attempt nobody made.
  watch.record
    .countRetry({
      attempt: toSend.number,
      of: toSend.of,
      delayMilliseconds: toSend.delayMilliseconds,
      kind: kindOfModelError(problem,),
      problem,
      answersBefore,
      ...(toSend.compactionAfterTheRefusal === undefined
        ? {}
        : { compactionAfterTheRefusal: toSend.compactionAfterTheRefusal, }),
    },);
  /**
   What Pi did with the prompt, or what the driver's own bound named instead.
   */
  const disposition = noteRetryAnswer({
    answer,
    record: watch.record,
  },);
  delete retry.owed;
  retry.settlesAtAttempt = settlesBefore;
  if (answer.ending === 'deadline') {
    return 'wall-clock';
  }
  if (answer.ending === 'pi-exited') {
    return 'pi-exited';
  }
  /**
   Whether Pi refused the prompt itself, or the driver's own silence bound ended the wait.
   */
  if ((answer.ending === 'silence') || (answeredRefusal(answer,))) {
    // Pi refused nothing when the driver's own bound ended the wait, which the run's deadline may be what brought on.
    if (millisecondsLeftUntil(watch.deadline,) === 0) {
      return 'wall-clock';
    }
    return answeredPartlyByACompaction(answer,) ? 'compaction-failed' : 'prompt-rejected';
  }
  if (disposition === 'handled') {
    watch.record
      .countHandledPrompt();
  }
  return 'still-running';
}

/**
 Tells whether a compaction Pi reported failing is why this wait ended rather than a prompt Pi refused.

 @param answer - how waiting for Pi's answer ended

 @returns whether the wait saw a compaction fail
 */
function answeredPartlyByACompaction(answer: CommandAnswer,): boolean {
  if (answer.ending !== 'silence') {
    return false;
  }
  /**
   What Pi said of a compaction this wait saw fail.
   */
  const { compactionProblem } = answer;
  return compactionProblem !== undefined;
}

/**
 Tells whether Pi refused the prompt itself.

 @param answer - how waiting for Pi's answer ended

 @returns whether Pi answered with a refusal
 */
function answeredRefusal(answer: CommandAnswer,): boolean {
  if (answer.ending !== 'answered') {
    return false;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.success === false;
}

/**
 Notes on the feed what Pi made of the retry prompt, including the bound that ended the wait when Pi answered nothing.

 @param answer - how waiting for Pi's answer ended

 @param record - run's record

 @returns what Pi said it did with the prompt, which is nothing when Pi said nothing at all
 */
function noteRetryAnswer({
  answer,
  record,
}: {
  readonly answer: CommandAnswer;
  readonly record: RecordOfPiRun
},): unknown {
  if (answer.ending !== 'answered') {
    record.note({
      kind: 'retry_prompt',
      success: false,
      error: answer.problem,
    },);
    return undefined;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record: answered } = answer;
  /**
   What Pi did with the prompt.
   */
  const { disposition, } = fieldsOf(answered.data,);
  record.note({
    kind: 'retry_prompt',
    success: answered.success ?? false,
    disposition,
    error: answered.error ?? null,
  },);
  return disposition;
}

/**
 Answers one model error with another attempt, when another attempt may fix it, or ends the run on it.

 A 429 is never answered here, in any form it comes: Pi's own automatic retry makes its attempts at a rate limit, a concurrency
 limit and a quota, and a run meets such an error only once that retry gave up on it.

 A failure another attempt may fix is waited out and then answered with a continuation prompt: Pi drops an assistant message
 that ended in an error when it builds the request for the model, so the attempt reads the last state the model produced
 successfully. A refusal for size is answered at once, and only when Pi compacted the transcript after it, with a prompt that says
 what happened and asks for nothing new. The delay grows with each attempt and is cut to the time the run has left, so no attempt
 is waited for past the run's own wall clock, and an attempt that falls due once that clock has passed is not sent at all. The
 attempt also waits for
 Pi to rest: a prompt handed to a Pi that is at work is queued behind that run
 or refused, and the error it answers may yet be recovered by that run's own reply. For the same reason nothing is decided on the
 failure while Pi is at work. A turn Pi starts between that look and the prompt answers it with Pi's busy error, which refuses
 nothing: no attempt is counted for it, the run waits for that turn to settle, and the look after it reads what stands then, so a
 turn that recovered the error needs no attempt and one that ended on it gets the attempt the run owed. Once the retries a run
 allows have gone, and Pi is at rest, the run ends on the error, as it ended before any of this existed. A run asks its session to
 go on after a refusal for size once, so a session that meets that refusal again ends the run, and the summary names both attempts.

 @param watch - watch request

 @param retry - where the watch stands with the model error it is answering

 @returns why the run is over, or that it goes on

 @example
 ```ts
 const progress = await answerModelError({ watch, retry, },);
 ```
 */
export async function answerModelError(
  {
    watch,
    retry,
  }: {
    readonly watch: WatchRequest;
    readonly retry: RetryWaiting
  },
): Promise<RunProgress> {
  /**
   How many settles Pi had produced when the last attempt went, if one has gone.
   */
  const { settlesAtAttempt, } = retry;
  if (settlesAtAttempt !== undefined) {
    /**
     How many settles Pi has produced, which tells whether the attempt that went has ended.
     */
    const settled = watch.record
      .settledCount();
    if (settled <= settlesAtAttempt) {
      // An attempt has gone and Pi has not finished with it: the attempt's own settle is what tells the driver whether the
      // failure it answered is recovered, so nothing else is scheduled or sent until one comes.
      return 'still-running';
    }
    delete retry.settlesAtAttempt;
  }
  // Nothing here decides the run while Pi is at work: its reply may recover the error or name a different one, and ending the
  // run now would abort a run whose message is already off the inbox.
  if (watch.record
    .isRunning()) {
    return 'still-running';
  }
  /**
   The error Pi settled on, when nothing after it recovered.
   */
  const failure = watch.record
    .unrecoveredModelError();
  /**
   The attempt this watch owes, when one is waiting.
   */
  const { owed, } = retry;
  if (owed !== undefined) {
    if ((!failure.failed) || (failure.problem !== owed.problem)) {
      // The failure this attempt was scheduled for is recovered or replaced, so the wait owed to it is dropped and what stands
      // now is read afresh below: its own kind, its own wait, and its own place in what the run allows.
      delete retry.owed;
    }
    else if (Date.now() < owed.at) {
      return 'still-running';
    }
    else if (millisecondsLeftUntil(watch.deadline,) === 0) {
      // A look reads the run's limits and then answers the error it found, and the delay owed to that error is cut to the time
      // the run had left, so an attempt falls due at the very moment the run's wall clock passes. A prompt sent then starts a
      // turn no bound covers, and the run ends on its wall clock at this same look, so the attempt is not sent. On 2026-11-12 a
      // look whose folder read straddled that moment sent one, and the run's own test saw a retry it never reached.
      return 'wall-clock';
    }
    else {
      /**
       Which attempt this is, counting from one.
       */
      const attempt = watch.record
        .retriesTaken()
        + 1;
      return await answerWithAnotherAttempt({
        watch,
        retry,
        problem: owed.problem,
        attempt: {
          prompt: continuationPromptOf({ problem: owed.problem, },),
          number: attempt,
          of: watch.options
            .retryCap,
          delayMilliseconds: retryDelayMilliseconds({
            problem: owed.problem,
            retryNumber: attempt,
            baseSeconds: watch.options
              .retryBaseSeconds,
          },),
        },
      },);
    }
  }
  if (!failure.failed) {
    return 'still-running';
  }
  /**
   What kind of failure the model named.
   */
  const kind = kindOfModelError(failure.problem,);
  /**
   What the driver does about a refusal for size: ask the session to go on when Pi compacted the transcript after it, and ask
   nothing otherwise.
   */
  const ask = askToGoOnAfterARefusal({
    kind,
    problem: failure.problem,
    compaction: watch.record
      .compactionAfterTheRefusal(),
  },);
  if (ask.asked) {
    /**
     How many times the run has asked its session to go on already.
     */
    const askedSoFar = watch.record
      .asksToGoOnTaken();
    if (askedSoFar < ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE) {
      // No wait sits before this attempt: nothing about the provider has to pass, and the transcript Pi compacted is already in
      // the session, so the request that follows reads it at once.
      return await answerWithAnotherAttempt({
        watch,
        retry,
        problem: failure.problem,
        attempt: {
          prompt: ask.prompt,
          number: askedSoFar + 1,
          of: ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE,
          delayMilliseconds: 0,
          compactionAfterTheRefusal: { reason: ask.compactionReason, },
        },
      },);
    }
    // The session met the same refusal again after the run asked it to go on, so the transcript Pi compacted to is still more
    // than the member takes: a second request built from it earns the same answer, and the run ends on the refusal.
    watch.record
      .note({
        kind: 'problem',
        problem: `the session refused the request for its size again after the driver asked it to go on once, on the transcript Pi`
          + ` compacted (${ask.compactionReason}), so no further ask was made`,
      },);
    return 'model-error';
  }
  if (!driverRetries({
    kind,
    problem: failure.problem,
  },)) {
    // A 429 in any form is Pi's own automatic retry's to answer: the driver re-prompts none of them and waits none of them out,
    // so the run ends on what Pi reported when its own retry gave up.
    if (isRateLimit(kind,)) {
      watch.record
        .note({
          kind: 'problem',
          problem: 'the model error names a rate limit, which the driver leaves to Pi\'s own automatic retry, so no attempt was made at it here',
        },);
    }
    return 'model-error';
  }
  /**
   How many attempts after a model error the run has made already.
   */
  const taken = watch.record
    .retriesTaken();
  if (taken
    >= watch.options
      .retryCap) {
    return 'model-error';
  }
  /**
   The wait the provider asked for, when it named one.
   */
  const asked = waitAskedByProvider(failure.problem,);
  if (asked.asked && (asked.milliseconds > MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS)) {
    // A provider that asks for longer than the largest delay is not retried inside its window: an attempt early in it reaches
    // the same answer, so the run ends on the error and a later run takes it up once the window has passed.
    watch.record
      .note({
        kind: 'problem',
        problem: `the provider asked for a wait of ${String(asked.milliseconds,)} ms, longer than the ${String(MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS,)} ms a retry waits, so no further attempt was made`,
      },);
    return 'model-error';
  }
  /**
   How long this attempt waits, which is what the feed records for it once it goes.
   */
  retry.owed = {
    at: Date.now() + Math.min(
      retryDelayMilliseconds({
        problem: failure.problem,
        retryNumber: taken + 1,
        baseSeconds: watch.options
          .retryBaseSeconds,
      },),
      millisecondsLeftUntil(watch.deadline,),
    ),
    problem: failure.problem,
  };
  return 'still-running';
}
