/**
 A note removed between the folder listing and its read is simply no note; a
 note that still stands and is empty is named as damaged.

 @module
 */

import {
  chmod,
  mkdir,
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
  withEnv,
  writeNoteFile,
  type HostNoteWorld,
} from './fixture.host-note-stand-in.ts';

/**
 Writes a stand-in base64 that removes one file before answering empty.

 @param target - absolute path of the file to remove

 @param world - test world whose ssh state holds the program folder

 @returns program folder to put first on the stand-in host's path

 @example
 ```ts
 const bin = await writeVanishingBase64({ target: '/a/notes.json', world });
 ```
 */
async function writeVanishingBase64({
  target,
  world,
}: {
  readonly target: string;
  readonly world: HostNoteWorld;
},): Promise<string> {
  /**
   Folder holding the test's own base64.
   */
  const bin = join(
    world.state,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   Path of the test's own base64.
   */
  const program = join(
    bin,
    'base64',
  );
  await writeFile(
    program,
    `#!/bin/sh\nrm -f -- '${target}'\n`,
  );
  await chmod(
    program,
    0o755,
  );
  return bin;
}

await describe({
  name: 'a note gone before its read is no note',
  concurrency: 1,
  children: [
    it({
      name: 'skips a Mac note removed between listing and reading without a warning',
      fn: async ctx => {
        const world = await makeWorld();
        const note = noteOf({ attempt: 'gone-attempt', name: 'gone', },);
        await writeNoteFile({ note, root: world.root, },);
        /**
         Note file the test's base64 removes.
         */
        const target = join(
          world.root,
          'notes',
          'gone-attempt.json',
        );
        /**
         Program folder holding the vanishing base64.
         */
        const bin = await writeVanishingBase64({
          target,
          world,
        },);
        await withEnv({
          env: {
            ...envOf({
              alias: 'mac-host',
              root: world.root,
              state: world.state,
            },),
            MVM_FAKE_HOST_PATH_PREFIX: bin,
          },
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes,).toEqual([],);
            expect(warn.getCalls(),).toHaveLength(0,);
          },
        },);
      },
    },),
    it({
      name: 'skips a Mac old notes file removed between listing and reading without a warning',
      fn: async ctx => {
        const world = await makeWorld();
        /**
         Old single notes file the test's base64 removes.
         */
        const target = join(
          world.root,
          'notes.json',
        );
        await writeFile(
          target,
          JSON.stringify([noteOf({ attempt: 'old-attempt', name: 'old', },)],),
        );
        /**
         Program folder holding the vanishing base64.
         */
        const bin = await writeVanishingBase64({
          target,
          world,
        },);
        await withEnv({
          env: {
            ...envOf({
              alias: 'mac-host',
              root: world.root,
              state: world.state,
            },),
            MVM_FAKE_HOST_PATH_PREFIX: bin,
          },
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes,).toEqual([],);
            expect(warn.getCalls(),).toHaveLength(0,);
          },
        },);
      },
    },),
    it({
      name: 'names a Mac standing empty note as damaged',
      fn: async ctx => {
        const world = await makeWorld();
        await writeNoteFile({
          note: noteOf({ attempt: 'empty-attempt', name: 'empty', },),
          root: world.root,
        },);
        await writeFile(
          join(
            world.root,
            'notes',
            'empty-attempt.json',
          ),
          '',
        );
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            /**
             Warning text written during the read.
             */
            const warningText = warn.getCalls()
              .map(function callText(call,) {
                return call.args
                  .map(String,)
                  .join(' ',);
              },)
              .join('\n',);
            expect(notes,).toEqual([],);
            expect(warningText,).toContain('empty-attempt.json',);
          },
        },);
      },
    },),
    it({
      name: 'names a Mac standing empty old notes file as damaged',
      fn: async ctx => {
        const world = await makeWorld();
        await writeFile(
          join(
            world.root,
            'notes.json',
          ),
          '',
        );
        await withEnv({
          env: envOf({
            alias: 'mac-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            /**
             Warning text written during the read.
             */
            const warningText = warn.getCalls()
              .map(function callText(call,) {
                return call.args
                  .map(String,)
                  .join(' ',);
              },)
              .join('\n',);
            expect(notes,).toEqual([],);
            expect(warningText,).toContain('notes.json',);
          },
        },);
      },
    },),
    it({
      name: 'skips a Windows note removed between listing and reading without a warning',
      fn: async ctx => {
        const world = await makeWorld();
        await writeNoteFile({
          note: noteOf({ attempt: 'gone-win', name: 'gone', },),
          root: world.root,
        },);
        await withEnv({
          env: {
            ...envOf({
              alias: 'win-host',
              root: world.root,
              state: world.state,
            },),
            MVM_FAKE_HOST_VANISH_WINDOWS_NOTE: 'gone-win.json',
          },
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'win-host',
              os: 'windows',
            },);
            expect(notes,).toEqual([],);
            expect(warn.getCalls(),).toHaveLength(0,);
          },
        },);
      },
    },),
    it({
      name: 'names a Windows standing empty note as damaged',
      fn: async ctx => {
        const world = await makeWorld();
        await writeNoteFile({
          note: noteOf({ attempt: 'empty-win', name: 'empty', },),
          root: world.root,
        },);
        await writeFile(
          join(
            world.root,
            'notes',
            'empty-win.json',
          ),
          '',
        );
        await withEnv({
          env: envOf({
            alias: 'win-host',
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            const warn = ctx.sinon.spy(console, 'warn',);
            const notes = await readHostNotes({
              alias: 'win-host',
              os: 'windows',
            },);
            /**
             Warning text written during the read.
             */
            const warningText = warn.getCalls()
              .map(function callText(call,) {
                return call.args
                  .map(String,)
                  .join(' ',);
              },)
              .join('\n',);
            expect(notes,).toEqual([],);
            expect(warningText,).toContain('empty-win.json',);
          },
        },);
      },
    },),
  ],
},);
