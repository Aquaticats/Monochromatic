/**
 Waiting, bounded, for one Claude Code transcript's newest answer to read more than a mark a session names: the look that ends it
 at once, the looks a bound allows, the sleep that never runs past the deadline, and the stop a transcript that cannot be read
 gives instead of a wait.

 The reading is a count the test hands in rather than a file, except in the stop, which reads a transcript that is not there.
 No saved session is opened.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type ContextReadWithAnAnswer,
  type MarkWaitEnding,
  TranscriptUnreadableError,
  contextReadIn,
  waitForATranscriptToPassItsMark,
} from '../dist/final/node/index.mjs';

/**
 Top of the mark this test waits for, higher than the answer below it and lower than the one above it.
 */
const MARK_TOKENS = 400_000;

/**
 The input tokens of the newer answer the wait first reads: an owner that has not reached the mark yet.
 */
const ANSWER_BELOW_THE_MARK = 300_000;

/**
 The input tokens of the answer that passes the mark.
 */
const ANSWER_ABOVE_THE_MARK = 600_000;

/**
 A reading of a transcript, as one read of the wait comes to.

 @param request - the newest answer's read

 @returns the reading

 @example
 ```ts
 const read = readingOfTokens({ newestAnswerTokens: 600_000, },);
 ```
 */
function readingOfTokens({ newestAnswerTokens, }: { readonly newestAnswerTokens: number },): ContextReadWithAnAnswer {
  return {
    file: '/transcripts/a-claude-subagent.jsonl',
    name: 'a-claude-subagent.jsonl',
    answers: 2,
    readTokens: ANSWER_BELOW_THE_MARK + newestAnswerTokens,
    newestAnswerTokens,
    linesNotJson: 0,
  };
}

/**
 Waits on a transcript that is not there, rather than on counts a test hands in.

 @returns what the wait threw, or the answer that says it did not stop

 @example
 ```ts
 const caught = await waitFailureOf();
 ```
 */
async function waitFailureOf(): Promise<unknown> {
  try {
    await waitForATranscriptToPassItsMark({
      files: ['/transcripts/no-such-transcript.jsonl',],
      markTokens: MARK_TOKENS,
      deadline: 1_000,
      periodMilliseconds: 120_000,
      readingOf: async function readTranscript(file,) {
        return await contextReadIn({ file, },);
      },
      now: function clock() {
        return 0;
      },
      wait: async function sleep() {
        throw new Error('the wait slept past its own deadline',);
      },
    },);
  }
  catch (error) {
    return error;
  }
  return 'the wait answered, and it should have stopped';
}

await describe({
  name: '',
  children: [
    describe({
      name: waitForATranscriptToPassItsMark.name,
      children: [
        it({
          name: 'ends at once, naming the transcript, when an answer already read more than the mark',
          fn: async () => {
            /**
             How many times a transcript was read.
             */
            const counted: { looks: number } = { looks: 0, };
            /**
             How long the wait slept, which it may not do at all here.
             */
            const slept: number[] = [];
            /**
             What the wait ended with.
             */
            const ending = await waitForATranscriptToPassItsMark({
              files: ['/transcripts/a-claude-subagent.jsonl',],
              markTokens: MARK_TOKENS,
              deadline: 1_000,
              periodMilliseconds: 120_000,
              readingOf: async function readTranscript() {
                counted.looks += 1;
                return readingOfTokens({ newestAnswerTokens: ANSWER_ABOVE_THE_MARK, },);
              },
              now: function clock() {
                return 0;
              },
              wait: async function sleep(milliseconds,) {
                slept.push(milliseconds,);
              },
            },);
            expect(ending,).toStrictEqual({
              kind: 'past the mark',
              read: readingOfTokens({ newestAnswerTokens: ANSWER_ABOVE_THE_MARK, },),
            },);
            expect(counted.looks,).toBe(1,);
            expect(slept,).toStrictEqual([],);
          },
        },),
        it({
          name: 'ends at the bound with none passed, and no sleep of it runs past what the deadline leaves',
          fn: async () => {
            /**
             How long the wait slept, in order.
             */
            const slept: number[] = [];
            /**
             What the wait ended with.
             */
            const ending: MarkWaitEnding = await waitForATranscriptToPassItsMark({
              files: ['/transcripts/a-claude-subagent.jsonl',],
              markTokens: MARK_TOKENS,
              deadline: 250,
              periodMilliseconds: 100,
              readingOf: async function readTranscript() {
                return readingOfTokens({ newestAnswerTokens: ANSWER_BELOW_THE_MARK, },);
              },
              now: function clock() {
                return slept.reduce(function added(left, right,) {
                  return left + right;
                }, 0,);
              },
              wait: async function sleep(milliseconds,) {
                slept.push(milliseconds,);
              },
            },);
            expect(ending,).toStrictEqual({
              kind: 'none before the bound',
              looks: 4,
            },);
            expect(slept,).toStrictEqual([100, 100, 50,],);
          },
        },),
        it({
          name: 'ends at once when the deadline has already passed, without sleeping',
          fn: async () => {
            /**
             How many times a transcript was read.
             */
            const counted: { looks: number } = { looks: 0, };
            /**
             What the wait ended with.
             */
            const ending = await waitForATranscriptToPassItsMark({
              files: ['/transcripts/a-claude-subagent.jsonl',],
              markTokens: MARK_TOKENS,
              deadline: 0,
              periodMilliseconds: 120_000,
              readingOf: async function readTranscript() {
                counted.looks += 1;
                return readingOfTokens({ newestAnswerTokens: ANSWER_BELOW_THE_MARK, },);
              },
              now: function clock() {
                return 0;
              },
              wait: async function sleep() {
                throw new Error('the wait slept past its own deadline',);
              },
            },);
            expect(ending,).toStrictEqual({
              kind: 'none before the bound',
              looks: 1,
            },);
            expect(counted.looks,).toBe(1,);
          },
        },),
        it({
          name: 'stops on the transcript that cannot be read, rather than waiting on the mark',
          fn: async () => {
            /**
             The failure the wait gave.
             */
            const caught = await waitFailureOf();
            expect(caught,).toBeInstanceOf(TranscriptUnreadableError,);
          },
        },),
      ],
    },),
  ],
},);
