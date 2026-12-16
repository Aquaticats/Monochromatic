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
            const scan = await readTextUnits(transcript,);
            expect(scan.units,)
              .toEqual([validThinking,],);
          },
        },),
      ],
    },),
  ],
},);
