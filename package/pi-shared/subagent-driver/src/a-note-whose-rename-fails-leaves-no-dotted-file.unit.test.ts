/**
 A note whose rename onto its published name fails removes the dotted file it wrote first, so the inbox is as empty as it was
 and the next note of that name is not blocked by a file the driver never reads.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readdir,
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
import {
  NoteNotPublishedError,
  publishNote,
} from '../dist/final/node/index.mjs';

await describe({
  name: publishNote.name,
  children: [
    it({
      name: 'removes the dotted file when the rename onto the published name fails',
      fn: async () => {
        /**
         The throwaway folder holding the run.
         */
        const path = await mkdtemp(join(scratchRoot(), 'pi-note-rename-failure-',),);
        await using folder = {
          /**
           The run folder the driver made.
           */
          runFolder: join(path, 'a-round-1',),
          async [Symbol.asyncDispose]() {
            await rm(path, { recursive: true, force: true, },);
          },
        };
        await mkdir(join(folder.runFolder, 'inbox',), { recursive: true, },);
        await writeFile(join(folder.runFolder, 'feed.jsonl',), '\n',);
        /**
         Why the note was not published.
         */
        let caught: unknown;
        try {
          await publishNote({
            runFolder: folder.runFolder,
            name: 'a-note.txt',
            text: 'go on\n',
            renameFile: async function refuseRename() {
              throw Object.assign(new Error('the stand-in rename refused',), { code: 'EIO', },);
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NoteNotPublishedError,);
        expect((caught as Error).message,).toContain('a-note.txt',);
        /**
         Every entry the inbox holds, which is none.
         */
        const entries = await readdir(join(folder.runFolder, 'inbox',),);
        expect(entries,).toEqual([],);
      },
    },),
  ],
},);
