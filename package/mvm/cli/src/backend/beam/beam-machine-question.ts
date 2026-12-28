/**
 Asks one short, bounded question of a running Beam machine: whether its guest
 start claim exists, which sending token the claim file names, and what exit
 status the command phase left in its status file.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { ExecResult, } from '../../exec.ts';
import {
  ExecutableNotFoundError,
} from '../../spawn-errors.ts';
import { RUN_COMMIT_COMMAND_STATUS_PATH, } from '../run-commit/run-commit-command-status.ts';
import { posixQuotedWord, } from '../run-report/guest-metrics-shell.ts';
import { beamExec, } from './exec.ts';

//region Constants

/**
 Milliseconds one short question to the machine may take, for a start-claim
 question or a lost-answer status read.

 A short `beam vm exec` answers in seconds, while the stuck call of issue 7333
 waited twenty-one minutes; this bound is short enough that such a wait ends
 here and long enough for an ordinary answer.
 */
export const MACHINE_QUESTION_TIMEOUT_MS = 15_000;

/**
 Environment variable overriding {@link MACHINE_QUESTION_TIMEOUT_MS} for tests
 that make one question hang without waiting the production bound.
 */
export const MACHINE_QUESTION_TIMEOUT_ENV: string = 'MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS';

/**
 Sentinel saying the guest left no readable command status file.
 */
export const NO_COMMAND_STATUS: unique symbol = Symbol('NO_COMMAND_STATUS: guest left no readable command status file',);

/**
 Highest exit status a guest process may report.
 */
const MAX_EXIT_STATUS = 255;

//endregion Constants

//region Shapes

/**
 One machine answer, or the reason no answer arrived within the question's
 bound.
 */
export type MachineAnswer =
  | {
    readonly kind: 'answered';
    readonly result: ExecResult;
  }
    | {
      readonly detail: string;
      readonly kind: 'no-answer';
    };

/**
 What reading the claim file came to.
 */
export type ClaimTokenAnswer =
  | { readonly kind: 'absent'; }
    | {
      readonly detail: string;
      readonly kind: 'no-answer';
    }
    | {
      readonly kind: 'token';
      readonly token: string;
    };

//endregion Shapes

//region Questions

/**
 Asks the machine one short question, bounded by its own deadline, and answers
 the guest result or the reason no answer came.

 @param deadlineMs - this question's own bound

 @param name - machine name without mvm's prefix

 @param words - guest question words

 @returns the guest answer or the reason no answer arrived

 @example
 ```ts
 const answer = await askBeamMachine({ deadlineMs: 15_000, name: 'dev-01', words: ['test -e /root/.claim'] });
 ```
 */
export async function askBeamMachine({
  deadlineMs,
  name,
  words,
}: {
  readonly deadlineMs: number;
  readonly name: string;
  readonly words: readonly string[];
},): Promise<MachineAnswer> {
  try {
    return {
      kind: 'answered',
      result: await beamExec({
        deadlineMs,
        name,
        words,
      },),
    };
  }
  catch (error: unknown) {
    if (error instanceof ExecutableNotFoundError)
      throw error;
    return {
      detail: caughtValueText(error,),
      kind: 'no-answer',
    };
  }
}

/**
 Reads the token written in a claim file, or says the file is absent or no
 answer arrived within the question's bound.

 @param deadlineMs - this question's own bound

 @param name - machine name without mvm's prefix

 @param path - guest claim file path

 @returns the claimed token, absence, or no answer

 @example
 ```ts
 const claim = await claimTokenOf({ deadlineMs: 15_000, name: 'dev-01', path: '/root/.claim' });
 ```
 */
export async function claimTokenOf({
  deadlineMs,
  name,
  path,
}: {
  readonly deadlineMs: number;
  readonly name: string;
  readonly path: string;
},): Promise<ClaimTokenAnswer> {
  /**
   Answer to the short question reading the claim file.
   */
  const answer = await askBeamMachine({
    deadlineMs,
    name,
    words: [`cat -- ${posixQuotedWord(path,)}`,],
  },);
  if (answer.kind === 'no-answer')
    return answer;
  if (answer.result
    .exitCode
    === 0) {
    return {
      kind: 'token',
      token: answer.result
        .stdout
        .trim(),
    };
  }
  if (answer.result
    .exitCode
    === 1)
    return { kind: 'absent', };
  return {
    detail: `cat exited ${String(answer.result
      .exitCode,)}`,
    kind: 'no-answer',
  };
}

/**
 Parses one guest status text into an exit status, or the no-status sentinel
 when it holds no whole status from zero to 255.

 @param text - trimmed text the guest status file held

 @returns the exit status, or {@link NO_COMMAND_STATUS}
 */
function commandStatusOf(text: string,): number | typeof NO_COMMAND_STATUS {
  if (text === '')
    return NO_COMMAND_STATUS;
  /**
   Numeric status read from the file.
   */
  const status = Number(text,);
  /**
   Whether the parsed number is a whole status.
   */
  const isInteger = Number.isInteger(status,);
  /**
   Whether the parsed number fits one exit status.
   */
  const inRange = (status >= 0) && (status <= MAX_EXIT_STATUS);
  /**
   Whether the text held only that status's digits, with no sign or decimal.
   */
  const sameDigits = String(status,) === text;
  if (
    (!isInteger)
      || (!inRange)
      || (!sameDigits)
  )
    return NO_COMMAND_STATUS;
  return status;
}

/**
 Reads the exit status the command phase left in the guest with one short exec,
 or answers {@link NO_COMMAND_STATUS} when the file is absent, not a status, or
 the short question got no answer within its bound.

 @param name - machine name without mvm's prefix

 @param questionTimeoutMs - bound of the short exec

 @returns the guest command's exit status, or the no-status sentinel

 @example
 ```ts
 const status = await streamedCommandStatusOnBeam({ name: 'dev-01', questionTimeoutMs: 15_000 });
 ```
 */
export async function streamedCommandStatusOnBeam({
  name,
  questionTimeoutMs,
}: {
  readonly name: string;
  readonly questionTimeoutMs: number;
},): Promise<number | typeof NO_COMMAND_STATUS> {
  /**
   What the short exec answered.
   */
  const answer = await askBeamMachine({
    deadlineMs: questionTimeoutMs,
    name,
    words: [`cat -- '${RUN_COMMIT_COMMAND_STATUS_PATH}'`,],
  },);
  if (answer.kind === 'no-answer')
    return NO_COMMAND_STATUS;
  if (answer.result
    .exitCode
    !== 0)
    return NO_COMMAND_STATUS;
  return commandStatusOf(answer.result
    .stdout
    .trim(),);
}

//endregion Questions
