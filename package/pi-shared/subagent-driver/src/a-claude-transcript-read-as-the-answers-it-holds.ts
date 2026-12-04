/**
 The rows of a Claude Code transcript an answer is read from: the rows whose `type` is `assistant` and whose `message` holds a
 `usage`, the one row kept per `message.id`, the three fields of that usage that are the context the answer read, the lines that
 are not JSON, and the stop a transcript that cannot be read gives.

 Nothing here reads, keeps or prints a message's text: a transcript holds every word a subagent read and wrote, the reason the
 project forbids opening a saved session, and this reader looks only at the fields named above.

 The shape is the one two readers of the same format name: the `type` of a row, with `toolUseResult` and `isSidechain` beside it
 (`package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts`, lines 133, 163 to 166 and 247), and the four
 usage fields (`package/claude-code-plugin/statusline/src/types.ts`, lines 39 to 56), three of which
 `package/claude-code-plugin/statusline/src/context-window.ts` adds up (lines 63 to 70).

 @module
 */

import { createReadStream, } from 'node:fs';
import { createInterface, } from 'node:readline';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  fieldsOf,
  isRecord,
  textOf,
} from './read-pi-fields.ts';

/**
 The `type` a transcript row of an answer carries.
 */
const ANSWER_ROW_TYPE = 'assistant';

/**
 The usage fields of an answer that hold the context it read.

 The tokens an answer wrote are not one of them: the read is what a long-lived subagent costs, and it is the whole context, sent
 again with every answer.
 */
export const FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS = [
  'input_tokens',
  'cache_creation_input_tokens',
  'cache_read_input_tokens',
] as const;

/**
 An answer of a transcript: the message it answers with, and the context it read.

 A message id repeats in a transcript, because a resumed or forked session writes the rows it inherited again, so the id is what one
 answer is kept by.
 */
export type AnswerOfATranscript = {
  /**
   The message's id, which one row is kept per.
   */
  readonly messageId: string;

  /**
   The context the answer read, as the three usage fields add up.
   */
  readonly readTokens: number;
};

/**
 What one line of a transcript came to.
 */
export type RowOfATranscript =
  | {
    /**
     The line is an answer.
     */
    readonly kind: 'answer';

    /**
     The answer it holds.
     */
    readonly answer: AnswerOfATranscript;
  }
    | {
    /**
     The line is a row of the transcript that is no answer, such as a question or a summary.
     */
      readonly kind: 'some other row';
    }
    | {
    /**
     The line is not JSON at all, which a transcript being written leaves at its end.
     */
      readonly kind: 'not json';
    };

/**
 What the answers of one transcript came to.
 */
export type AnswersOfATranscript = {
  /**
   The context each answer read, in the order the transcript holds them, one per message id.
   */
  readonly answers: readonly number[];

  /**
   How many lines of the transcript were not JSON, which a read of a transcript being written counts rather than drops quietly.
   */
  readonly linesNotJson: number;
};

/**
 A transcript that could not be read: a path that is not there, a folder where a file belongs, or a read the operating system
 refused.

 A caller stops on this rather than reporting no answers, because a count of zero answers reads as an agent that has answered
 nothing, which is what a session would wait on for ever.
 */
export class TranscriptUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'TranscriptUnreadableError';

  /**
   The transcript that could not be read.
   */
  readonly file: string;

  /**
   What the operating system said.
   */
  readonly reason: string;

  /**
   Builds the stop a transcript that cannot be read gives.

   @param file - the transcript that could not be read

   @param reason - what the operating system said, which the line carries as it was given

   @example
   ```ts
   throw new TranscriptUnreadableError({ file: '/t.jsonl', reason: 'ENOENT: no such file or directory' },);
   ```
   */
  constructor({
    file,
    reason,
  }: {
    readonly file: string;
    readonly reason: string
  },) {
    super(`${file}: the transcript could not be read (${reason})`,);
    this.file = file;
    this.reason = reason;
  }
}

/**
 Reads one field of a usage as a token count.

 @param value - the field's value

 @returns the count, or zero when the field holds no count

 @example
 ```ts
 const tokens = tokensOf(1_200,);
 ```
 */
function tokensOf(value: unknown,): number {
  return (((typeof value) === 'number') && Number.isFinite(value,)
    && (value > 0)) ? value : 0;
}

/**
 Adds up the context an answer read.

 @param usage - the usage of an answer's message, of any shape

 @returns the three fields added up, each field that holds no count counting nothing

 @example
 ```ts
 const read = readTokensOf({ usage: { input_tokens: 1_200 }, });
 ```
 */
