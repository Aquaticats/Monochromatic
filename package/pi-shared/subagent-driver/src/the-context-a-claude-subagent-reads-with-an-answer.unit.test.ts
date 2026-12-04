/**
 What a transcript's answers come to: the file's name cut to a width, the whole read in millions, the newest answer's read in
 thousands, the lines each mode prints, and the bounded wait for a mark a session names.

 The transcript is a stand-in written by hand, from the fields the two readers named in
 `a-claude-transcript-read-as-the-answers-it-holds.unit.test.ts` name; no saved session is opened.
 The mark below is a figure of this test's own, smaller than any real one, so a few rows pass it.

 @module
 */

import { mkdtemp, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type ContextReadWithAnAnswer,
  type MarkWaitEnding,
  TRANSCRIPT_NAME_CHARACTERS,
  TranscriptUnreadableError,
  contextReadIn,
  millionsShownOf,
  nameShownOf,
  nonePassedTheMarkLineOf,
  pastTheMarkLineOf,
  thousandsShownOf,
  transcriptLineOf,
  unreadableTranscriptLineOf,
  waitForATranscriptToPassItsMark,
} from '../dist/final/node/index.mjs';

/**
 Top of the mark this test waits for, higher than the newest answer of the transcript it writes and lower than a whole answer read
 twice.
 */
const MARK_TOKENS = 400_000;

/**
 The input tokens of the transcript's answers: the answer to a first message is the smaller, so the newest is the larger.
 */
const FIRST_ANSWER_TOKENS = 300_000;

/**
 The input tokens of the transcript's newest answer.
 */
const NEWEST_ANSWER_TOKENS = 600_000;

/**
 A million, so what a read comes to is stated in one.
 */
const MILLION = 1_000_000;

/**
 A thousand, so the newest answer's read is stated in one.
 */
const THOUSAND = 1_000;

/**
 One answer row of a stand-in transcript.

 @param request - the message's id and the input tokens it read

 @returns the line, without its line ending

 @example
 ```ts
 const line = answerLineOf({ messageId: 'msg_1', inputTokens: 10, },);
 ```
 */
function answerLineOf({
  messageId,
  inputTokens,
}: {
  readonly messageId: string;
  readonly inputTokens: number;
}): string {
  return JSON.stringify({
    type: 'assistant',
    isSidechain: false,
    message: {
      id: messageId,
      role: 'assistant',
      content: [
        {
          type: 'text',
          text: 'an answer',
        },
      ],
      usage: {
        input_tokens: inputTokens,
        cache_creation_input_tokens: 0,
        cache_read_input_tokens: 0,
        output_tokens: 0,
      },
    },
  },);
}

/**
 A folder the test throws away, holding the transcript it writes.

 @param lines - the lines the transcript holds

 @returns the transcript's path and how to remove the folder

 @example
 ```ts
 await using transcript = await makeTranscript(['{}',]);
 ```
 */
async function makeTranscript(lines: readonly string[],): Promise<{
  readonly file: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-claude-context-read-',),);
  /**
   The transcript.
   */
  const file = join(folder, 'a-claude-subagent.jsonl',);
  await writeFile(
    file,
    lines.map(function withItsLineEnding(line,) {
      return `${line}\n`;
    },)
      .join('',),
  );
  return {
    file,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 A reading of a transcript, as the wait reads one answer at a time.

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
    readTokens: FIRST_ANSWER_TOKENS + newestAnswerTokens,
    newestAnswerTokens,
    linesNotJson: 0,
  };
}

/**
 Reads one transcript and answers with the failure when it stops.

 @param request - the path the transcript was looked for at

 @returns what the read threw, or the answer that says it did not stop

 @example
 ```ts
 const caught = await failureOf({ file: '/no-such-transcript.jsonl', },);
 ```
 */
async function failureOf({ file, }: { readonly file: string },): Promise<unknown> {
  try {
    await contextReadIn({ file, },);
  }
  catch (error) {
    return error;
  }
  return 'the read answered, and it should have stopped';
}

