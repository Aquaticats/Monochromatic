/**
 One `gh api` answer, read: the program run that produced it, the JSON it holds, and the moment one of its fields spells.

 The store beside this file asks GitHub about past runs and reads the answers here, so the two jobs are separate files: one
 knows how a read is retried and what an answer must be, and the other knows what a run list and a jobs list mean.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ProgramRunner,
} from './ci-push-checks-types.ts';

//region The words one refusal is carried in

/**
 What one read may say when it refuses, which the retries carry from attempt to attempt.
 */
type RefusalNote = {
  /**
   The sentence the caller is told when every attempt has failed.
   */
  message: string;
};

//endregion The words one refusal is carried in

//region Reading one answer

/**
 The parsed JSON of one `gh api` answer.

 @param options - what was asked, and what the program answered

 @returns the answer as a value

 @throws {@link SelectionError} when the program failed or its answer is not JSON, because a read that did not happen is
 never an empty read

 @example
 ```ts
 answerOf({ asked: 'the run list', run: { code: 0, stdout: '{"workflow_runs":[]}', stderr: '' } });
 ```
 */
/**
 The parsed JSON of one `gh api` answer.

 @param asked - what was asked, as a run log names it

 @param run - one run of the workflow

 @returns the answer as a value

 @throws {@link SelectionError} when the program failed or its answer is not JSON, because a read that did not happen is
 never an empty read

 @example
 ```ts
 answerOf({ asked: 'the run list', run: { code: 0, stdout: '{"workflow_runs":[]}', stderr: '' } });
 ```
 */
export function answerOf({
  asked,
  run,
}: {
  readonly asked: string;
  readonly run: {
    readonly code: number;
    readonly stdout: string;
    readonly stderr: string
  };
},): unknown {
  if (run.code !== 0) {
    throw new SelectionError(`${asked} could not be read (exit ${String(run.code,)}): ${run.stderr
      .trim()}`,);
  }
  try {
    return JSON.parse(run.stdout,);
  }
  catch (error) {
    throw new SelectionError(`${asked} was not JSON: ${String(error,)}`,);
  }
}

/**
 One `gh api` path, read with retries.

 @param options - the runner, the path asked for, and how many attempts one read may take

 @returns the parsed answer

 @throws {@link SelectionError} when every attempt failed or answered something that is not JSON

 @example
 ```ts
 await readApi({ runner, path: 'repos/o/r/actions/workflows/w.yml/runs', attempts: READ_ATTEMPTS });
 ```
 */
/**
 One `gh api` path, read with retries.

 @param runner - the program every read goes through

 @param path - the repository-relative path or the API path read

 @param attempts - how many times one read may be tried

 @returns the parsed answer

 @throws {@link SelectionError} when every attempt failed or answered something that is not JSON

 @example
 ```ts
 await readApi({ runner, path: 'repos/o/r/actions/workflows/w.yml/runs', attempts: READ_ATTEMPTS });
 ```
 */
export async function readApi({
  runner,
  path,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly path: string;
  readonly attempts: number;
},): Promise<unknown> {
  /**
   What the last attempt refused with, which is what the caller is told once every attempt has failed.
   */
  const refusal: RefusalNote = { message: `the Actions API read ${path} failed ${String(attempts,)} times`, };
  /* oxlint-disable eslint/no-await-in-loop -- the attempts are ordered fallbacks whose first success answers, so running them at once would spend the requests the ordering exists to save. */
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    try {
      return answerOf({
        asked: `the Actions API read ${path}`,
        run: await runner({
          program: 'gh',
          args: [
            'api',
            '--method',
            'GET',
            path,
          ],
        },),
      },);
    }
    catch (error) {
      if (Error.isError(error,)) refusal.message = error.message;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new SelectionError(refusal.message,);
}

//endregion Reading one answer

/**
 The moment one API answer spells, or nothing when it spells no moment this program can read.

 @param answer - one field of an API answer, which the API writes as a date and time

 @returns the moment it names, or {@link NOTHING_FOUND} for a field that is not text or does not parse

 @example
 ```ts
 momentOfAnswer('2026-12-06T17:07:59Z');
 ```
 */
export function momentOfAnswer(answer: unknown,): Absence<Date> {
  if ((typeof answer) !== 'string') return NOTHING_FOUND;
  /**
   What the text parses to, which is a number of milliseconds or not a number at all.
   */
  const moment = Date.parse(answer,);
  return Number.isNaN(moment,) ? NOTHING_FOUND : present(new Date(moment,),);
}
