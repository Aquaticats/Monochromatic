/**
 How a round's newest run ended, as a session waiting on the round reads it: finished on its own terms, ended for a reason a
 session must act on, or cut by the writer pool, which the loop that starts cut rounds again owns.

 The reason alone is the whole test for the first two answers, which is why a summary the driver wrote with its fields withheld still
 answers: `endReason` is there whatever else is not. The error a run ended on is read only to tell a cut from a model error no loop
 resumes, and by the gate's own test: a virtual writer whose every member is held and a flex pool over its account's limit are the
 two the gate already counts a cut by, and any other error is a round a person must act on, so silence is never the answer for it.

 A summary the driver writes is whole or not there at all. A folder holding one that is not is evidence of nothing, so this refuses
 it rather than announce it, which would read as a round to act on, or stay silent about it, which would read as a cut.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { endedOnItsOwnTerms, } from './end-reasons.ts';
import { isRecord, } from './read-pi-fields.ts';
import { cutByItsError, } from './whether-a-held-batch-may-start-this-pass.ts';

/**
 The words the record gives for `empty-answer`, which is the one reason whose line tells a session what to do about the run: such a
 run is not finished, no loop resumes it, and the session's wait names it so that it is resumed with a note.

 They are copied from the handover's entry of 2026-12-03T02:14:48-05:00. That entry stands in no file any more, because the handover
 rewrites its state entries: the text is in commit `89b46b08d5`'s parent of `doc/handover/cli-git-rust-implementation.md`.
 */
export const EMPTY_ANSWER_SENTENCE =
  'such a run is not finished, no loop resumes it, and the session\'s wait names it so that it is resumed with a note.';

/**
 How a round's newest run ended: one of three answers, and one line each for the two a session acts on.

 `finished` is a run that ended on its own terms, by the package's own set of clean ends. `did-not-finish` is a run that ended for any
 other reason, a model error no loop resumes included. `cut` is a run the writer pool cut, which the loop that starts cut rounds again
 owns, so a wait says nothing about it at all.
 */
export type EndingOfARound =
  | {
    readonly answer: 'finished';

    /**
     The reason the run ended with, which is one of the package's clean ends.
     */
    readonly endReason: string;
  }
    | {
      readonly answer: 'did-not-finish';

    /**
     The reason the run ended with, which is the reason its line names.
     */
      readonly endReason: string;
    }
    | {
      readonly answer: 'cut';
    };

/**
 A summary whose reason cannot be read, which is no summary a run's driver wrote.
 */
export class SummaryNotWholeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'SummaryNotWholeError';
}

/**
 Says why a summary cannot be read, in the words a reader acts on.

 @param summaryPath - the summary's path, which is what a reader looks at

 @param problem - what is wrong with the file

 @returns the message

 @example
 ```ts
 const problem = notWholeProblemOf({ summaryPath: '/runs/a-1/summary.json', problem: 'it is not JSON' },);
 ```
 */
export function notWholeProblemOf({
  summaryPath,
  problem,
}: {
  readonly summaryPath: string;
  readonly problem: string;
},): string {
  return `${summaryPath} holds a summary whose end reason could not be read (${problem}), so this wait cannot tell a round that finished from one a cut only ended. A run's driver writes a whole summary or none, so this file is no run's record a wait may read: read that folder, and write the summary whole or move that folder aside, before this wait is asked about the round again.`;
}

/**
 Reads a summary's text as JSON, refusing a file that is not JSON at all.

 @param summaryShown - the summary, as it was written

 @param summaryPath - the summary's path, which a refusal names

 @returns the file as JSON, of any shape

 @throws SummaryNotWholeError when the file is not JSON

 @example
 ```ts
 const json = jsonInSummary({ summaryShown: '{"endReason":"idle"}', summaryPath: '/runs/a-1/summary.json' },);
 ```
 */
function jsonInSummary({
  summaryShown,
  summaryPath,
}: {
  readonly summaryShown: string;
  readonly summaryPath: string;
},): unknown {
  try {
    return JSON.parse(summaryShown,) as unknown;
  }
  catch (error) {
    throw new SummaryNotWholeError(notWholeProblemOf({
      summaryPath,
      problem: `it is not JSON (${caughtValueText(error,)})`,
    },),);
  }
}

