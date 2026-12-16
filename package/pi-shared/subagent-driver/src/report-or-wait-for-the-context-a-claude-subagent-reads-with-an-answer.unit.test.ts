/**
 The two modes of the command that counts the context a Claude subagent reads with each answer, run as programs: the report of
 every transcript it is given, the bounded wait for a mark a session names, the stop a transcript that cannot be read gives, and the
 control that no line it prints holds a word of a message's text.

 The transcripts are stand-ins written by hand from the fields the two readers named in
 `a-claude-transcript-read-as-the-answers-it-holds.unit.test.ts` name; no saved session is opened by this file or by the command.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The command, read from the source file the task runs so the invocation is the task's own.
 */
const COMMAND_FILE = new URL('report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer.ts', import.meta.url,).pathname;

/**
 A sentence a transcript's rows carry, which no line of this command may hold: every word of five letters or more in it is a word
 no line of this command prints, which is what the control below reads.
 */
const A_SENTENCE_IN_A_MESSAGE = 'Venetian blinds cover the observatory window';

/**
 The shortest word of that sentence the control accepts as evidence that a message's text was printed: the words of a line this
 command prints are all shorter, so a match of five letters or more is text from a message.
 */
const SHORTEST_WORD_OF_A_MESSAGE = 5;

/**
 The status a report printed exits with, as the command's own README states it.
 */
const STATUS_OF_A_REPORT = 0;

/**
 The status a command a transcript stopped exits with.
 */
const STATUS_A_TRANSCRIPT_COULD_NOT_BE_READ = 2;

/**
 The message id the repeated rows share.
 */
const REPEATED_MESSAGE_ID = 'msg_01HANDRAIL';

/**
 The message id of the transcript's second answer.
 */
const SECOND_MESSAGE_ID = 'msg_02TROMBONE';

/**
 The input tokens of the smaller answer: the newest of a transcript is the larger, so a mark between the two is passed by one
 answer and not by the other.
 */
const SMALLER_ANSWER_TOKENS = 300_000;

/**
 The input tokens of the larger answer.
 */
const LARGER_ANSWER_TOKENS = 600_000;

/**
 A mark between the two answers of the transcript, so the newest answer of it passes and the one before does not.
 */
const MARK_BETWEEN_THE_ANSWERS = 400_000;

/**
 A mark above every answer of the transcript, so no answer of it passes.
 */
const MARK_ABOVE_EVERY_ANSWER = 900_000;

/**
 One answer row of a stand-in transcript, with a message whose text is the sentence above.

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
          text: A_SENTENCE_IN_A_MESSAGE,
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
 A folder the test throws away, holding the transcripts it writes.

 @param request - the number of transcripts, the lines of each, and their names

 @returns the folder, the paths in the order they were written, and how to remove it

 @example
 ```ts
 await using transcripts = await makeTranscripts({ transcripts: [{ name: 'a.jsonl', lines: ['{}',], },], },);
 ```
 */
