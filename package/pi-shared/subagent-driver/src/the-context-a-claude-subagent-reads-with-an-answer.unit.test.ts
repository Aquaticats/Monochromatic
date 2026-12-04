/**
 What one Claude Code transcript comes to: the name a line holds its file by, the whole read in millions, the newest answer's read
 in thousands, and the answers behind those three figures.

 The transcripts are stand-ins written by hand, from the fields the two readers named in
 `a-claude-transcript-read-as-the-answers-it-holds.unit.test.ts` name; no saved session is opened.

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
  TRANSCRIPT_NAME_CHARACTERS,
  TranscriptUnreadableError,
  contextReadIn,
  millionsShownOf,
  nameShownOf,
  thousandsShownOf,
} from '../dist/final/node/index.mjs';

/**
 A million, so what a read comes to is stated in one.
 */
const MILLION = 1_000_000;

/**
 A thousand, so the newest answer's read is stated in one.
 */
const THOUSAND = 1_000;

/**
 The input tokens of the transcript's first answer.
 */
const FIRST_ANSWER_TOKENS = 300_000;

/**
 The input tokens of the transcript's newest answer, which is the larger of the two.
 */
const NEWEST_ANSWER_TOKENS = 600_000;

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
            expect(nameShownOf({ file: '/transcripts/a-claude-subagent-of-a-merge-owner.jsonl', },),).toHaveLength(TRANSCRIPT_NAME_CHARACTERS,);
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
            expect(nameShownOf({ file: '/transcripts/a-claude-subagent-of-a-merge-owner.jsonl', },),).toBe('a-claude-subagent-of-a-m',);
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
  ],
},);
