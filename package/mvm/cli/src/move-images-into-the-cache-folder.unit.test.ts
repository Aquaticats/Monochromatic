/**
 Tests for the move of the images an earlier `mvm` left in the data folder into
 the account's cache folder.

 Every case builds its own two folders under the test scratch root, so nothing
 reads or writes the account's `~/.cache` or `~/.local/share/mvm`, and a case
 that made a folder unreadable makes it readable again before its fixture is
 removed.

 Each arm has a control beside it:

 - the move of a downloaded image is held by the case where the cache folder
   already holds that name, whose file must come through byte for byte;
 - the link a baked template leaves behind is held by the case reading the old
   path back, which fails unless the link leads to the copy;
 - the move happening at all is held by the case whose source folder does not
   exist, which must answer with an empty outcome rather than making anything.

 @module
 */

import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  readlink,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { FixedImageSpec, } from '../dist/final/node/index.mjs';
import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home

/**
 Home directory for this test process; the package is loaded after it is set,
 so every folder it computed lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-move-images-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  IMAGE_FILE_NAMES_MVM_MADE,
  IMAGES,
  moveImagesIntoTheCacheFolder,
  TEMPLATE_FILE_NAMES_MVM_BAKES,
} = mvm;

//endregion Disposable home

//region Fixtures

/**
 The registry entry every case takes its two file names from, read once with the
 absence the indexed lookup allows checked away.

 @returns the ubuntu entry

 @example
 ```ts
 const spec = ubuntu();
 spec.templateFileName; // 'template-ubuntu.qcow2'
 ```
 */
function ubuntu(): FixedImageSpec {
  /**
   The entry, absent only if the registry stopped holding it.
   */
  const spec = IMAGES.ubuntu;
  if ((spec === undefined) || (spec.osFamily === 'reactos'))
    throw new Error('the registry holds no ubuntu entry with a fixed image any more',);
  return spec;
}

/**
 A name the registry downloads, so the move reads it as mvm's own file.
 */
const DOWNLOADED_NAME = ubuntu().fileName;

/**
 A name mvm bakes, whose old copy a guest's disk may record.
 */
const BAKED_TEMPLATE_NAME = ubuntu().templateFileName;

/**
 A name mvm never writes, standing for a template a person built by hand.
 */
const A_PERSONS_TEMPLATE_NAME = 'mine-by-hand.qcow2';

/**
 The bytes of the downloaded file in every case, which a copy has to carry whole.
 */
const DOWNLOADED_CONTENT = 'the bytes of a cloud image, standing in for several gigabytes\n';

/**
 The bytes of the baked template in every case.
 */
const TEMPLATE_CONTENT = 'the bytes of a baked template\n';

/**
 One case's two folders and the disposal that removes them.

 @param prefix - name fragment inside the scratch root, so a leaked folder says which case it was

 @returns the data folder, the cache folder and the disposal

 @example
 ```ts
 await using fixture = await scratchFolders('move-downloaded-');
 ```
 */
