/**
 Reading ten host notes is one command on the host.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readHostNotes, } from '../../../dist/final/node/index.mjs';
import {
  envOf,
  hostCallCount,
  makeWorld,
  noteOf,
  withEnv,
  writeNoteFile,
} from './fixture.host-note-stand-in.ts';

await describe({
  name: 'one host call reads every note',
  children: [
    it({
      name: 'reads ten notes with one host call',
      fn: async () => {
        const world = await makeWorld();
        for (let index = 0; index < 10; index += 1) {
          // oxlint-disable-next-line no-await-in-loop -- one note file written at a time
          await writeNoteFile({
            note: noteOf({
              attempt: `attempt-${String(index,)}`,
              name: `mac-${String(index,)}`,
            },),
            root: world.root,
          },);
        }
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const before = await hostCallCount({ state: world.state, },);
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            const after = await hostCallCount({ state: world.state, },);
            expect(notes,).toHaveLength(10,);
            expect(after - before,).toBe(1,);
          },
        },);
      },
    },),
  ],
},);