/**
 Waits on two transcripts, the second of which cannot be read.

 @returns what the wait threw, or the answer that says it did not stop

 @example
 ```ts
 const caught = await waitFailureOf();
 ```
 */
async function waitFailureOf(): Promise<unknown> {
  try {
    await waitForATranscriptToPassItsMark({
      files: ['/transcripts/a-claude-subagent.jsonl', '/transcripts/no-such-transcript.jsonl',],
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
      name: 'TRANSCRIPT_NAME_CHARACTERS',
      children: [
        it({
          name: 'cuts a transcript\'s name to the width a line of the report holds it in',
          fn: async () => {
            expect(TRANSCRIPT_NAME_CHARACTERS,).toBe(24,);
            expect(nameShownOf({ file: '/transcripts/a-claude-subagent.jsonl', },),).toHaveLength(TRANSCRIPT_NAME_CHARACTERS,);
          },
        },),
      ],
    },),
    describe({
      name: nameShownOf.name,
      children: [
        it({
          name: 'keeps the base name of a transcript shorter than the width, and cuts a longer one to the width',
          fn: async () => {
            expect(nameShownOf({ file: '/transcripts/a-claude-subagent.jsonl', },),).toBe('a-claude-subagent.jsonl',);
            expect(nameShownOf({ file: '/transcripts/a-very-long-agent-name-of-a-merge-owner.jsonl', },),).toBe('a-very-long-agent-name-o',);
          },
        },),
      ],
    },),
    describe({
      name: millionsShownOf.name,
      children: [
        it({
          name: 'states a read in millions to one decimal, whatever the count',
          fn: async () => {
            expect(millionsShownOf({ tokens: 2_360_000_000, },),).toBe('2360.0',);
            expect(millionsShownOf({ tokens: (4 * MILLION) + (MILLION / 2), },),).toBe('4.5',);
            expect(millionsShownOf({ tokens: 0, },),).toBe('0.0',);
            expect(millionsShownOf({ tokens: 49_999, },),).toBe('0.0',);
            expect(millionsShownOf({ tokens: 149_999, },),).toBe('0.1',);
          },
        },),
      ],
    },),
    describe({
      name: thousandsShownOf.name,
      children: [
        it({
          name: 'states a read in whole thousands',
          fn: async () => {
            expect(thousandsShownOf({ tokens: NEWEST_ANSWER_TOKENS, },),).toBe(String(NEWEST_ANSWER_TOKENS / THOUSAND,),);
            expect(thousandsShownOf({ tokens: 949_600, },),).toBe('950',);
            expect(thousandsShownOf({ tokens: 0, },),).toBe('0',);
          },
        },),
      ],
    },),
    describe({
      name: contextReadIn.name,
      children: [
        it({
          name: 'reads a transcript as its answers, the whole read, the newest answer\'s read and the lines that are not JSON',
          fn: async () => {
            await using transcript = await makeTranscript([
              answerLineOf({ messageId: 'msg_01HANDRAIL', inputTokens: FIRST_ANSWER_TOKENS, },),
              'a line that is not JSON',
              answerLineOf({ messageId: 'msg_02TROMBONE', inputTokens: NEWEST_ANSWER_TOKENS, },),
            ],);
            expect(await contextReadIn({ file: transcript.file, },),).toStrictEqual({
              file: transcript.file,
              name: 'a-claude-subagent.jsonl',
              answers: 2,
              readTokens: FIRST_ANSWER_TOKENS + NEWEST_ANSWER_TOKENS,
              newestAnswerTokens: NEWEST_ANSWER_TOKENS,
              linesNotJson: 1,
            },);
          },
        },),
        it({
          name: 'reads a transcript that holds no answer as no answers, no read and the newest read zero',
          fn: async () => {
            await using transcript = await makeTranscript([JSON.stringify({ type: 'user', message: { content: 'a question', }, },),],);
            expect(await contextReadIn({ file: transcript.file, },),).toStrictEqual({
              file: transcript.file,
              name: 'a-claude-subagent.jsonl',
              answers: 0,
              readTokens: 0,
              newestAnswerTokens: 0,
              linesNotJson: 0,
            },);
          },
        },),
        it({
          name: 'stops on a transcript that cannot be read, naming the file and what the operating system said',
          fn: async () => {
            /**
             The failure the read gave.
             */
            const caught = await failureOf({ file: '/transcripts/no-such-transcript.jsonl', },);
            expect(caught,).toBeInstanceOf(TranscriptUnreadableError,);
            expect((caught as TranscriptUnreadableError).file,).toBe('/transcripts/no-such-transcript.jsonl',);
            expect((caught as TranscriptUnreadableError).reason,).toContain('ENOENT',);
          },
        },),
      ],
    },),
    describe({
      name: 'the lines the reading prints',
      children: [
        it({
          name: 'transcriptLineOf names the transcript, its answers, the whole read in millions, the newest answer in thousands and the lines not JSON',
          fn: async () => {
            expect(transcriptLineOf({ read: readingOfTokens({ newestAnswerTokens: NEWEST_ANSWER_TOKENS, },), },),).toBe(
              'a-claude-subagent.jsonl | answers 2 | read in all 0.9 M | newest answer read 600 k | lines not json 0',
            );
            expect(transcriptLineOf({
              read: {
                ...readingOfTokens({ newestAnswerTokens: 0, },),
                answers: 0,
                readTokens: 0,
              },
            },),).toBe('a-claude-subagent.jsonl | answers 0 | read in all 0.0 M | newest answer read 0 k | lines not json 0',);
          },
        },),
        it({
          name: 'pastTheMarkLineOf names the transcript that passed the mark and its counts, and the mark it passed',
          fn: async () => {
            expect(pastTheMarkLineOf({
              read: readingOfTokens({ newestAnswerTokens: NEWEST_ANSWER_TOKENS, },),
              markTokens: MARK_TOKENS,
            },),).toBe(
              'PAST THE MARK: a-claude-subagent.jsonl read 600 k tokens with its newest answer, of 2 answers, 0.9 M in all, mark 400000',
            );
          },
        },),
        it({
          name: 'nonePassedTheMarkLineOf says that no transcript passed the mark before the bound, naming both figures',
          fn: async () => {
            expect(nonePassedTheMarkLineOf({
              markTokens: MARK_TOKENS,
              boundSeconds: 3_600,
            },),).toBe('no transcript passed 400000 tokens before the bound of 3600 seconds',);
          },
        },),
        it({
          name: 'unreadableTranscriptLineOf names the file and the operating system\'s reason, as the one line a stop prints',
          fn: async () => {
            expect(unreadableTranscriptLineOf({
              error: new TranscriptUnreadableError({
                file: '/transcripts/no-such-transcript.jsonl',
                reason: 'ENOENT: no such file or directory, open \'/transcripts/no-such-transcript.jsonl\'',
              },),
            },),).toBe(
              'no-such-transcript.jsonl: the transcript could not be read (ENOENT: no such file or directory, open \'/transcripts/no-such-transcript.jsonl\')',
            );
          },
        },),
      ],
    },),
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
                return readingOfTokens({ newestAnswerTokens: NEWEST_ANSWER_TOKENS, },);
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
              read: readingOfTokens({ newestAnswerTokens: NEWEST_ANSWER_TOKENS, },),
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
                return readingOfTokens({ newestAnswerTokens: FIRST_ANSWER_TOKENS, },);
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
          name: 'ends at once when the deadline has already passed, without sleeping or reading again',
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
                return readingOfTokens({ newestAnswerTokens: FIRST_ANSWER_TOKENS, },);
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
          name: 'stops on the transcript that cannot be read, rather than waiting on the others',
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