async function scratchFolders(prefix: string,): Promise<{
  readonly cacheImagesFolder: string;
  readonly dataImagesFolder: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Disposable root of this case's folders.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    prefix,
  ),);
  return {
    cacheImagesFolder: join(
      root,
      'cache',
      'images',
    ),
    dataImagesFolder: join(
      root,
      'data',
      'images',
    ),
    async [Symbol.asyncDispose](): Promise<void> {
      // A case that made a folder unreadable restores it here, so the removal
      // below cannot depend on the case having remembered.
      for (const folder of [
        join(
          root,
          'data',
          'images',
        ),
        join(
          root,
          'cache',
        ),
      ]) {
        try {
          // oxlint-disable-next-line no-await-in-loop -- two folders, each restored before the removal below
          await chmod(
            folder,
            READABLE_AND_SEARCHABLE,
          );
        }
        catch (error) {
          // A case whose fixture never made that folder has nothing to restore.
          if (!(Error.isError(error,)))
            throw error;
        }
      }
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 The permission bits of a folder that may be listed and entered, which a case
 takes away to make a write fail.
 */
const READABLE_AND_SEARCHABLE = 0o700;

/**
 Names that stand in a folder, sorted; none when it is not there.

 @param folder - absolute path to list

 @returns the entry names

 @example
 ```ts
 const names = await namesIn('/a/folder');
 ```
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error) {
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 What a path holds when the link is followed: the bytes, or the reason it could
 not be read.

 @param path - absolute path to read

 @returns the file's bytes as text, or the message of the failure

 @example
 ```ts
 const read = await contentOf('~/.cache/mvm/images/template-ubuntu.qcow2');
 ```
 */
async function contentOf(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return `unreadable: ${error.message}`;
    throw error;
  }
}

/**
 Whether a name is a symbolic link, without following it.

 @param path - absolute path to look at

 @returns whether the name itself is a link

 @example
 ```ts
 const linked = await isSymlink('~/.local/share/mvm/images/template-ubuntu.qcow2');
 ```
 */
async function isSymlink(path: string,): Promise<boolean> {
  try {
    return (await lstat(path,)).isSymbolicLink();
  }
  catch (error) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Whether a name is a link to one path.

 @param link - path the link should stand at

 @param target - path the link should point at

 @returns whether it is such a link

 @example
 ```ts
 await isSymlinkTo({ link: '/a/old/template-ubuntu.qcow2', target: '/a/new/template-ubuntu.qcow2' });
 ```
 */
async function isSymlinkTo({
  link,
  target,
}: {
  readonly link: string;
  readonly target: string;
},): Promise<boolean> {
  if (!(await isSymlink(link,)))
    return false;
  return (await readlink(link,))
    === target;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the names mvm writes under an images folder',
      children: [
        it({
          name: 'holds every downloaded image and every baked template of the registry',
          fn: async () => {
            for (const spec of Object.values(IMAGES,)) {
              // The ReactOS image has no fixed file: its templates are named by build
              if (spec.osFamily === 'reactos')
                continue;
              expect(IMAGE_FILE_NAMES_MVM_MADE.has(spec.fileName,),).toBe(true,);
              expect(TEMPLATE_FILE_NAMES_MVM_BAKES.has(spec.templateFileName,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'holds the installers mvm downloads beside the images',
          fn: async () => {
            for (const name of [
              'virtio-win.iso',
              'winfsp.msi',
            ]) {
              expect(IMAGE_FILE_NAMES_MVM_MADE.has(name,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'holds no name a person would give a template of their own',
          fn: async () => {
            expect(IMAGE_FILE_NAMES_MVM_MADE.has(A_PERSONS_TEMPLATE_NAME,),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: moveImagesIntoTheCacheFolder.name,
      concurrency: 1,
      children: [
        //region A file mvm downloaded

        it({
          name: 'copies a downloaded image into the cache folder and removes the old copy',
          fn: async () => {
            await using fixture = await scratchFolders('move-downloaded-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.dataImagesFolder,
                DOWNLOADED_NAME,
              ),
              DOWNLOADED_CONTENT,
            );

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer.removedOldCopies,).toHaveLength(1,);
            expect(answer.linkedOldNames,).toHaveLength(0,);
            /**
             Path of the downloaded image's copy in the cache folder.
             */
            const downloadedCopy = join(
              fixture.cacheImagesFolder,
              DOWNLOADED_NAME,
            );
            expect(await contentOf(downloadedCopy,),).toBe(DOWNLOADED_CONTENT,);
            expect(await namesIn(fixture.dataImagesFolder,),).toEqual([],);
          },
        },),
        it({
          name: 'leaves a file already in the cache folder untouched and removes the old copy',
          fn: async () => {
            await using fixture = await scratchFolders('move-downloaded-already-there-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            await mkdir(
              fixture.cacheImagesFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.dataImagesFolder,
                DOWNLOADED_NAME,
              ),
              DOWNLOADED_CONTENT,
            );
            await writeFile(
              join(
                fixture.cacheImagesFolder,
                DOWNLOADED_NAME,
              ),
              'the bytes mvm already had in the cache\n',
            );

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer.removedOldCopies,).toHaveLength(1,);
            /**
             Path of the downloaded image's copy in the cache folder.
             */
            const downloadedCopy = join(
              fixture.cacheImagesFolder,
              DOWNLOADED_NAME,
            );
            expect(await contentOf(downloadedCopy,),).toBe('the bytes mvm already had in the cache\n',);
            expect(await namesIn(fixture.dataImagesFolder,),).toEqual([],);
          },
        },),

        //endregion A file mvm downloaded

        //region A template mvm baked

        it({
          name: 'copies a baked template and leaves its old name as a link to the copy',
          fn: async () => {
            await using fixture = await scratchFolders('move-template-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            /**
             Path the old copy had, which a guest's disk records.
             */
            const oldPath = join(
              fixture.dataImagesFolder,
              BAKED_TEMPLATE_NAME,
            );
            await writeFile(
              oldPath,
              TEMPLATE_CONTENT,
            );

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer.linkedOldNames,).toHaveLength(1,);
            expect(answer.removedOldCopies,).toHaveLength(0,);
            /**
             What the old name holds once the link is followed, which is what a
             guest opening that path reads.
             */
            const throughTheLink = await contentOf(oldPath,);
            expect(throughTheLink,).toBe(TEMPLATE_CONTENT,);
            /**
             Path of the baked template's copy in the cache folder.
             */
            const templateCopy = join(
              fixture.cacheImagesFolder,
              BAKED_TEMPLATE_NAME,
            );
            expect(await contentOf(templateCopy,),).toBe(TEMPLATE_CONTENT,);
            expect(await isSymlinkTo({
              link: oldPath,
              target: join(
                fixture.cacheImagesFolder,
                BAKED_TEMPLATE_NAME,
              ),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'keeps the whole old file when the old name cannot become a link',
          fn: async () => {
            await using fixture = await scratchFolders('move-template-link-refused-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            /**
             Path the old copy has.
             */
            const oldPath = join(
              fixture.dataImagesFolder,
              BAKED_TEMPLATE_NAME,
            );
            await writeFile(
              oldPath,
              TEMPLATE_CONTENT,
            );
            // A folder this process may read but not write: the copy into the
            // cache can be made, and the link inside this folder cannot.
            await chmod(
              fixture.dataImagesFolder,
              0o500,
            );

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer.keptOldCopies,).toHaveLength(1,);
            expect(answer.linkedOldNames,).toHaveLength(0,);
            /**
             The one old copy the pass kept, absent only if it kept none.
             */
            const [kept,] = answer.keptOldCopies;
            if (kept === undefined)
              throw new Error('the pass reported keeping no old copy',);
            expect(kept.oldCopy,).toBe(oldPath,);
            expect(kept.reason,).not.toBe('',);
            expect(await contentOf(oldPath,),).toBe(TEMPLATE_CONTENT,);
            /**
             Path of the baked template's copy in the cache folder.
             */
            const templateCopy = join(
              fixture.cacheImagesFolder,
              BAKED_TEMPLATE_NAME,
            );
            expect(await contentOf(templateCopy,),).toBe(TEMPLATE_CONTENT,);
          },
        },),

        //endregion A template mvm baked

        //region What stays

        it({
          name: 'leaves a template a person made where it is, and copies nothing for it',
          fn: async () => {
            await using fixture = await scratchFolders('move-a-persons-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            /**
             Path of the person's template.
             */
            const personsPath = join(
              fixture.dataImagesFolder,
              A_PERSONS_TEMPLATE_NAME,
            );
            await writeFile(
              personsPath,
              'a template only a person can make again\n',
            );
            await writeFile(
              join(
                fixture.dataImagesFolder,
                DOWNLOADED_NAME,
              ),
              DOWNLOADED_CONTENT,
            );

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer.leftBecauseAPersonMadeThem,).toEqual([personsPath,],);
            expect(await contentOf(personsPath,),).toBe('a template only a person can make again\n',);
            expect(await namesIn(fixture.cacheImagesFolder,),).toEqual([DOWNLOADED_NAME,],);
          },
        },),
        it({
          name: 'answers with an empty outcome when the data folder is not there',
          fn: async () => {
            await using fixture = await scratchFolders('move-nothing-to-move-',);

            const answer = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(answer,).toEqual({
              keptOldCopies: [],
              leftBecauseAPersonMadeThem: [],
              linkedOldNames: [],
              removedOldCopies: [],
            },);
            expect(await namesIn(fixture.cacheImagesFolder,),).toEqual([],);
          },
        },),
        it({
          name: 'moves nothing on a second pass, and leaves the link where it is',
          fn: async () => {
            await using fixture = await scratchFolders('move-twice-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.dataImagesFolder,
                DOWNLOADED_NAME,
              ),
              DOWNLOADED_CONTENT,
            );
            await writeFile(
              join(
                fixture.dataImagesFolder,
                BAKED_TEMPLATE_NAME,
              ),
              TEMPLATE_CONTENT,
            );
            await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            const again = await moveImagesIntoTheCacheFolder({
              cacheImagesFolder: fixture.cacheImagesFolder,
              dataImagesFolder: fixture.dataImagesFolder,
            },);

            expect(again.removedOldCopies,).toHaveLength(0,);
            expect(again.linkedOldNames,).toHaveLength(0,);
            expect(again.keptOldCopies,).toHaveLength(0,);
            expect(await namesIn(fixture.dataImagesFolder,),).toEqual([BAKED_TEMPLATE_NAME,],);
            /**
             Path of the template in the data folder, which a guest's disk records.
             */
            const oldTemplateCopy = join(
              fixture.dataImagesFolder,
              BAKED_TEMPLATE_NAME,
            );
            expect(await contentOf(oldTemplateCopy,),).toBe(TEMPLATE_CONTENT,);
          },
        },),

        //endregion What stays

        //region When the copy cannot be made

        it({
          name: 'fails with both paths named and leaves the old file whole',
          fn: async () => {
            await using fixture = await scratchFolders('move-copy-refused-',);
            await mkdir(
              fixture.dataImagesFolder,
              { recursive: true, },
            );
            /**
             Path of the file that cannot be copied.
             */
            const oldPath = join(
              fixture.dataImagesFolder,
              DOWNLOADED_NAME,
            );
            await writeFile(
              oldPath,
              DOWNLOADED_CONTENT,
            );
            /**
             The folder the cache images folder would stand in, whose permission
             denies making it.
             */
            const cacheParent = join(
              fixture.cacheImagesFolder,
              '..',
            );
            await mkdir(
              cacheParent,
              { recursive: true, },
            );
            // The write into this folder is refused, so the images folder cannot
            // even be made, which is what a copy with no space looks like from
            // here.
            await chmod(
              cacheParent,
              0o500,
            );

            /**
             What the pass threw; set when it did.
             */
            let caught: unknown;
            try {
              await moveImagesIntoTheCacheFolder({
                cacheImagesFolder: fixture.cacheImagesFolder,
                dataImagesFolder: fixture.dataImagesFolder,
              },);
            }
            catch (error) {
              caught = error;
            }
            await chmod(
              cacheParent,
              READABLE_AND_SEARCHABLE,
            );

            expect(caught,).toBeInstanceOf(Error,);
            if (!(Error.isError(caught,)))
              throw new Error('the pass threw something that is not an Error',);
            const { message, } = caught;
            expect(message,).toContain(oldPath,);
            expect(message,).toContain(fixture.cacheImagesFolder,);
            expect(message,).toContain('The old file is still there and whole',);
            expect(await contentOf(oldPath,),).toBe(DOWNLOADED_CONTENT,);
          },
        },),

        //endregion When the copy cannot be made
      ],
    },),
  ],
},);
