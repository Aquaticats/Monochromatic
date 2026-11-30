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

import {
  flatpakFilesystemGrants,
  flatpakGrantReaches,
  IMAGE_FILE_NAMES_MVM_MADE,
  IMAGES,
  moveImagesIntoTheCacheFolder,
  sayWhenTheFlatpakCannotSeeTheImages,
  TEMPLATE_FILE_NAMES_MVM_BAKES,
  userCacheHome,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 A name the registry downloads, so the move reads it as mvm's own file.
 */
const DOWNLOADED_NAME = IMAGES['ubuntu'].fileName;

/**
 A name mvm bakes, whose old copy a guest's disk may record.
 */
const BAKED_TEMPLATE_NAME = IMAGES['ubuntu'].templateFileName;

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
 const read = await contentOf('/a/home/.cache/mvm/images/template-ubuntu.qcow2');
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
 const linked = await isSymlink('/a/home/.local/share/mvm/images/template-ubuntu.qcow2');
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
              'mise.exe',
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
            expect(await contentOf(join(
              fixture.cacheImagesFolder,
              DOWNLOADED_NAME,
            ),),).toBe(DOWNLOADED_CONTENT,);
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
            expect(await contentOf(join(
              fixture.cacheImagesFolder,
              DOWNLOADED_NAME,
            ),),).toBe('the bytes mvm already had in the cache\n',);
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
            expect(await contentOf(join(
              fixture.cacheImagesFolder,
              BAKED_TEMPLATE_NAME,
            ),),).toBe(TEMPLATE_CONTENT,);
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
            expect(answer.keptOldCopies[0].oldCopy,).toBe(oldPath,);
            expect(answer.keptOldCopies[0].reason,).not.toBe('',);
            expect(await contentOf(oldPath,),).toBe(TEMPLATE_CONTENT,);
            expect(await contentOf(join(
              fixture.cacheImagesFolder,
              BAKED_TEMPLATE_NAME,
            ),),).toBe(TEMPLATE_CONTENT,);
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
            expect(await contentOf(join(
              fixture.dataImagesFolder,
              BAKED_TEMPLATE_NAME,
            ),),).toBe(TEMPLATE_CONTENT,);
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
            const message = (caught as Error).message;
            expect(message,).toContain(oldPath,);
            expect(message,).toContain(fixture.cacheImagesFolder,);
            expect(message,).toContain('The old file is still there and whole',);
            expect(await contentOf(oldPath,),).toBe(DOWNLOADED_CONTENT,);
          },
        },),

        //endregion When the copy cannot be made
      ],
    },),

    describe({
      name: flatpakFilesystemGrants.name,
      children: [
        it({
          name: 'reads the filesystems key of the printed metadata',
          fn: async () => {
            expect(flatpakFilesystemGrants({
              printed: [
                '[Application]',
                'name=org.virt_manager.virt-manager',
                '[Context]',
                'sockets=session-bus;',
                'filesystems=home;/mnt/disks;',
              ].join('\n',),
            },),).toEqual(['home', '/mnt/disks',],);
          },
        },),
        it({
          name: 'drops the access suffix each grant may carry',
          fn: async () => {
            expect(flatpakFilesystemGrants({
              printed: '[Context]\nfilesystems=/mnt/disks:ro;~/.cache/mvm:create;',
            },),).toEqual(['/mnt/disks', '~/.cache/mvm',],);
          },
        },),
        it({
          name: 'answers with nothing when the metadata names no filesystem',
          fn: async () => {
            expect(flatpakFilesystemGrants({ printed: '[Context]\nsockets=x11;', },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: flatpakGrantReaches.name,
      children: [
        it({
          name: 'holds the folder when the whole home directory was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'home',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'holds the folder when a path above it was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: '~/.cache/mvm',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not hold a folder whose name only starts the same',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: '~/.cache/mvmmaker',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reads a grant ending in a separator as the same folder',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: '/a/home/somebody/.cache/mvm/',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'does not hold the folder when only the sandbox own cache was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'xdg-cache',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does not hold the folder when only the host libraries were granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'host-os',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'holds every path of the host when the whole host was granted',
          fn: async () => {
            expect(flatpakGrantReaches({
              grant: 'host',
              home: '/a/home/somebody',
              path: '/a/home/somebody/.cache/mvm/images',
            },),).toBe(true,);
          },
        },),
      ],
    },),

    describe({
      name: sayWhenTheFlatpakCannotSeeTheImages.name,
      children: [
        it({
          name: 'says nothing when a grant holds the images folder',
          fn: async () => {
            expect(await sayWhenTheFlatpakCannotSeeTheImages({
              home: '/a/home/somebody',
              imagesFolder: '/a/home/somebody/.cache/mvm/images',
              readPermissions: async function granted() {
                return '[Context]\nfilesystems=~/.cache/mvm;';
              },
            },),).toEqual([],);
          },
        },),
        it({
          name: 'names the folder and the command that grants it when no grant holds it',
          fn: async () => {
            /**
             What it said.
             */
            const said = await sayWhenTheFlatpakCannotSeeTheImages({
              home: '/a/home/somebody',
              imagesFolder: '/a/home/somebody/.cache/mvm/images',
              readPermissions: async function granted() {
                return '[Context]\nfilesystems=xdg-cache;';
              },
            },);
            expect(said,).toHaveLength(1,);
            expect(said[0],).toContain('/a/home/somebody/.cache/mvm/images',);
            expect(said[0],).toContain(
              'flatpak override --user --filesystem=/a/home/somebody/.cache/mvm/images org.virt_manager.virt-manager',
            );
            expect(said[0],).toContain('`--filesystem=xdg-cache` does not do this',);
          },
        },),
        it({
          name: 'says nothing when the permissions could not be read',
          fn: async () => {
            expect(await sayWhenTheFlatpakCannotSeeTheImages({
              home: '/a/home/somebody',
              imagesFolder: '/a/home/somebody/.cache/mvm/images',
              readPermissions: async function refused() {
                throw new Error('flatpak is not installed',);
              },
            },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: userCacheHome.name,
      children: [
        it({
          name: 'builds the images folder of a cache home the caller names',
          fn: async () => {
            expect(join(
              userCacheHome({
                home: '/a/home/somebody',
                xdgCacheHome: '',
              },),
              'mvm',
              'images',
            ),).toBe('/a/home/somebody/.cache/mvm/images',);
          },
        },),
      ],
    },),
  ],
},);
