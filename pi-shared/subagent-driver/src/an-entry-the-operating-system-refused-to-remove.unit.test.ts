/**
 The sentence a person reads about one entry of a run's scratch folder: the entry that stayed, what was tried of it, the folders inside
 it that kept their modes, and the exact command that removes it, plus the count words the launcher's line carries.

 Every removal here is one the test builds, because a sentence is what this module decides and the removal that produced it is covered by
 `scratch-folder-of-a-run.unit.test.ts` against real folders.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type AnEntryThatStayed,
  type EntryTheRemovalTook,
  type OwnerBitsGivenBack,
  foldersTextOf,
  sentenceOfARemoval,
} from '../dist/final/node/index.mjs';

/**
 The scratch folder every removal here is of, which is where a run of the name `copy-route` writes.
 */
const FOLDER = '/fixture/homedir/temp/agent/copy-route-scratch';

/**
 One folder of a fixture given back its owner bits: the `mnt` folder a container build left of mode `0o100`.
 */
const GIVEN_BACK: OwnerBitsGivenBack = {
  folder: `${FOLDER}/temporary-files-pi-wrote/buildah123/mnt`,
  was: 0o100,
  now: 0o700,
};

/**
 Reads the sentence of one removal, which only an entry that needs a word carries.

 @param removal - what the removal came to

 @returns the sentence, which the assertions read

 @throws Error when the removal carries no sentence, which would make every assertion about it test the wrong arm

 @example
 ```ts
 const sentence = sentenceFor(tookTheEntry);
 ```
 */
function sentenceFor(removal: EntryTheRemovalTook | AnEntryThatStayed,): string {
  /**
   The sentence the launcher's line carries.
   */
  const sentence = sentenceOfARemoval({ removal, },);
  if (sentence === '') {
    throw new Error(`the removal carried no sentence, so there is nothing to read about ${removal.entry}`,);
  }
  return sentence;
}

await describe({
  name: '',
  children: [
    describe({
      name: sentenceOfARemoval.name,
      children: [
        it({
          name: "says nothing of an entry that went at once, since the line's count of removed entries says it went",
          fn: async () => {
            expect(sentenceOfARemoval({
              removal: {
                entry: 'build',
                path: `${FOLDER}/build`,
                went: true,
                givenBack: [],
              },
            },),).toBe('',);
          },
        },),
        it({
          name: 'says the owner bits of one folder inside the entry had to be given back before it went',
          fn: async () => {
            expect(sentenceFor({
              entry: 'temporary-files-pi-wrote',
              path: `${FOLDER}/temporary-files-pi-wrote`,
              went: true,
              givenBack: [GIVEN_BACK,],
            },),).toBe(
              'temporary-files-pi-wrote went only after the owner\'s read, write and enter bits were given back to 1 folder inside it ('
                + `${GIVEN_BACK.folder}, 0o100 became 0o700)`,
            );
          },
        },),
        it({
          name: 'counts the folders rather than naming a mode when more than one was given its bits back',
          fn: async () => {
            expect(sentenceFor({
              entry: 'build',
              path: `${FOLDER}/build`,
              went: true,
              givenBack: [
                GIVEN_BACK,
                {
                  folder: `${FOLDER}/build/layer`,
                  was: 0o500,
                  now: 0o700,
                },
              ],
            },),).toContain('were given back to 2 folders inside it',);
          },
        },),
        it({
          name: 'says a second removal was refused, names the folder that kept its mode, and gives the command that removes the entry',
          fn: async () => {
            expect(sentenceFor({
              entry: 'temporary-files-pi-wrote',
              path: `${FOLDER}/temporary-files-pi-wrote`,
              went: false,
              answer: 'EBUSY: resource busy or locked, rmdir \'/a/mnt\'',
              repair: {
                given: [],
                stands: ['/a/mnt is on another filesystem, which a mount put there, so nothing of it was touched',],
              },
            },),).toBe(
              'temporary-files-pi-wrote: a removal was refused, and a second removal was refused too ('
                + 'EBUSY: resource busy or locked, rmdir \'/a/mnt\'); left as they are: /a/mnt is on another filesystem, which a mount put '
                + `there, so nothing of it was touched; to remove it, run: chmod --recursive u+rwX -- '${FOLDER}/temporary-files-pi-wrote'`
                + ` && rm --recursive --force -- '${FOLDER}/temporary-files-pi-wrote'`,
            );
          },
        },),
        it({
          name: 'says no folder inside the entry lacked the owner bits when the walk found nothing to change and nothing that stands',
          fn: async () => {
            expect(sentenceFor({
              entry: 'build',
              path: `${FOLDER}/build`,
              went: false,
              answer: 'EPERM: operation not permitted, unlink \'/a/file\'',
              repair: { given: [], stands: [], },
            },),).toContain('no folder inside it lacked the owner\'s read, write and enter bits',);
          },
        },),
        it({
          name: 'says the folders that were given their bits back when a second removal was refused as well',
          fn: async () => {
            expect(sentenceFor({
              entry: 'build',
              path: `${FOLDER}/build`,
              went: false,
              answer: 'EPERM: operation not permitted, unlink \'/a/file\'',
              repair: { given: [GIVEN_BACK,], stands: [], },
            },),).toContain(
              'the owner\'s read, write and enter bits were given back to 1 folder inside it ('
                + `${GIVEN_BACK.folder}, 0o100 became 0o700)`,
            );
          },
        },),
        it({
          name: 'reads a path holding a quote as one shell word, so the command names the path the line named and no other',
          fn: async () => {
            /**
             The entry whose run name holds a quote, which is a path no unquoted shell word can carry.
             */
            const entry = 'a run\'s build';
            expect(sentenceFor({
              entry,
              path: `${FOLDER}/${entry}`,
              went: false,
              answer: 'EACCES: permission denied, scandir \'/a/mnt\'',
              repair: { given: [], stands: [], },
            },),).toContain(`-- '${FOLDER}/a run'\\''s build'`,);
          },
        },),
      ],
    },),
    describe({
      name: foldersTextOf.name,
      children: [
        it({
          name: 'says no folder for none, 1 folder for one, and the count for more',
          fn: async () => {
            expect(foldersTextOf({ count: 0, },),).toBe('no folder',);
            expect(foldersTextOf({ count: 1, },),).toBe('1 folder',);
            expect(foldersTextOf({ count: 2, },),).toBe('2 folders',);
          },
        },),
      ],
    },),
  ],
},);