/**
 Reads a summary as the record of how its run ended, refusing a file that is no record at all.

 @param summaryShown - the summary, as it was written

 @param summaryPath - the summary's path, which a refusal names

 @returns the summary's fields

 @throws SummaryNotWholeError when the file is not one JSON object

 @example
 ```ts
 const summary = fieldsOfSummary({ summaryShown: '{"endReason":"idle"}', summaryPath: '/runs/a-1/summary.json' },);
 ```
 */
function fieldsOfSummary({
  summaryShown,
  summaryPath,
}: {
  readonly summaryShown: string;
  readonly summaryPath: string;
},): Readonly<Record<string, unknown>> {
  /**
   The file as JSON.
   */
  const summary = jsonInSummary({
    summaryShown,
    summaryPath,
  },);
  if (!isRecord(summary,)) {
    throw new SummaryNotWholeError(notWholeProblemOf({
      summaryPath,
      problem: 'it holds no fields, and a whole summary is one JSON object',
    },),);
  }
  return summary;
}

/**
 Reads the error a run ended on, as the gate that counts a cut reads it: a field that is a string, or nothing at all.

 @param summary - the summary's fields

 @returns the error, or an empty string for a summary that names none

 @example
 ```ts
 const modelError = modelErrorIn({ endReason: 'model-error' });
 ```
 */
function modelErrorIn(summary: Readonly<Record<string, unknown>>,): string {
  return ((typeof summary.modelError) === 'string') ? summary.modelError : '';
}

/**
 Reads how a round's newest run ended, from the summary it left.

 @param summaryShown - the summary, as it was written

 @param summaryPath - the summary's path, which a refusal names

 @returns the ending, or nothing at all for a summary that holds no reason to read

 @throws SummaryNotWholeError when the summary's reason cannot be read

 @example
 ```ts
 const { ending } = endingOfANewestRun({ summaryShown: '{"endReason":"idle"}', summaryPath: '/runs/a-1/summary.json' },);
 ```
 */
export function endingOfANewestRun({
  summaryShown,
  summaryPath,
}: {
  readonly summaryShown: string;
  readonly summaryPath: string;
},): { readonly ending?: EndingOfARound } {
  /**
   The summary's fields.
   */
  const summary = fieldsOfSummary({
    summaryShown,
    summaryPath,
  },);
  /**
   The reason the run ended with, which every whole summary carries.
   */
  const { endReason, } = summary;
  if ((typeof endReason) !== 'string') {
    throw new SummaryNotWholeError(notWholeProblemOf({
      summaryPath,
      problem: 'it holds no endReason string, which every whole summary carries',
    },),);
  }
  if (endedOnItsOwnTerms(endReason,)) {
    return { ending: {
      answer: 'finished',
      endReason,
    }, };
  }
  // The loop that starts cut rounds again owns a run the pool cut, and only the error tells such a cut from a model error no loop
  // resumes: every other reason is a round this wait names, so silence is never the answer here.
  if ((endReason === 'model-error') && cutByItsError({ modelError: modelErrorIn(summary,), },)) {
    return { ending: { answer: 'cut', }, };
  }
  return { ending: {
    answer: 'did-not-finish',
    endReason,
  }, };
}

/**
 Reads the line a wait prints for a round whose newest run ended on its own terms.

 @param name - the round's name

 @param endReason - the reason the run ended with

 @returns the line

 @example
 ```ts
 const line = finishedLineOf({ name: 'a-round', endReason: 'idle' },);
 ```
 */
export function finishedLineOf({
  name,
  endReason,
}: {
  readonly name: string;
  readonly endReason: string;
},): string {
  return `FINISHED: ${name} (its newest run ended ${endReason})`;
}

/**
 Reads the line a wait prints for a round whose newest run ended without finishing, with the reason it gave.

 A run whose last answer held no words carries the words the record gives for it, because no loop resumes such a run and a session
 must; every other reason is named on its own, and the line tells a session nothing beyond that the round did not finish and why.

 @param name - the round's name

 @param endReason - the reason the run ended with

 @returns the line

 @example
 ```ts
 const line = didNotFinishLineOf({ name: 'a-round', endReason: 'wall-clock' },);
 ```
 */
export function didNotFinishLineOf({
  name,
  endReason,
}: {
  readonly name: string;
  readonly endReason: string;
},): string {
  /**
   The words the line carries after the reason, which only a run whose last answer held no words carries.
   */
  const consequence = (endReason === 'empty-answer') ? `: ${EMPTY_ANSWER_SENTENCE}` : '';
  return `DID NOT FINISH: ${name} (its newest run ended ${endReason}${consequence})`;
}
