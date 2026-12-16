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
import { readTextUnits, } from './transcript-read.ts';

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
      ],
    },),
  ],
},);
