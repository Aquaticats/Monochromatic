/**
 The rows of a Claude Code transcript an answer is read from: which rows count as an answer, the three usage fields an answer adds
 up, the one row kept per `message.id`, the lines that are not JSON, a transcript being written while it is read, and the stop a
 transcript that cannot be read gives.

 Every row here is a stand-in written by hand, built from the fields two readers of the same format name:
 the `type` of a row, with the `toolUseResult` and `isSidechain` fields beside it, which
 `package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts` reads (lines 133, 163 to 166 and 247),
 and the four usage fields of `package/claude-code-plugin/statusline/src/types.ts` (lines 39 to 56),
 summed at `package/claude-code-plugin/statusline/src/context-window.ts` (lines 63 to 70).
 No saved session is opened, here or anywhere: the ban on reading one stands, and no claim about a real transcript rests on these
 rows alone.

 @module
 */

import { mkdtemp, rm, writeFile, appendFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type AnswersOfATranscript,
  FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS,
  TranscriptUnreadableError,
  answersOfTranscript,
  readTokensOf,
  rowInLine,
} from '../dist/final/node/index.mjs';

/**
 The input tokens of the answer most rows below stand for, counted apart from the caches so a row that reads one field is not read
 as a row that reads three.
 */
const INPUT_TOKENS = 1_200;

/**
 The tokens the prompt cache was written with for that answer.
 */
const CACHE_CREATION_TOKENS = 30_000;

/**
 The tokens the prompt cache was read with for that answer.
 */
const CACHE_READ_TOKENS = 240_000;

/**
 The answer's read, as the three fields add up.
 */
const READ_TOKENS = INPUT_TOKENS + CACHE_CREATION_TOKENS + CACHE_READ_TOKENS;

/**
 The tokens an answer writes, which are not the context it reads and are counted by nothing here.
 */
const OUTPUT_TOKENS = 900;

/**
 The usage an answer row carries.
 */
const USAGE = {
  input_tokens: INPUT_TOKENS,
  cache_creation_input_tokens: CACHE_CREATION_TOKENS,
  cache_read_input_tokens: CACHE_READ_TOKENS,
  output_tokens: OUTPUT_TOKENS,
};

/**
 A sentence a transcript's rows carry, which no line this command prints may hold: the words of it are what the control in the
 command's own test file looks for.
 */
const A_SENTENCE_IN_A_MESSAGE = 'Venetian blinds cover the observatory window';

/**
 The message id of the first answer row.
 */
const FIRST_MESSAGE_ID = 'msg_01HANDRAIL';

/**
 The message id of the second answer row.
 */
const SECOND_MESSAGE_ID = 'msg_02TROMBONE';

/**
 One line of a transcript, built the way Claude Code writes an assistant row: a `type`, a `message` holding the id, the role, the
 content and the usage, and the fields the plugin's own reader names beside them.

 Stand-in, written by hand from the field names the two readers above name.

 @param request - the message's id, the usage it carries, and the text of the message

 @returns the line, without its line ending

 @example
 ```ts
 const line = answerLineOf({ messageId: 'msg_1', usage: { input_tokens: 10, }, text: 'done', },);
 ```
 */
function answerLineOf({
  messageId,
  usage,
  text,
}: {
  readonly messageId: string;
  readonly usage: Readonly<Record<string, unknown>>;
  readonly text: string;
}): string {
  return JSON.stringify({
    type: 'assistant',
    uuid: `uuid-of-${messageId}`,
    parentUuid: null,
    isSidechain: false,
    message: {
      id: messageId,
      type: 'message',
      role: 'assistant',
      model: 'stand-in',
      content: [
        {
          type: 'text',
          text,
        },
      ],
      usage,
    },
  },);
}

/**
 A folder the test throws away, holding the transcripts it writes.

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-claude-transcript-answers-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes a transcript of the lines it is given.

 @param request - the file, and the lines it holds, each with its line ending

 @returns nothing

 @example
 ```ts
 await writeTranscript({ file: '/t.jsonl', lines: [answerLineOf({ messageId: 'm', usage: USAGE, text: 'x', },),], },);
 ```
 */
async function writeTranscript({
  file,
  lines,
}: {
  readonly file: string;
  readonly lines: readonly string[];
}): Promise<void> {
  await writeFile(
    file,
    lines.map(function withItsLineEnding(line,) {
      return `${line}\n`;
    },)
      .join('',),
  );
}

/**
 Reads a transcript and answers with the failure when it stops.

 @param request - the path the transcript was looked for at

 @returns what the read threw

 @example
 ```ts
 const caught = await failureOf({ file: '/no-such-transcript.jsonl', },);
 ```
 */
