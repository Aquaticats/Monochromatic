import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { NOT_PARSED, } from './jsonl.ts';
import {
  TAIL_BYTES,
  readTextUnits,
} from './transcript-read.ts';

/**
 Scratch directory for this suite's transcript fixtures, removed when this
 module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'transcript-read-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 Transcript line carrying one assistant thinking unit.

 @param thinking - Reasoning text of the unit

 @returns one JSONL line

 @example
 ```ts
 thinkingLine('Quadratic, but the lines are short.');
 ```
 */
function thinkingLine(thinking: string,): string {
  return JSON.stringify({
    type: 'assistant',
    message: {
      content: [{ type: 'thinking', thinking, },],
    },
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'NOT_PARSED',
      children: [
        it({
          name: 'is a unique symbol rather than a string a valid parse can equal',
          fn: async () => {
            expect(typeof NOT_PARSED,)
              .toBe('symbol',);
          },
        },),
      ],
    },),
    describe({
      name: readTextUnits.name,
      children: [
        it({
          name: 'skips transcript lines whose JSON value is not a record',
          fn: async () => {
            const transcript = join(SCRATCH, 'non-record-transcript.jsonl',);
            const validThinking = 'Quadratic, but the lines are short.';
            await writeFile(
              transcript,
              `null\n42\n"not-parsed"\n[1,2]\n${thinkingLine(validThinking,)}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([validThinking,],);
          },
        },),
        it({
          name: 'reads only the bytes the file delivered when the read falls short',
          fn: async () => {
            /**
             Real transcript fixture, empty so only the injected handle can supply rows.
             */
            const transcript = join(SCRATCH, 'short-read-transcript.jsonl',);
            await writeFile(transcript, '',);
            /**
             Valid transcript row delivered without its trailing newline, as a truncated write leaves it.
             */
            const validThinking = 'Quadratic, but the lines are short.';
            const delivered = Buffer.from(thinkingLine(validThinking,),);
            /**
             Bytes the size lookup promised beyond what the read delivers.
             */
            const promisedExtra = 8;
            const scan = await readTextUnits({
              transcriptPath: transcript,
              openTranscript: async function openShortReader() {
                return {
                  stat: async function statPromised() {
                    return { size: delivered.length + promisedExtra, };
                  },
                  read: async function readDelivered(
                    buffer,
                    offset,
                    length,
                    position,
                  ) {
                    const remaining = Math.max(
                      0,
                      delivered.length - position,
                    );
                    const count = Math.min(
                      remaining,
                      length,
                    );
                    delivered.copy(
                      buffer,
                      offset,
                      position,
                      position + count,
                    );
                    return { bytesRead: count, };
                  },
                  async [Symbol.asyncDispose]() {},
                };
              },
            },);
            expect(scan.units,)
              .toEqual([validThinking,],);
          },
        },),
        it({
          name: 'collects text blocks from a user row',
          fn: async () => {
            const transcript = join(SCRATCH, 'user-text-transcript.jsonl',);
            const firstText = 'User authored first sentence.';
            const secondText = 'User authored second sentence.';
            await writeFile(
              transcript,
              `${JSON.stringify({
                type: 'user',
                message: {
                  content: [
                    { type: 'text', text: firstText, },
                    { type: 'text', text: secondText, },
                  ],
                },
              },)}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([firstText, secondText,],);
            expect(scan.rows,)
              .toBe(1,);
          },
        },),
        it({
          name: 'collects nothing from a user row with a tool result block',
          fn: async () => {
            const transcript = join(SCRATCH, 'user-tool-result-transcript.jsonl',);
            const nestedText = 'Nested tool result text stays out.';
            await writeFile(
              transcript,
              `${JSON.stringify({
                type: 'user',
                message: {
                  content: [
                    {
                      type: 'tool_result',
                      tool_use_id: 'toolu_1',
                      content: [{ type: 'text', text: nestedText, },],
                    },
                  ],
                },
              },)}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([],);
            expect(scan.rows,)
              .toBe(1,);
          },
        },),
        it({
          name: 'collects message blocks from a row that is neither user nor assistant',
          fn: async () => {
            const transcript = join(SCRATCH, 'api-request-blob-transcript.jsonl',);
            const blobThinking = 'Blob reasoning text.';
            const blobText = 'Blob visible text.';
            await writeFile(
              transcript,
              `${JSON.stringify({
                type: 'api-request-blob',
                message: {
                  role: 'assistant',
                  content: [
                    { type: 'thinking', thinking: blobThinking, },
                    { type: 'text', text: blobText, },
                  ],
                },
              },)}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([blobThinking, blobText,],);
            expect(scan.rows,)
              .toBe(1,);
          },
        },),
        it({
          name: 'collects units and counts rows across a mixed tail',
          fn: async () => {
            const transcript = join(SCRATCH, 'mixed-tail-transcript.jsonl',);
            const assistantThinking = 'Assistant thinking unit.';
            const userText = 'User text unit.';
            const blobText = 'Blob text unit.';
            const mixedContent = [
              thinkingLine(assistantThinking,),
              JSON.stringify({
                type: 'user',
                message: {
                  content: [{ type: 'text', text: userText, },],
                },
              },),
              JSON.stringify({
                type: 'user',
                message: {
                  content: [
                    {
                      type: 'tool_result',
                      tool_use_id: 'toolu_1',
                      content: 'Tool output only.',
                    },
                  ],
                },
              },),
              JSON.stringify({
                type: 'api-request-blob',
                message: {
                  role: 'assistant',
                  content: [{ type: 'text', text: blobText, },],
                },
              },),
              '',
              'not json at all',
            ]
              .join('\n',);
            await writeFile(
              transcript,
              `${mixedContent}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([assistantThinking, userText, blobText,],);
            expect(scan.rows,)
              .toBe(5,);
          },
        },),
        it({
          name: 'drops a partial first row when the tail starts mid-row',
          fn: async () => {
            const transcript = join(SCRATCH, 'cut-first-row-transcript.jsonl',);
            const droppedThinking = 'x'.repeat(TAIL_BYTES,);
            const keptUserText = 'User text after the cut.';
            const keptBlobText = 'Blob text after the cut.';
            const keptAssistantThinking = 'Assistant thinking after the cut.';
            const giantRow = JSON.stringify({
              type: 'assistant',
              message: {
                content: [{ type: 'thinking', thinking: droppedThinking, },],
              },
            },);
            const keptLines = [
              JSON.stringify({
                type: 'user',
                message: {
                  content: [{ type: 'text', text: keptUserText, },],
                },
              },),
              JSON.stringify({
                type: 'api-request-blob',
                message: {
                  role: 'assistant',
                  content: [{ type: 'text', text: keptBlobText, },],
                },
              },),
              thinkingLine(keptAssistantThinking,),
            ];
            await writeFile(
              transcript,
              `${giantRow}\n${keptLines.join('\n',)}\n`,
              'utf8',
            );
            const scan = await readTextUnits({ transcriptPath: transcript, },);
            expect(scan.units,)
              .toEqual([keptUserText, keptBlobText, keptAssistantThinking,],);
            expect(scan.rows,)
              .toBe(keptLines.length,);
          },
        },),
      ],
    },),
  ],
},);
