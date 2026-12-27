/**
 Two reads at once from a closed kept connection both succeed on a Windows host
 whose shell has no `true`: the opener runs a no-op every host shell has. The
 ssh program is a stand-in; no host is reached.
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readHostNoteFiles, } from '../../../dist/final/node/index.mjs';
import {
  envOf,
  makeWorld,
  withEnv,
} from './fixture.host-note-stand-in.ts';

/**
 Alias no other test uses, so its socket in the shared short runtime folder is
 this test's own.
 */
const ALIAS = 'windows-no-true-host';

await describe({
  name: 'two reads at once open one kept connection on a Windows host',
  children: [
    it({
      name: 'both reads answer when the host shell rejects true',
      fn: async () => {
        const world = await makeWorld();
        await writeFile(
          join(
            world.state,
            `${ALIAS}.json`,
          ),
          JSON.stringify({ windowsRejectsTrue: true, },),
        );
        await withEnv({
          env: envOf({
            alias: ALIAS,
            root: world.root,
            state: world.state,
          },),
          fn: async () => {
            /**
             Reads of the notes folder, both started before either finishes.
             */
            const results = await Promise.allSettled([
              readHostNoteFiles({
                alias: ALIAS,
                folder: String.raw`C:\ProgramData\mvm\notes`,
                legacyPath: String.raw`C:\ProgramData\mvm\notes.json`,
                os: 'windows',
              },),
              readHostNoteFiles({
                alias: ALIAS,
                folder: String.raw`C:\ProgramData\mvm\notes`,
                legacyPath: String.raw`C:\ProgramData\mvm\notes.json`,
                os: 'windows',
              },),
            ],);
            for (const result of results) {
              expect(result.status,).toBe('fulfilled',);
            }
          },
        },);
      },
      timeout: 30_000,
    },),
  ],
},);
