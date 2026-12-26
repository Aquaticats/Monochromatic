/**
 A create writing between a destroy's read and its write keeps the new note.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
} from '../../../dist/final/node/index.mjs';
import {
  envOf,
  makeWorld,
  noteOf,
  waitForFile,
  withEnv,
} from './fixture.host-note-stand-in.ts';

await describe({
  name: 'a destroy write keeps a new create note',
  children: [
    it({
      name: 'keeps a new note when a create writes between a destroy read and write',
      fn: async () => {
        const world = await makeWorld();
        const oldNote = noteOf({ attempt: 'old-attempt', name: 'old-machine', },);
        await writeFile(
          join(world.root, 'notes.json',),
          JSON.stringify([oldNote,],),
        );
        const reached = join(world.state, 'gate-reached',);
        const release = join(world.state, 'gate-release',);
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            await writeFile(
              join(world.state, 'mac-host.json',),
              JSON.stringify({
                mode: 'ok',
                pauseContains: 'base64 -d >',
                pauseReached: reached,
                pauseRelease: release,
              },),
            );
            const createPromise = writeHostNoteBeforeMachine({
              alias: 'mac-host',
              backend: 'utm',
              folder: join(world.root, 'new-machine-attempt',),
              name: 'new-machine',
              os: 'macos',
            },);
            await waitForFile(reached,);
            await removeHostNote({
              alias: 'mac-host',
              attempt: oldNote.attempt,
              name: oldNote.name,
              os: 'macos',
            },);
            await writeFile(release, 'go',);
            const created = await createPromise;
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes.map(function attempt(note,) {
              return note.attempt;
            },),).toEqual([created.attempt,],);
          },
        },);
      },
      timeout: 30_000,
    },),
  ],
},);
