/**
 The summary's `endedUnits` field: the names of the scopes and units the driver ended when a run ended, present only when it ended
 one, as the run's summary carries them.

 @module
 */

import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  MASKING_NOTHING,
  startRecordOfPiRun,
} from '../dist/final/node/index.mjs';

/**
 A folder a test writes a feed in, removed when the test ends.
 */
type AFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one test's folder.

 @param name - what the folder holds

 @returns the folder

 @example
 ```ts
 await using folder = await makeFolder('summary');
 ```
 */
async function makeFolder(name: string,): Promise<AFolder> {
  const path = await mkdtemp(join(scratchRoot(), `record-units-${name}-`,),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'carries the units the driver ended, and leaves the field out when it ended none',
      fn: async () => {
        await using folder = await makeFolder('ended-units',);
        const record = startRecordOfPiRun({
          feedFile: join(folder.path, 'feed.jsonl',),
          mask: MASKING_NOTHING,
        },);
        const summary = record.summarize({
          endReason: 'stop-file',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
          endedUnits: ['probe-a.scope', 'probe-b.service',],
        },);
        await record.close();
        expect(summary.endedUnits,).toStrictEqual(['probe-a.scope', 'probe-b.service',],);
        const none = startRecordOfPiRun({
          feedFile: join(folder.path, 'feed-none.jsonl',),
          mask: MASKING_NOTHING,
        },);
        const without = none.summarize({
          endReason: 'idle',
          piExit: {},
          piHasExited: true,
          sessionStats: null,
          endedUnits: [],
        },);
        await none.close();
        expect('endedUnits' in without,).toBe(false,);
      },
    },),
  ],
},);
