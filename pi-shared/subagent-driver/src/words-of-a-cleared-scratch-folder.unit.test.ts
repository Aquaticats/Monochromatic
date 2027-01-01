/**
 The words a reader acts on about one run's scratch folder: which entries a count names, what the line says after its count, and the
 sentence a folder that cannot be read is kept with.

 Every folder here is one of this test's own under the harness's scratch root, and every removal is one the test builds: what this
 module decides is the text, and the removals that produce it are covered by `scratch-folder-of-a-run.unit.test.ts` against real
 folders.

 @module
 */

import {
  mkdir,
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
  KEPT_FOLDER_NAME,
  detailOfTheLine,
  entriesOrTheAnswer,
  entriesTextOf,
  keptClauseOf,
  removedClauseOf,
} from '../dist/final/node/index.mjs';

/**
 The scratch folder every line here is about, which is where a run of the name `copy-route` writes.
 */
const FOLDER = '/fixture/homedir/temp/agent/copy-route-scratch';

/**
 One folder of a fixture given back its owner bits: the `mnt` folder a container build left of mode `0o100`.
 */
const GIVEN_BACK = {
  folder: `${FOLDER}/temporary-files-pi-wrote/buildah123/mnt`,
  was: 0o100,
  now: 0o700,
} as const;

await describe({
  name: '',
  children: [
    describe({
      name: entriesTextOf.name,
      children: [
        it({
          name: 'says one entry for a count of one, and the count with its noun for any other',
          fn: async () => {
            expect(entriesTextOf({ count: 0, },),).toBe('0 entries',);
            expect(entriesTextOf({ count: 1, },),).toBe('1 entry',);
            expect(entriesTextOf({ count: 2, },),).toBe('2 entries',);
          },
        },),
      ],
    },),
    describe({
      name: removedClauseOf.name,
      children: [
        it({
          name: 'says nothing was removed for none, and what was removed for a count',
          fn: async () => {
            expect(removedClauseOf({ count: 0, },),).toBe('nothing was removed',);
            expect(removedClauseOf({ count: 1, },),).toBe('1 entry removed',);
            expect(removedClauseOf({ count: 3, },),).toBe('3 entries removed',);
          },
        },),
      ],
    },),
    describe({
      name: detailOfTheLine.name,
      children: [
        it({
          name: 'says nothing at all when the folder\'s own mode stands nowhere and every entry went at once',
          fn: async () => {
            expect(detailOfTheLine({
              ownModeStands: '',
              removals: [{
                entry: 'build',
                path: `${FOLDER}/build`,
                went: true,
                givenBack: [],
              },],
              reportSentences: [],
            },),).toBe('',);
          },
        },),
        it({
          name: 'says the folder\'s own mode stands when the walk could not give it back',
          fn: async () => {
            expect(detailOfTheLine({
              ownModeStands: `${FOLDER} belongs to uid 0 and this account is uid 1000`,
              removals: [],
              reportSentences: [],
            },),).toBe(`. the folder's own mode stands: ${FOLDER} belongs to uid 0 and this account is uid 1000`,);
          },
        },),
        it({
          name: 'says what a removal gave back before it went, and what an entry that stayed was tried with',
          fn: async () => {
            expect(detailOfTheLine({
              ownModeStands: '',
              removals: [
                {
                  entry: 'temporary-files-pi-wrote',
                  path: `${FOLDER}/temporary-files-pi-wrote`,
                  went: true,
                  givenBack: [GIVEN_BACK,],
                },
                {
                  entry: 'build',
                  path: `${FOLDER}/build`,
                  went: false,
                  answer: 'EACCES: permission denied, unlink \'/a/file\'',
                  repair: { given: [], stands: [], },
                },
              ],
              reportSentences: [],
            },),).toBe(
              `. temporary-files-pi-wrote went only after the owner's read, write and enter bits were given back to 1 folder inside it (`
                + `${GIVEN_BACK.folder}, 0o100 became 0o700). build: a removal was refused, and a second removal was refused too`
                + ' (EACCES: permission denied, unlink \'/a/file\'); no folder inside it lacked the owner\'s read, write and enter bits;'
                + ` to remove it, run: chmod --recursive u+rwX -- '${FOLDER}/build' && rm --recursive --force -- '${FOLDER}/build'`,
            );
          },
        },),
        it({
          name: 'says what became of a path the run\'s report names, after what was removed',
          fn: async () => {
            /**
             Where the file the report names stands once it is moved into the kept folder.
             */
            const keptAt = `${FOLDER}/${KEPT_FOLDER_NAME}/logs/a.txt`;
            expect(detailOfTheLine({
              ownModeStands: '',
              removals: [{
                entry: 'build',
                path: `${FOLDER}/build`,
                went: true,
                givenBack: [],
              },],
              reportSentences: [`the report names logs/a.txt, and it was moved to ${keptAt}`,],
            },),).toBe(`. the report names logs/a.txt, and it was moved to ${keptAt}`,);
          },
        },),
      ],
    },),
    describe({
      name: keptClauseOf.name,
      children: [
        it({
          name: 'says nothing for a report that named no file the clearing kept',
          fn: async () => {
            expect(keptClauseOf({ count: 0, },),).toBe('',);
          },
        },),
        it({
          name: 'says one file for a count of one, and the count with its noun for any other',
          fn: async () => {
            expect(keptClauseOf({ count: 1, },),).toBe(', and 1 file the report names was moved into the kept folder',);
            expect(keptClauseOf({ count: 3, },),).toBe(', and 3 files the report names were moved into the kept folder',);
          },
        },),
      ],
    },),
    describe({
      name: entriesOrTheAnswer.name,
      children: [
        it({
          name: 'reads the entries of a folder that is there',
          fn: async () => {
            /**
             The folder of this test's own, under the harness's scratch root, which the disposer removes however the test ends.
             */
            const home = await mkdtemp(join(scratchRoot(), 'words-of-a-cleared-folder-',),);
            await using folder = {
              path: home,
              async [Symbol.asyncDispose]() {
                await rm(
                  home,
                  { recursive: true, force: true, },
                );
              },
            };
            await mkdir(join(
              folder.path,
              'build',
            ),);
            expect(await entriesOrTheAnswer({
              folder: folder.path,
              ownModeStands: '',
            },),).toEqual({ entries: ['build',], },);
          },
        },),
        it({
          name: 'says what the operating system answered for a folder that is not there, and repeats the folder\'s own reason when one stands',
          fn: async () => {
            /**
             A path no folder of this test's own is at.
             */
            const missing = join(
              scratchRoot(),
              'words-of-a-cleared-folder-not-there',
            );
            /**
             What the reading answered with no reason of the folder's own to repeat.
             */
            const alone = await entriesOrTheAnswer({
              folder: missing,
              ownModeStands: '',
            },);
            expect(alone,).toHaveProperty('answered',);
            expect((alone as { readonly answered: string }).answered,).toContain('it could not be read:',);
            expect((alone as { readonly answered: string }).answered,).toContain('ENOENT',);
            expect((alone as { readonly answered: string }).answered,).not.toContain(', and ',);
            /**
             What the reading answered with the folder's own reason standing.
             */
            const withReason = await entriesOrTheAnswer({
              folder: missing,
              ownModeStands: `${missing} belongs to uid 0`,
            },);
            expect(withReason,).toHaveProperty('answered',);
            expect((withReason as { readonly answered: string }).answered,).toContain(`, and ${missing} belongs to uid 0`,);
          },
        },),
      ],
    },),
  ],
},);
