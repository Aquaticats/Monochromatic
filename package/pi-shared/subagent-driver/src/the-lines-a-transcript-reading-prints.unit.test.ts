/**
 The lines the two modes of the command print: one per transcript read, the one a transcript that passed the mark ends the wait
 with, and the one the wait ends at its bound with, each with the number each of its counts asks for.

 The reading the lines are built from is a plain object rather than a file: these lines are built from counts alone.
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
  nonePassedTheMarkLineOf,
  pastTheMarkLineOf,
  transcriptLineOf,
} from '../dist/final/node/index.mjs';

/**
 The input tokens of the reading's first answer.
 */
const FIRST_ANSWER_TOKENS = 300_000;

/**
 The input tokens of the reading's newest answer, which is the larger of the two.
 */
const NEWEST_ANSWER_TOKENS = 600_000;

/**
 The mark a session names in the lines below, which is a figure of this test's own rather than the owner's.
 */
const MARK_TOKENS = 400_000;

/**
 The reading the lines below are built from, as a two-answer transcript comes to.
 */
const A_READING: ContextReadWithAnAnswer = {
  file: '/transcripts/a-claude-subagent.jsonl',
  name: 'a-claude-subagent.jsonl',
  answers: 2,
  readTokens: FIRST_ANSWER_TOKENS + NEWEST_ANSWER_TOKENS,
  newestAnswerTokens: NEWEST_ANSWER_TOKENS,
  linesNotJson: 0,
};

await describe({
  name: '',
  children: [
    describe({
      name: transcriptLineOf.name,
      children: [
        it({
          name: 'names the transcript, its answers, the whole read in millions, the newest answer in thousands and the lines not JSON',
          fn: async () => {
            expect(transcriptLineOf({ read: A_READING, },),).toBe(
              'a-claude-subagent.jsonl | answers 2 | read in all 0.9 M | newest answer read 600 k | lines not json 0',
            );
          },
        },),
        it({
          name: 'names one answer in the number that count asks for, and a transcript with no answer as zeros',
          fn: async () => {
            expect(transcriptLineOf({
              read: {
                ...A_READING,
                answers: 1,
                readTokens: FIRST_ANSWER_TOKENS,
                newestAnswerTokens: FIRST_ANSWER_TOKENS,
                linesNotJson: 2,
              },
            },),).toBe('a-claude-subagent.jsonl | answers 1 | read in all 0.3 M | newest answer read 300 k | lines not json 2',);
            expect(transcriptLineOf({
              read: {
                ...A_READING,
                answers: 0,
                readTokens: 0,
                newestAnswerTokens: 0,
              },
            },),).toBe('a-claude-subagent.jsonl | answers 0 | read in all 0.0 M | newest answer read 0 k | lines not json 0',);
          },
        },),
      ],
    },),
    describe({
      name: pastTheMarkLineOf.name,
      children: [
        it({
          name: 'names the transcript that passed the mark and its counts, and the mark it passed',
          fn: async () => {
            expect(pastTheMarkLineOf({
              read: A_READING,
              markTokens: MARK_TOKENS,
            },),).toBe(
              'PAST THE MARK: a-claude-subagent.jsonl read 600 k tokens with its newest answer, of 2 answers, 0.9 M in all, mark 400000',
            );
          },
        },),
        it({
          name: 'names one answer in the number that count asks for',
          fn: async () => {
            expect(pastTheMarkLineOf({
              read: {
                ...A_READING,
                answers: 1,
                readTokens: NEWEST_ANSWER_TOKENS,
              },
              markTokens: MARK_TOKENS,
            },),).toContain('of 1 answer,',);
          },
        },),
      ],
    },),
    describe({
      name: nonePassedTheMarkLineOf.name,
      children: [
        it({
          name: 'says that no transcript passed the mark before the bound, naming both figures, and names one second in the number that count asks for',
          fn: async () => {
            expect(nonePassedTheMarkLineOf({
              markTokens: MARK_TOKENS,
              boundSeconds: 3_600,
            },),).toBe('no transcript passed 400000 tokens before the bound of 3600 seconds',);
            expect(nonePassedTheMarkLineOf({
              markTokens: MARK_TOKENS,
              boundSeconds: 1,
            },),).toBe('no transcript passed 400000 tokens before the bound of 1 second',);
          },
        },),
      ],
    },),
  ],
},);