export function readTokensOf({ usage, }: { readonly usage: unknown },): number {
  /**
   The usage, whose fields are read by name rather than assumed.
   */
  const fields = fieldsOf(usage,);
  return FIELDS_OF_THE_CONTEXT_AN_ANSWER_READS.reduce(
    function added(
      sum,
      field,
    ) {
      return sum + tokensOf(fields[field],);
    },
    0,
  );
}

/**
 Reads one line of a transcript as the row it is.

 @param line - one line of the transcript, without its line ending

 @returns the answer the line holds, that it is some other row, or that it is not JSON

 @example
 ```ts
 const row = rowInLine({ line: '{"type":"assistant","message":{"id":"m","usage":{}}}' },);
 ```
 */
export function rowInLine({ line, }: { readonly line: string },): RowOfATranscript {
  /**
   The line's fields, which a line that is not JSON does not give.
   */
  const read = jsonIn({ line, },);
  if ('notJson' in read) {
    return { kind: 'not json', };
  }
  if (!isRecord(read.json,)) {
    return { kind: 'some other row', };
  }
  /**
   The message the row answers with.
   */
  const {
    message,
    type,
  } = read.json;
  if ((type !== ANSWER_ROW_TYPE) || (!isRecord(message,))) {
    return { kind: 'some other row', };
  }
  /**
   The message's id, which one row is kept per. A row with no id cannot be told from another, so it counts for nothing.
   */
  const messageId = textOf(message.id,);
  if ((messageId === '') || (!isRecord(message.usage,))) {
    return { kind: 'some other row', };
  }
  return {
    kind: 'answer',
    answer: {
      messageId,
      readTokens: readTokensOf({ usage: message.usage, },),
    },
  };
}

/**
 What one line of a transcript came to as JSON.
 */
type LineAsJson =
  | {
    /**
     The value the line holds.
     */
    readonly json: unknown;
  }
    | {
    /**
     The line is not JSON at all.
     */
      readonly notJson: true;
    };

/**
 Reads a line as JSON.

 The parser's message is not kept and never printed: it quotes the text it could not read, and that text is a message's own
 words. A failure that is no parser's refusal is not a line that is not JSON but a real defect, so it is thrown on.

 @param line - the line, as the transcript holds it

 @returns the value the line holds, or that it is not JSON

 @throws whatever the parse threw when that is no refusal of the text, such as a failure of the parser itself

 @example
 ```ts
 const read = jsonIn({ line: '{}' },);
 ```
 */
function jsonIn({ line, }: { readonly line: string },): LineAsJson {
  try {
    return { json: JSON.parse(line,) as unknown, };
  }
  catch (error) {
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { notJson: true, };
  }
}

/**
 Reads a transcript as the answers it holds, one per message id.

 The file is read as it comes rather than held whole, so a session's long transcript costs its counts and not its text, and a line
 the writer has not finished is the one line that is not JSON.

 @param file - the transcript

 @returns the context each answer read, in the transcript's order, and how many lines were not JSON

 @throws TranscriptUnreadableError when the transcript cannot be read, naming the file and the operating system's reason

 @example
 ```ts
 const read = await answersOfTranscript({ file: '/sessions/a.jsonl' },);
 ```
 */
export async function answersOfTranscript({ file, }: { readonly file: string },): Promise<AnswersOfATranscript> {
  /**
   The context each answer read, in the order the transcript holds them.
   */
  const answers: number[] = [];
  /**
   The message ids already counted, so a row a resumed session wrote again is not read as a second answer.
   */
  const counted = new Set<string>();
  /**
   How many lines were not JSON.
   */
  const linesNotJson: { count: number } = { count: 0, };
  /**
   The transcript's lines, as they come.
   */
  const lines = createInterface({
    input: createReadStream(
      file,
      { encoding: 'utf8', },
    ),
    crlfDelay: Number.POSITIVE_INFINITY,
  },);
  try {
    for await (const line of lines) {
      if (line === '') {
        continue;
      }
      /**
       The row this line is.
       */
      const row = rowInLine({ line, },);
      if (row.kind === 'not json') {
        linesNotJson.count += 1;
        continue;
      }
      if (row.kind !== 'answer') {
        continue;
      }
      if (counted.has(row.answer
        .messageId,)) {
        continue;
      }
      counted.add(row.answer
        .messageId,);
      answers.push(row.answer
        .readTokens,);
    }
  }
  catch (error) {
    throw new TranscriptUnreadableError({
      file,
      reason: caughtValueText(error,),
    },);
  }
  return {
    answers,
    linesNotJson: linesNotJson.count,
  };
}
