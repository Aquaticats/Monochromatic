/**
 The stand-in `beam` program appends one line for each call. A test reads that
 record while a stand-in still writes or after one was killed, so the last line
 can be half a line.

 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { beamCalls, } from './fixture.beam-world.ts';

await describe({
  name: 'the call record of the stand-in beam program',
  children: [
    it({
      name: 'leaves out a last line whose end is not written yet',
      fn: async () => {
        /**
         Folder of a stand-in world that holds only the call record.
         */
        const state = await mkdtemp(join(
          scratchRoot(),
          'beam-half-written-call-',
        ),);
        await writeFile(
          join(
            state,
            'calls.jsonl',
          ),
          `${JSON.stringify({ args: ['machine', 'list',], },)}\n{"args":["machine","del`,
        );
        /**
         Calls the record holds.
         */
        const calls = await beamCalls({ state, },);
        await rm(
          state,
          { recursive: true, },
        );
        expect(calls,).toEqual([['machine', 'list',],],);
      },
    },),
  ],
},);
