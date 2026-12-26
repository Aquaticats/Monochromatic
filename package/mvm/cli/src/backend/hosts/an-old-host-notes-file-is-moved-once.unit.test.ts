/**
 An old single notes file is read once, moved to one file per attempt, and
 removed; a move cut off after the first of two notes is finished by the next
 reader with no note twice.

 @module
 */

import {
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readHostNotes, } from '../../../dist/final/node/index.mjs';
import {
  envOf,
  makeWorld,
  noteOf,
  pathStands,
  withEnv,
  writeNoteFile,
} from './fixture.host-note-stand-in.ts';

await describe({
  name: 'an old host notes file is moved once',
  concurrency: 1,
  children: [
    it({
      name: 'reads an old notes.json once, moves its notes to their own files and removes it',
      fn: async () => {
        const world = await makeWorld();
        const first = noteOf({ attempt: 'legacy-1', name: 'legacy-one', },);
        const second = noteOf({ attempt: 'legacy-2', name: 'legacy-two', state: 'making', },);
        await writeFile(
          join(world.root, 'notes.json',),
          JSON.stringify([
            first,
            second,
          ],),
        );
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes,).toEqual([
              first,
              second,
            ],);
            const entries = await readdir(join(world.root, 'notes',),);
            const sortedEntries = entries.toSorted();
            expect(sortedEntries,).toEqual(['legacy-1.json', 'legacy-2.json',],);
            const legacyGone = await pathStands(join(world.root, 'notes.json',),);
            expect(legacyGone,).toBe(false,);
          },
        },);
      },
    },),
    it({
      name: 'finishes a move cut off after the first of two notes with no note twice',
      fn: async () => {
        const world = await makeWorld();
        const first = noteOf({ attempt: 'cut-1', name: 'cut-one', },);
        const second = noteOf({ attempt: 'cut-2', name: 'cut-two', state: 'making', },);
        await writeNoteFile({ note: first, root: world.root, },);
        await writeFile(
          join(world.root, 'notes.json',),
          JSON.stringify([
            first,
            second,
          ],),
        );
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes.map(function attempt(note,) {
              return note.attempt;
            },),).toEqual(['cut-1', 'cut-2',],);
            const entries = await readdir(join(world.root, 'notes',),);
            expect(entries.toSorted(),).toEqual(['cut-1.json', 'cut-2.json',],);
            const legacyGone = await pathStands(join(world.root, 'notes.json',),);
            expect(legacyGone,).toBe(false,);
          },
        },);
      },
    },),
  ],
},);
