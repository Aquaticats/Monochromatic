/**
 A disposable home with files at chosen relative paths, for tests that read a start file of one shell.

 Every folder lies under the test harness's scratch root and is removed when the test ends, so no test meets the home folder of
 the person on this computer.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The mode of a folder only its owner may read and enter.
 */
const FOLDER_MODE = 0o700;

/**
 A disposable home folder and the files a test puts in it.
 */
export type DisposableHome = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a disposable home folder under the scratch root.

 @param prefix - what the folder holds, so a reader of the scratch root knows which test left it

 @returns the folder's path and its disposer

 @example
 ```ts
 await using home = await makeDisposableHome({ prefix: 'pi-shell-start-files-', },);
 ```
 */
export async function makeDisposableHome({ prefix, }: { readonly prefix: string },): Promise<DisposableHome> {
  /**
   The folder, under the scratch root the harness names rather than the system's temporary directory.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    prefix,
  ),);
  await chmod(
    path,
    FOLDER_MODE,
  );
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Writes one file into a disposable home, making the folders above it.

 @param home - the disposable home folder

 @param relativePath - the file's path relative to that home

 @param text - what the file holds

 @returns the file's whole path

 @example
 ```ts
 const file = await writeFileInHome({ home: home.path, relativePath: '.zshrc', text: 'export X_TOKEN=a-value\n', },);
 ```
 */
export async function writeFileInHome({
  home,
  relativePath,
  text,
}: {
  readonly home: string;
  readonly relativePath: string;
  readonly text: string;
},): Promise<string> {
  /**
   The file's whole path.
   */
  const path = join(
    home,
    relativePath,
  );
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    text,
  );
  return path;
}
