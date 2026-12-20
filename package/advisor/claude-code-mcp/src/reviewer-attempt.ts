/**
 Runs one model attempt against the reviewer process boundary and classifies it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  reviewerArguments,
  reviewerEnvironment,
} from './reviewer-environment.ts';
import {
  interpretReviewerOutput,
  type InterpretedReviewerOutput,
} from './reviewer-output.ts';
import {
  runReviewerProcess,
  type ReviewerProcessOutcome,
} from './reviewer-process.ts';
import type { ReviewerRunOptions, } from './reviewer-types.ts';

//region Constants

/**
 Default reviewer executable resolved through the calling process's PATH.
 */
const DEFAULT_EXECUTABLE = 'claude';

//endregion Constants

//region Public API

/**
 Run one reviewer model attempt until its process ends or is stopped.

 @param model - model to ask for
 
 @param options - whole-call options

 @returns classified attempt with tokens, time and optional answer text

 @example
 ```ts
 await runReviewerAttempt({ model: 'fable', options });
 ```
 */
export async function runReviewerAttempt(
  {
    model,
    options,
  }: {
    readonly model: string;
    readonly options: ReviewerRunOptions;
  },
): Promise<InterpretedReviewerOutput> {
  /**
   Logger tagged for one model attempt.
   */
  const l = tagged({
    tag: runReviewerAttempt.name,
    l: diagnosticLogger,
  },);
  /**
   Executable to start for this attempt.
   */
  const executable = options.executable ?? DEFAULT_EXECUTABLE;
  /**
   Argument list for this model attempt.
   */
  const argumentList = reviewerArguments({
    model,
    ...(options.effort === undefined ? {} : { effort: options.effort, }),
  },);
  /**
   Filtered environment for the reviewer process.
   */
  const environment = reviewerEnvironment(options.environment ?? process.env,);
  l.debug(`starting ${executable} for model ${model} in ${options.cwd}`,);
  /**
   Process outcome from the reviewer boundary.
   */
  const outcome = await runReviewerProcess({
    executable,
    arguments: argumentList,
    cwd: options.cwd,
    environment,
    text: options.text,
    signal: options.signal,
    deadlineAtMs: options.deadlineAtMs,
  },);
  return interpretProcessOutcome({
    model,
    executable,
    outcome,
  },);
}

//endregion Public API

//region Classification

/**
 Turn one process outcome into a classified reviewer attempt.

 @param model - requested model identifier
 
 @param executable - executable name used in the start error
 
 @param outcome - process outcome from the reviewer boundary

 @returns classified attempt and optional answer text

 @example
 ```ts
 interpretProcessOutcome({ model: 'fable', executable: 'claude', outcome });
 ```
 */
function interpretProcessOutcome(
  {
    model,
    executable,
    outcome,
  }: {
    readonly model: string;
    readonly executable: string;
    readonly outcome: ReviewerProcessOutcome;
  },
): InterpretedReviewerOutput {
  /**
   Logger tagged for outcome classification.
   */
  const l = tagged({
    tag: interpretProcessOutcome.name,
    l: diagnosticLogger,
  },);
  if (outcome.kind === 'stopped') {
    /**
     Diagnostic reason for the stopped run.
     */
    const reason = outcome.reason === 'cancelled'
      ? 'the reviewer run was cancelled'
      : 'the reviewer run outlived the deadline';
    l.warn(`model ${model}: ${reason}`,);
    return {
      attempt: {
        model,
        outcome: outcome.reason,
        reason,
        durationMs: outcome.durationMs,
        ...(outcome.exitCode === undefined ? {} : { exitCode: outcome.exitCode, }),
        ...(outcome.signal === undefined ? {} : { signal: outcome.signal, }),
      },
    };
  }
  if (outcome.kind === 'spawn-error') {
    /**
     Diagnostic reason the executable did not start.
     */
    const reason = `could not start ${executable}: ${caughtValueText(outcome.error,)}`;
    l.warn(`model ${model}: ${reason}`,);
    return {
      attempt: {
        model,
        outcome: 'failed-start',
        reason,
        durationMs: outcome.durationMs,
      },
    };
  }
  /**
   Classified output from the closed process.
   */
  const interpreted = interpretReviewerOutput({
    stdoutText: outcome.stdoutText,
    model,
    durationMs: outcome.durationMs,
    ...(outcome.exitCode === undefined ? {} : { exitCode: outcome.exitCode, }),
    ...(outcome.signal === undefined ? {} : { signal: outcome.signal, }),
  },);
  l.debug(
    `model ${model} finished with ${interpreted.attempt
      .outcome} (stderr ${String(outcome.stderrText
        .length,)} characters)`,
  );
  return interpreted;
}

//endregion Classification
