/**
 Tests for the recorded-terminal caption writer's input checks.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  writeCaptionToRecordedTerminal,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: writeCaptionToRecordedTerminal.name,
      children: [
        it({
          name: 'refuses to show a caption without a pseudo-terminal process id',
          fn: async () => {
            let caught: unknown;
            try {
              await writeCaptionToRecordedTerminal({ line: 'caption', },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('no process id',);
          },
        },),
      ],
    },),
  ],
},);
