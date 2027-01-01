/**
 Runs a build of several steps without ever emptying its output folder.

 The steps write into a folder of their own beside the output folder. When all have succeeded, each file is renamed
 into the output folder and what the build did not make is removed. So every file that both the last build and this one
 make is there at every instant, a build that fails leaves the last one as it was, and two builds of one folder can run
 at once.
 A single Rolldown build needs none of this: the shared configurations already put their files in place this way.

 @module
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';

import {
  filesAndFoldersOf,
  moveFilesIntoPlace,
  nothingLeftAlone,
  removeFilesNotKept,
} from './move-files-into-place.ts';
import {
  removeStagingOfEndedBuilds,
  stagingDirectoryFor,
} from './staging-directory-of-one-build.ts';

export { moveFilesIntoPlace, } from './move-files-into-place.ts';

/**
 Thrown when the steps of a build succeeded and wrote no file where they were told to.
 Moving that in would have removed the whole output folder.
 */
export class NothingWasBuiltError extends Error {
  /**
   Names the folder the steps were given.

   @param folder - folder the steps were told to write into
   */
  public constructor(folder: string,) {
    super(`the build wrote no file into ${folder}, so the last build was left as it is`,);
    this.name = 'NothingWasBuiltError';
  }
}

/**
 Says that no file needs to wait for the others.

 @returns false
 */
function noneLast(): boolean {
  return false;
}

/**
 Make a folder for one build beside the output folder, removed when the scope that holds it ends.

 @param finalFolder - output folder

 @returns the folder made
 */
async function ownFolderBeside(finalFolder: string,): Promise<AsyncDisposable & { readonly folder: string; }> {
  /**
   Folder named after this process and a part of its own.
   */
  const folder = stagingDirectoryFor({ finalDirectory: finalFolder, },);
  await mkdir(
    folder,
    { recursive: true, },
  );
  return {
    folder,
    [Symbol.asyncDispose]: async function removeOwnFolder(): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Build into a folder beside the output folder, then move the result in.

 @param finalFolder - output folder, created when it is not there

 @param build - runs every step of the build, writing into the folder it is given

 @param movedLast - whether a file, named from the output folder, is moved only after the others are

 @param leftAlone - whether a file or folder of the output folder is not this build's, so stays when the build made
 no file by that name

 @throws NothingWasBuiltError when the steps wrote no file into that folder

 @throws Error what a step or a move threw

 @example
 ```ts
 await buildBesideAndMoveIn({
   finalFolder: 'dist',
   build: async (folder) => { await writeFile(join(folder, 'index.html'), '<p>'); },
   movedLast: (name) => name.endsWith('.html'),
 });
 ```
 */
export async function buildBesideAndMoveIn({
  finalFolder,
  build,
  movedLast = noneLast,
  leftAlone = nothingLeftAlone,
}: {
  readonly finalFolder: string;
  readonly build: (folder: string,) => Promise<void>;
  readonly movedLast?: (name: string,) => boolean;
  readonly leftAlone?: (name: string,) => boolean;
},): Promise<void> {
  /**
   Folder of this build's own, as relative as the output folder is named, gone when this function ends.
   */
  await using staging = await ownFolderBeside(finalFolder,);
  /**
   Where the steps write.
   */
  const { folder, } = staging;
  await removeStagingOfEndedBuilds({ finalDirectory: finalFolder, },);
  await build(folder,);
  /**
   What the steps made.
   */
  const { files, } = await filesAndFoldersOf({ folder, },);
  if (files.length === 0) throw new NothingWasBuiltError(folder,);
  await moveFilesIntoPlace({
    from: folder,
    into: finalFolder,
    names: files,
    movedLast,
  },);
  await removeFilesNotKept({
    folder: finalFolder,
    kept: new Set(files,),
    leftAlone,
  },);
}
