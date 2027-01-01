/**
 What a hook's standard output says.

 @module
 */

import type { HookRun, } from './hook-process-run.ts';
import type { ReadonlyDeep, } from 'type-fest';

/**
 The fields a hook's JSON answer can hold, of those these tests read.
 */
export type HookAnswer = Readonly<{
  hookSpecificOutput?: Readonly<{
    hookEventName?: string;
    additionalContext?: string;
    permissionDecision?: string;
    permissionDecisionReason?: string;
    updatedInput?: Readonly<{
      command?: string;
      timeout?: number;
    }>;
    updatedToolOutput?: Readonly<Record<string, unknown>>;
  }>;
  systemMessage?: string;
  decision?: string;
  reason?: string;
  continue?: boolean;
}>;

/**
 Thrown when a run holds no answer to read: the hook failed, or said nothing where an answer was expected.
 */
export class NoHookAnswerError extends Error {
  /**
   Builds the error naming the exit status and both streams.

   @param run - the run without an answer
   */
  constructor({ run, }: { readonly run: ReadonlyDeep<HookRun>; },) {
    super(
      `no hook answer: exit ${String(run.exitCode,)}, standard output ${JSON.stringify(run.answerText,)}, standard error ${
        JSON.stringify(run.errorText,)
      }`,
    );
    this.name = 'NoHookAnswerError';
  }
}

/**
 Reads the JSON answer of a hook that ran to a successful end.

 @param run - a finished hook run

 @returns the parsed answer

 @throws {@link NoHookAnswerError} when the hook failed or wrote nothing

 @example
 ```ts
 answerOf(run,).hookSpecificOutput?.permissionDecision; // 'deny'
 ```
 */
export function answerOf(run: ReadonlyDeep<HookRun>,): HookAnswer {
  if ((run.exitCode !== 0) || (run.answerText === ''))
    throw new NoHookAnswerError({ run, },);
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the tests assert every field they read, so a wrong shape fails them
  return JSON.parse(run.answerText,) as HookAnswer;
}
