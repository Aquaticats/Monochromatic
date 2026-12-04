/**
 The reading of how a round's newest run ended: the reason alone decides the first two answers, the gate's own two texts decide the
 cut, and a summary the driver never wrote is refused rather than announced or passed over.

 The two cut texts are the gate's, read from the package rather than typed again, so a text the gate stops counting a cut by stops
 here too. The three answers and the two lines are the ones the wait on the rounds a session acts on prints.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CLEAN_END_REASONS,
  CUT_TEXTS,
  EMPTY_ANSWER_SENTENCE,
  SummaryNotWholeError,
  didNotFinishLineOf,
  endingOfANewestRun,
  finishedLineOf,
  notWholeProblemOf,
} from '../dist/final/node/index.mjs';

/**
 The path a refusal names, which is the summary's own place in a runs folder.
 */
const SUMMARY_PATH = '/runs/a-round-1/summary.json';

/**
 Reads the ending of a summary the fixture writes.

 @param summary - the fields a summary holds, written the way the driver writes them

 @returns the ending, or nothing at all for a summary that answers none

 @example
 ```ts
 const { ending } = endingIn({ endReason: 'idle' });
 ```
 */
function endingIn(summary: Readonly<Record<string, unknown>>,): ReturnType<typeof endingOfANewestRun> {
  return endingOfANewestRun({
    summaryShown: JSON.stringify(summary,),
    summaryPath: SUMMARY_PATH,
  },);
}

/**
 Reads the message a refusal gave.

 @param summaryShown - the summary's text, as a fixture leaves it

 @returns what the refusal said

 @example
 ```ts
 const message = refusalOf('{"endReason":');
 ```
 */
function refusalOf(summaryShown: string,): string {
  try {
    endingOfANewestRun({
      summaryShown,
      summaryPath: SUMMARY_PATH,
    },);
  }
  catch (error) {
    return caughtValueText(error,);
  }
  return '';
}

await describe({
  name: '',
  children: [
    describe({
      name: endingOfANewestRun.name,
      children: [
        ...[...CLEAN_END_REASONS,].map(function ofCleanEnd(endReason,) {
          return it({
            name: `answers that a run ended on its own terms for the reason ${endReason}, which its line names`,
            fn: async () => {
              expect(endingIn({ endReason, },),).toEqual({ ending: { answer: 'finished', endReason, }, },);
            },
          },);
        },),
        ...CUT_TEXTS.map(function ofCutText(text,) {
          return it({
            name: `answers that a run was cut for a model error whose text holds "${text}", which no wait may announce`,
            fn: async () => {
              // A model error's text is the provider's own, with the gate's words somewhere inside it, so the test puts them in the
              // place a 429 body holds them: inside the error and not at its start.
              expect(
                endingIn({ endReason: 'model-error', modelError: `429: {"message":"${text}"}`, },),
              ).toEqual({ ending: { answer: 'cut', }, },);
            },
          },);
        },),
        it({
          name: 'answers that a run did not finish for a model error the pool did not cut, with the text read and not printed',
          fn: async () => {
            /**
             A model error no loop resumes: a refusal for size, which a person answers.
             */
            const ending = endingIn({
              endReason: 'model-error',
              modelError: '400: the request is 537,193 tokens and the window is 524,288',
            },);
            expect(ending,).toEqual({ ending: { answer: 'did-not-finish', endReason: 'model-error', }, },);
          },
        },),
        it({
          name: 'answers that a run did not finish for a model error that names no text, which is no cut and never silence',
          fn: async () => {
            expect(endingIn({ endReason: 'model-error', },),).toEqual({ ending: { answer: 'did-not-finish', endReason: 'model-error', }, },);
            // A field of another shape is read as no error at all, which is how the gate reads it: only a string is an error.
            expect(endingIn({ endReason: 'model-error', modelError: 42, },),).toEqual({
              ending: { answer: 'did-not-finish', endReason: 'model-error', },
            },);
          },
        },),
        it({
          name: 'answers that a run whose last answer held no words did not finish, and reads a summary written with its fields withheld',
          fn: async () => {
            expect(endingIn({ endReason: 'empty-answer', },),).toEqual({ ending: { answer: 'did-not-finish', endReason: 'empty-answer', }, },);
            // A summary whose masking failed keeps its reason and nothing beside it, and the reason alone is the whole test.
            expect(endingIn({ endReason: 'idle', withheld: { cause: 'the masking could not be armed', }, },),).toEqual({
              ending: { answer: 'finished', endReason: 'idle', },
            },);
          },
        },),
        it({
          name: 'answers that a run the driver ended for a reason of its own did not finish, whatever that reason is',
          fn: async () => {
            for (const endReason of ['wall-clock', 'turn-cap', 'pi-exited', 'driver-failed',]) {
              expect(endingIn({ endReason, },),).toEqual({ ending: { answer: 'did-not-finish', endReason, }, },);
            }
          },
        },),
        it({
          name: 'refuses a summary that is not whole, naming its path, its problem and the way out, rather than answering nothing',
          fn: async () => {
            expect(refusalOf('{"endReason":',),).toContain(SUMMARY_PATH,);
            expect(refusalOf('{"endReason":',),).toContain('holds a summary whose end reason could not be read',);
            expect(refusalOf('{"endReason":',),).toContain('it is not JSON',);
            // A summary whose write took its own name while the file was still on its way is the same failure, and so is a summary
            // that is JSON of another shape or one that names no reason: every one of them is refused, never announced.
            expect(refusalOf('[]',),).toBe(notWholeProblemOf({
              summaryPath: SUMMARY_PATH,
              problem: 'it holds no fields, and a whole summary is one JSON object',
            },),);
            expect(refusalOf('"idle"',),).toContain('holds no fields',);
            expect(refusalOf('{"turns":31}',),).toContain('it holds no endReason string, which every whole summary carries',);
          },
        },),
        it({
          name: 'refuses a summary that is not whole with an error of its own, so a caller tells it from a read that failed',
          fn: async () => {
            /**
             What the refusal was.
             */
            let caught: unknown;
            try {
              endingOfANewestRun({
                summaryShown: '',
                summaryPath: SUMMARY_PATH,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SummaryNotWholeError,);
          },
        },),
      ],
    },),
    describe({
      name: 'the lines a wait prints for how a round ended',
      children: [
        it({
          name: 'say a round finished with the reason its run ended on',
          fn: async () => {
            expect(finishedLineOf({ name: 'a-round', endReason: 'idle', },),).toBe('FINISHED: a-round (its newest run ended idle)',);
          },
        },),
        it({
          name: 'say a round did not finish with its reason, and carry the record\'s words for `empty-answer` alone',
          fn: async () => {
            expect(didNotFinishLineOf({ name: 'a-round', endReason: 'wall-clock', },),).toBe('DID NOT FINISH: a-round (its newest run ended wall-clock)',);
            expect(didNotFinishLineOf({ name: 'a-round', endReason: 'empty-answer', },),).toBe(
              `DID NOT FINISH: a-round (its newest run ended empty-answer: ${EMPTY_ANSWER_SENTENCE})`,
            );
            // The reason alone decides it: a line for another reason carries no instruction beside its reason.
            expect(didNotFinishLineOf({ name: 'a-round', endReason: 'model-error', },),).not.toContain(EMPTY_ANSWER_SENTENCE,);
          },
        },),
      ],
    },),
  ],
},);