async function makeTranscripts({
  transcripts,
}: {
  readonly transcripts: readonly {
    readonly name: string;
    readonly lines: readonly string[];
  }[];
}): Promise<{
  readonly folder: string;
  readonly files: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder the transcripts live in.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-claude-context-command-',),);
  /**
   The paths, in the order the transcripts were written.
   */
  const files: string[] = [];
  await Promise.all(transcripts.map(async function writeOne({
    name,
    lines,
  },) {
    /**
     The transcript's path.
     */
    const file = join(folder, name,);
    files.push(file,);
    await writeFile(
      file,
      lines.map(function withItsLineEnding(line,) {
        return `${line}\n`;
      },)
        .join('',),
    );
  },),);
  return {
    folder,
    files,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command as a program.

 @param request - the words the command is given and the home it reads

 @returns the status it exited with, and what it wrote to each stream

 @example
 ```ts
 const ran = await runTheCommand({ words: ['/transcripts/a.jsonl',], home: '/a-home', },);
 ```
 */
async function runTheCommand({
  words,
  home,
}: {
  readonly words: readonly string[];
  readonly home: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [COMMAND_FILE, ...words,], {
      cwd: home,
      env: {
        PATH: dirname(process.execPath,),
        HOME: home,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 60_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 The words of the sentence above that are long enough to be evidence that a message's text was printed.

 @returns every word of five letters or more

 @example
 ```ts
 const words = longWordsOfAMessage();
 ```
 */
function longWordsOfAMessage(): readonly string[] {
  return A_SENTENCE_IN_A_MESSAGE.split(' ',)
    .filter(function longEnough(word,) {
      return word.length >= SHORTEST_WORD_OF_A_MESSAGE;
    },);
}

/**
 Names every word of a message's text that a command's output holds.

 @param request - what the command wrote to each stream

 @returns the words found, empty when it printed none of them

 @example
 ```ts
 const found = wordsOfAMessageIn({ stdout: 'answers 2', stderr: '' },);
 ```
 */
function wordsOfAMessageIn({
  stdout,
  stderr,
}: {
  readonly stdout: string;
  readonly stderr: string;
}): readonly string[] {
  /**
   What the command printed, both streams together.
   */
  const printed = `${stdout}${stderr}`;
  return longWordsOfAMessage()
    .filter(function held(printed_,) {
      return printed.includes(printed_,);
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the report mode',
      children: [
        it({
          name: 'prints one line per transcript it is given, and exits 0',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [
                    answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),
                    answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),
                    answerLineOf({ messageId: SECOND_MESSAGE_ID, inputTokens: LARGER_ANSWER_TOKENS, },),
                  ],
                },
                {
                  name: 'a-second-merge-owner.jsonl',
                  lines: [JSON.stringify({ type: 'user', message: { content: 'a question', }, },),],
                },
              ],
            },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: transcripts.files,
              home: transcripts.folder,
            },);
            expect(ran.stderr,).toBe('',);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout.split('\n',)
              .filter(Boolean,),).toStrictEqual([
                'a-merge-owner.jsonl | answers 2 | read in all 0.9 M | newest answer read 600 k | lines not json 0',
                'a-second-merge-owner.jso | answers 0 | read in all 0.0 M | newest answer read 0 k | lines not json 0',
              ],);
          },
        },),
        it({
          name: 'counts the lines that are not JSON on the line it prints, so a torn write shows',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'being-written.jsonl',
                  lines: [
                    answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),
                    answerLineOf({ messageId: SECOND_MESSAGE_ID, inputTokens: LARGER_ANSWER_TOKENS, },)
                      .slice(0, 20,),
                  ],
                },
              ],
            },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: transcripts.files,
              home: transcripts.folder,
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe('being-written.jsonl | answers 1 | read in all 0.3 M | newest answer read 300 k | lines not json 1\n',);
          },
        },),
        it({
          name: 'stops on a transcript that cannot be read with one line naming the file and the operating system\'s reason, prints no report line, and exits 2',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),],
                },
              ],
            },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: [join(transcripts.folder, 'no-such-owner.jsonl',), ...transcripts.files,],
              home: transcripts.folder,
            },);
            expect(ran.status,).toBe(2,);
            expect(ran.stdout,).toBe('',);
            expect(ran.stderr.split('\n',)
              .filter(Boolean,),).toHaveLength(1,);
            expect(ran.stderr,).toContain('no-such-owner.jsonl: the transcript could not be read (ENOENT:',);
            expect(ran.stderr,).not.toContain('answers 0',);
          },
        },),
        it({
          name: 'refuses a command line with no transcript on it, and says how it is used',
          fn: async () => {
            await using transcripts = await makeTranscripts({ transcripts: [], },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: [],
              home: transcripts.folder,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('Usage: report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer',);
          },
        },),
      ],
    },),
    describe({
      name: 'the waiting mode',
      children: [
        it({
          name: 'ends at once, naming the transcript and its counts, when its newest answer read more than the mark, and exits 0',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [
                    answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),
                    answerLineOf({ messageId: SECOND_MESSAGE_ID, inputTokens: LARGER_ANSWER_TOKENS, },),
                  ],
                },
              ],
            },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: [
                `--mark-tokens=${String(MARK_BETWEEN_THE_ANSWERS,)}`,
                '--bound-seconds=30',
                ...transcripts.files,
              ],
              home: transcripts.folder,
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(
              `PAST THE MARK: a-merge-owner.jsonl read 600 k tokens with its newest answer, of 2 answers, 0.9 M in all, mark ${String(MARK_BETWEEN_THE_ANSWERS,)}\n`,
            );
          },
        },),
        it({
          name: 'ends at the bound saying that no transcript passed the mark, and exits 1',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),],
                },
              ],
            },);
            /**
             What the command came to.
             */
            const ran = await runTheCommand({
              words: [
                `--mark-tokens=${String(MARK_ABOVE_EVERY_ANSWER,)}`,
                '--bound-seconds=1',
                '--period-seconds=1',
                ...transcripts.files,
              ],
              home: transcripts.folder,
            },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toBe(
              `no transcript passed ${String(MARK_ABOVE_EVERY_ANSWER,)} tokens before the bound of 1 second\n`,
            );
          },
        },),
        it({
          name: 'refuses a bound or a period with no mark to wait for, because the mark is the caller\'s',
          fn: async () => {
            await using transcripts = await makeTranscripts({ transcripts: [], },);
            /**
             What the command came to, given a bound and no mark.
             */
            const ran = await runTheCommand({
              words: ['--bound-seconds=30', '/transcripts/a-merge-owner.jsonl',],
              home: transcripts.folder,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--mark-tokens is what the wait is for',);
          },
        },),
        it({
          name: 'holds no mark of its own: one transcript passes the mark of one call and not the mark of the next',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),],
                },
              ],
            },);
            /**
             What the command came to when the mark was below the newest answer the transcript holds.
             */
            const below = await runTheCommand({
              words: ['--mark-tokens=250000', '--bound-seconds=30', ...transcripts.files,],
              home: transcripts.folder,
            },);
            /**
             What the command came to when the mark was above it.
             */
            const above = await runTheCommand({
              words: [`--mark-tokens=${String(MARK_ABOVE_EVERY_ANSWER,)}`, '--bound-seconds=1', '--period-seconds=1', ...transcripts.files,],
              home: transcripts.folder,
            },);
            expect(below.status,).toBe(0,);
            expect(below.stdout,).toContain('PAST THE MARK',);
            expect(above.status,).toBe(1,);
            expect(above.stdout,).toContain('no transcript passed',);
            // The transcript and its counts are the same in both runs: only the mark the caller named decides where it ends.
            expect(below.stdout,).toContain('read 300 k tokens',);
            expect(above.stdout,).not.toContain('PAST THE MARK',);
          },
        },),
      ],
    },),
    describe({
      name: 'the output of the command',
      children: [
        it({
          name: 'prints no word of a message\'s text, whatever a transcript\'s rows hold',
          fn: async () => {
            await using transcripts = await makeTranscripts({
              transcripts: [
                {
                  name: 'a-merge-owner.jsonl',
                  lines: [
                    answerLineOf({ messageId: REPEATED_MESSAGE_ID, inputTokens: SMALLER_ANSWER_TOKENS, },),
                    answerLineOf({ messageId: SECOND_MESSAGE_ID, inputTokens: LARGER_ANSWER_TOKENS, },),
                  ],
                },
                {
                  name: 'rows-that-are-not-json.jsonl',
                  lines: [
                    A_SENTENCE_IN_A_MESSAGE,
                    `{"type":"assistant","message":{${A_SENTENCE_IN_A_MESSAGE}`,
                  ],
                },
                {
                  name: 'a-message-in-another-field.jsonl',
                  lines: [
                    JSON.stringify({
                      type: 'assistant',
                      isSidechain: false,
                      toolUseResult: A_SENTENCE_IN_A_MESSAGE,
                      message: {
                        id: REPEATED_MESSAGE_ID,
                        role: 'assistant',
                        content: [{ type: 'text', text: A_SENTENCE_IN_A_MESSAGE, },],
                        usage: { input_tokens: SMALLER_ANSWER_TOKENS, },
                      },
                    },),
                  ],
                },
              ],
            },);
            /**
             What each run of the command came to.
             */
            const runs = await Promise.all([
              runTheCommand({ words: transcripts.files, home: transcripts.folder, },),
              runTheCommand({
                words: ['--mark-tokens=1', '--bound-seconds=30', ...transcripts.files,],
                home: transcripts.folder,
              },),
              runTheCommand({
                words: ['--mark-tokens=1', '--bound-seconds=1', '--period-seconds=1', join(transcripts.folder, 'no-such-owner.jsonl',),],
                home: transcripts.folder,
              },),
              runTheCommand({ words: ['--help',], home: transcripts.folder, },),
            ],);
            // Every row above carries the sentence, both as a message's text and as a line that is not JSON, and both modes were
            // run over them: a word of it in either stream would be a message's text on its way to a model provider.
            for (const ran of runs) {
              expect(wordsOfAMessageIn(ran,),).toStrictEqual([],);
              expect(`${ran.stdout}${ran.stderr}`,).not.toContain(A_SENTENCE_IN_A_MESSAGE,);
            }
            // The search above is proven able to see a sentence before its empty answer is trusted, and each run is proven to
            // have printed the line it exists to print: a command that printed nothing holds no word of a message and would
            // pass a search that never ran.
            expect(wordsOfAMessageIn({ stdout: A_SENTENCE_IN_A_MESSAGE, stderr: '', },),).toStrictEqual(longWordsOfAMessage(),);
            expect(runs.map(function statusOf(ran,) {
              return ran.status;
            },),).toStrictEqual([
              STATUS_OF_A_REPORT,
              STATUS_OF_A_REPORT,
              STATUS_A_TRANSCRIPT_COULD_NOT_BE_READ,
              STATUS_OF_A_REPORT,
            ],);
            for (const ran of runs) {
              expect(`${ran.stdout}${ran.stderr}`.length,).toBeGreaterThan(0,);
            }
          },
        },),
      ],
    },),
  ],
},);