async function failureOf({ file, }: { readonly file: string },): Promise<unknown> {
  try {
    await answersOfTranscript({ file, },);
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
      name: 'FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS',
      children: [
        it({
          name: 'names the three usage fields of a Claude answer that hold the context it read, and not the tokens it wrote',
          fn: async () => {
            expect([...FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS,],).toStrictEqual([
              'input_tokens',
              'cache_creation_input_tokens',
              'cache_read_input_tokens',
            ],);
            expect(FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS,).not.toContain('output_tokens',);
          },
        },),
      ],
    },),
    describe({
      name: readTokensOf.name,
      children: [
        it({
          name: 'adds the three fields of a usage and leaves the tokens the answer wrote out of it',
          fn: async () => {
            expect(readTokensOf({ usage: USAGE, },),).toBe(READ_TOKENS,);
          },
        },),
        it({
          name: 'reads a field the usage lacks, or holds as something other than a number, as no tokens',
          fn: async () => {
            expect(readTokensOf({ usage: { input_tokens: INPUT_TOKENS, }, },),).toBe(INPUT_TOKENS,);
            expect(readTokensOf({ usage: {}, },),).toBe(0,);
            expect(readTokensOf({ usage: { input_tokens: '1200', cache_read_input_tokens: null, cache_creation_input_tokens: -5, }, },),).toBe(0,);
          },
        },),
        it({
          name: 'reads a usage that is no object as no tokens at all',
          fn: async () => {
            expect(readTokensOf({ usage: [INPUT_TOKENS,], },),).toBe(0,);
            expect(readTokensOf({ usage: null, },),).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: rowInLine.name,
      children: [
        it({
          name: 'reads the answer a row holds when its type is assistant and its message holds a usage',
          fn: async () => {
            expect(rowInLine({ line: answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: USAGE, text: A_SENTENCE_IN_A_MESSAGE, },), },),).toStrictEqual({
              kind: 'answer',
              answer: {
                messageId: FIRST_MESSAGE_ID,
                readTokens: READ_TOKENS,
              },
            },);
          },
        },),
        it({
          name: 'reads a row of any other type as some other row',
          fn: async () => {
            expect(rowInLine({ line: JSON.stringify({ type: 'user', message: { id: FIRST_MESSAGE_ID, usage: USAGE, }, },), },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: JSON.stringify({ type: 'summary', summary: 'a title', },), },),).toStrictEqual({ kind: 'some other row', },);
          },
        },),
        it({
          name: 'reads an assistant row whose message holds no usage as some other row',
          fn: async () => {
            expect(rowInLine({ line: JSON.stringify({ type: 'assistant', message: { id: FIRST_MESSAGE_ID, content: [], }, },), },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: JSON.stringify({ type: 'assistant', message: { id: FIRST_MESSAGE_ID, usage: 'none', }, },), },),).toStrictEqual({ kind: 'some other row', },);
          },
        },),
        it({
          name: 'reads an assistant row whose message holds no text id as some other row, because one row is kept per id',
          fn: async () => {
            expect(rowInLine({ line: JSON.stringify({ type: 'assistant', message: { usage: USAGE, }, },), },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: JSON.stringify({ type: 'assistant', message: { id: 7, usage: USAGE, }, },), },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: JSON.stringify({ type: 'assistant', message: 'no message', usage: USAGE, },), },),).toStrictEqual({ kind: 'some other row', },);
          },
        },),
        it({
          name: 'reads a line that is not JSON as such, and keeps none of the text that made it one',
          fn: async () => {
            expect(rowInLine({ line: `{"type":"assistant", ${A_SENTENCE_IN_A_MESSAGE}`, },),).toStrictEqual({ kind: 'not json', },);
            expect(rowInLine({ line: '', },),).toStrictEqual({ kind: 'not json', },);
          },
        },),
        it({
          name: 'reads JSON that is no object, such as a list or nothing, as some other row',
          fn: async () => {
            expect(rowInLine({ line: '[]', },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: 'null', },),).toStrictEqual({ kind: 'some other row', },);
            expect(rowInLine({ line: '"a sentence"', },),).toStrictEqual({ kind: 'some other row', },);
          },
        },),
      ],
    },),
    describe({
      name: answersOfTranscript.name,
      children: [
        it({
          name: 'counts one answer per message id, in the order the transcript holds them, although the id repeats',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The transcript, holding one id three times and another once, as a transcript whose side chain repeats a parent row does.
             */
            const file = join(folder.path, 'repeated-ids.jsonl',);
            await writeTranscript({
              file,
              lines: [
                answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: USAGE, text: 'first', },),
                answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: { input_tokens: 1, }, text: 'first again', },),
                answerLineOf({ messageId: SECOND_MESSAGE_ID, usage: { cache_read_input_tokens: CACHE_READ_TOKENS, }, text: 'second', },),
                answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: USAGE, text: 'first a third time', },),
              ],
            },);
            /**
             What the transcript was read as.
             */
            const read: AnswersOfATranscript = await answersOfTranscript({ file, },);
            expect(read.answers,).toStrictEqual([READ_TOKENS, CACHE_READ_TOKENS,],);
            expect(read.linesNotJson,).toBe(0,);
          },
        },),
        it({
          name: 'counts no answer and no tokens for a transcript whose rows carry no usage',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A transcript of a session that took no answer with a usage: two user rows and one assistant row with no usage.
             */
            const file = join(folder.path, 'no-usage.jsonl',);
            await writeTranscript({
              file,
              lines: [
                JSON.stringify({ type: 'user', message: { role: 'user', content: A_SENTENCE_IN_A_MESSAGE, }, },),
                JSON.stringify({ type: 'assistant', message: { id: FIRST_MESSAGE_ID, role: 'assistant', content: [], }, },),
                JSON.stringify({ type: 'user', message: { role: 'user', content: 'again', }, },),
              ],
            },);
            expect(await answersOfTranscript({ file, },),).toStrictEqual({
              answers: [],
              linesNotJson: 0,
            },);
          },
        },),
        it({
          name: 'skips a line that is not JSON and counts it, so the count is on the line the command prints',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A transcript whose middle line is torn, as a write that had not finished leaves one.
             */
            const file = join(folder.path, 'not-json.jsonl',);
            await writeTranscript({
              file,
              lines: [
                answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: USAGE, text: 'first', },),
                `{"type":"assistant","message":{"id":"${SECOND_MESSAGE_ID}","usage":`,
                answerLineOf({ messageId: SECOND_MESSAGE_ID, usage: { input_tokens: INPUT_TOKENS, }, text: 'second', },),
              ],
            },);
            expect(await answersOfTranscript({ file, },),).toStrictEqual({
              answers: [READ_TOKENS, INPUT_TOKENS,],
              linesNotJson: 1,
            },);
          },
        },),
        it({
          name: 'reads a transcript being written while it is read as the answers it holds so far, and the row being written as a line that is not JSON',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A transcript whose writer has written one whole row and part of the next.
             */
            const file = join(folder.path, 'being-written.jsonl',);
            /**
             The whole rows.
             */
            const written = answerLineOf({ messageId: FIRST_MESSAGE_ID, usage: USAGE, text: 'first', },);
            /**
             The row the writer is in the middle of.
             */
            const beingWritten = answerLineOf({ messageId: SECOND_MESSAGE_ID, usage: { input_tokens: INPUT_TOKENS, }, text: 'second', },);
            await writeFile(file, `${written}\n${beingWritten.slice(0, Math.floor(beingWritten.length / 2,),)}`,);
            expect(await answersOfTranscript({ file, },),).toStrictEqual({
              answers: [READ_TOKENS,],
              linesNotJson: 1,
            },);
            // The same writer finishes the row, and the next read of the transcript holds it whole.
            await appendFile(file, `${beingWritten.slice(Math.floor(beingWritten.length / 2,),)}\n`,);
            expect(await answersOfTranscript({ file, },),).toStrictEqual({
              answers: [READ_TOKENS, INPUT_TOKENS,],
              linesNotJson: 0,
            },);
          },
        },),
        it({
          name: 'stops on a transcript that cannot be read, naming the file and the operating system\'s reason, and reports no count at all',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The failure the read gave.
             */
            const caught = await failureOf({
              file: join(folder.path, 'no-such-transcript.jsonl',),
            },);
            expect(caught,).toBeInstanceOf(TranscriptUnreadableError,);
            /**
             The stop's own text.
             */
            const message = (caught as Error).message;
            expect(message,).toContain('no-such-transcript.jsonl',);
            expect(message,).toContain('ENOENT',);
            expect(message,).toContain('no such file or directory',);
          },
        },),
        it({
          name: 'stops on a folder given where a transcript belongs, rather than counting it as no answers',
          fn: async () => {
            await using folder = await makeFolder();
            expect(await failureOf({ file: folder.path, },),).toBeInstanceOf(TranscriptUnreadableError,);
          },
        },),
      ],
    },),
  ],
},);
