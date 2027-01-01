/**
 Runs a reviewer over an ordered model list until one model answers.

 Input too large returns at once so the caller can cut the text and send again;
 each other model failure asks the next model;
 a cancel,
 the shared deadline and an exhausted list throw an
 {@link AdvisorReviewerError} carrying every attempt.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import { runReviewerAttempt, } from './reviewer-attempt.ts';
import { AdvisorReviewerError, } from './reviewer-error.ts';
import type {
  ReviewerAttempt,
  ReviewerFallback,
  ReviewerRunOptions,
  ReviewerRunResult,
} from './reviewer-types.ts';

//region Public API

/**
 Run a reviewer over the ordered model list until one model answers.

 @param options - text, ordered models, folder, signal, shared deadline, optional effort and injectable executable and environment

 @returns answer with reported model, earlier fallback reasons and every attempt, or a size refusal

 @throws {@link AdvisorReviewerError} when cancelled, the deadline elapses or no model answers

 @example
 ```ts
 const result = await runReviewer({
   text: 'conversation',
   models: ['fable', 'opus'],
   cwd: projectFolder,
   signal: controller.signal,
   deadlineAtMs: Date.now() + 600_000,
 });
 ```
 */
export async function runReviewer(options: ReviewerRunOptions,): Promise<ReviewerRunResult> {
  /**
   Logger tagged for the whole call.
   */
  const l = tagged({
    tag: runReviewer.name,
    l: diagnosticLogger,
  },);
  /**
   Ordered models from the call options.
   */
  const { models, } = options;
  /**
   Caller cancellation signal.
   */
  const { signal, } = options;
  /**
   Shared absolute call deadline.
   */
  const { deadlineAtMs, } = options;
  if (models.length === 0)
    throw new Error('advisor reviewer: the ordered model list is empty',);
  if (signal.aborted) {
    throw new AdvisorReviewerError({
      kind: 'cancelled',
      attempts: [],
      message: 'advisor reviewer: the call was cancelled before it started',
    },);
  }
  if (Date.now() >= deadlineAtMs) {
    throw new AdvisorReviewerError({
      kind: 'deadline',
      attempts: [],
      message: 'advisor reviewer: the call started at or after its deadline',
    },);
  }

  /**

   Every attempt made in order.

   */
  const attempts: ReviewerAttempt[] = [];
  /**
   Reasons earlier models in the list did not answer.
   */
  const fallbacks: ReviewerFallback[] = [];
  for (const model of models) {
    if (signal.aborted) {
      l.warn(`call cancelled before asking model ${model}`,);
      throw new AdvisorReviewerError({
        kind: 'cancelled',
        attempts: [...attempts,],
        message: `advisor reviewer: call cancelled before asking model ${model}`,
      },);
    }
    if (Date.now() >= deadlineAtMs) {
      l.warn(`deadline elapsed before asking model ${model}`,);
      throw new AdvisorReviewerError({
        kind: 'deadline',
        attempts: [...attempts,],
        message: `advisor reviewer: deadline elapsed before asking model ${model}`,
      },);
    }

    /**
     Interpreted result of this model attempt.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- fallback asks models one after another so the next starts only after the previous failed */
    const interpreted = await runReviewerAttempt({
      model,
      options,
    },);
    /**
     Classified attempt record.
     */
    const { attempt, } = interpreted;
    attempts.push(attempt,);

    if (attempt.outcome === 'answered') {
      /**
       Model name the run reported for the answering model.
       */
      const { reportedModel, } = attempt;
      /**
       Context window the run reported for the answering model, when it did.
       */
      const { contextWindow, } = attempt;
      /**
       Answer text from the successful attempt.
       */
      const { answer, } = interpreted;
      if ((reportedModel === undefined) || (answer === undefined)) {
        throw new Error(
          `advisor reviewer: model ${model} answered without a reported model name or answer text`,
        );
      }
      /**
       Completed review result.
       */
      const result: ReviewerRunResult = {
        status: 'answered',
        answer,
        model: reportedModel,
        ...(contextWindow === undefined ? {} : { contextWindow, }),
        requestedModel: model,
        fallbacks: [...fallbacks,],
        attempts: [...attempts,],
      };
      return result;
    }

    if (attempt.outcome === 'input-too-large') {
      l.debug(`model ${model} refused the input as too large`,);
      return {
        status: 'input-too-large',
        model,
        reason: attempt.reason ?? 'input too large',
        attempts: [...attempts,],
      };
    }

    if ((attempt.outcome === 'cancelled') || (attempt.outcome === 'deadline')) {
      /**
       Whole-call failure kind matching the stopped attempt.
       */
      const kind = attempt.outcome === 'cancelled' ? 'cancelled' : 'deadline';
      /**
       Diagnostic reason from the attempt.
       */
      const reason = attempt.reason ?? kind;
      throw new AdvisorReviewerError({
        kind,
        attempts: [...attempts,],
        message: `advisor reviewer: ${reason} while asking model ${model}`,
      },);
    }

    fallbacks.push({
      model,
      outcome: attempt.outcome,
      reason: attempt.reason ?? attempt.outcome,
    },);
    l.warn(`model ${model} did not answer: ${attempt.outcome}`,);
  }

  throw new AdvisorReviewerError({
    kind: 'exhausted',
    attempts: [...attempts,],
    message: exhaustedMessage(attempts,),
  },);
}

//endregion Public API

//region Helpers

/**
 Build the exhausted-call diagnostic message from every attempt.

 @param attempts - attempts made in order

 @returns one-line summary naming every model and its outcome

 @example
 ```ts
 exhaustedMessage(attempts);
 ```
 */
function exhaustedMessage(attempts: readonly ReviewerAttempt[],): string {
  /**
   One description per attempt.
   */
  const parts = attempts.map(function describeAttempt(attempt,): string {
    return `${attempt.model}: ${attempt.outcome}${attempt.reason === undefined ? '' : ` (${attempt.reason})`}`;
  },);
  return `advisor reviewer: no model answered; ${parts.join('; ',)}`;
}

//endregion Helpers
