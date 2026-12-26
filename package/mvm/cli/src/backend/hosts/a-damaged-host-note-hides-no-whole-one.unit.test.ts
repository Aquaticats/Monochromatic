/**
 A note cut in the middle is named in the warning and still lets a whole note
 beside it be read.

 @module
 */

import { writeFile, } from 'node:fs/promises';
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
} from './fixture.host-note-stand-in.ts';

await describe({
  name: 'a damaged host note hides no whole one',
  children: [
    it({
      name: 'names a note cut in the middle and still returns a whole one beside it',
      fn: async ctx => {
        const world = await makeWorld();
        const whole = noteOf({ attempt: 'whole-attempt', name: 'whole', },);
        const cut = noteOf({ attempt: 'cut-attempt', name: 'cut', },);
        await writeNoteFile({ note: whole, root: world.root, },);
        const cutText = JSON.stringify(cut,);
        await writeFile(
          join(world.root, 'notes', 'cut-attempt.json',),
          cutText.slice(
            0,
            20,
          ),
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
            const warningText = warn.getCalls()
              .map(function callText(call,) {
                return call.args
                  .map(String,)
                  .join(' ',);
              },)
              .join('\n',);
            expect(notes.map(function attempt(note,) {
              return note.attempt;
            },),).toEqual(['whole-attempt',],);
            expect(warningText,).toContain('cut-attempt.json',);
          },
        },);
      },
    },),
  ],
},);
