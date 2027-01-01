/**
 Child process for `reactos-template-removal.unit.test.ts`: runs the removal of
 old ReactOS files with the builds its argument lists, newest first, and prints
 the images folder's files after as one line of JSON starting `FILES `. The
 images and machines folders are read from `XDG_CACHE_HOME` and `HOME`, which
 the test points at a throwaway folder, so it runs as its own process.

 @module
 */

import { readdir, } from 'node:fs/promises';

import {
  CACHE_DIR,
  IMAGES_DIR,
  REACTOS_IMAGE,
  removeOldReactosFiles,
  VMS_DIR,
} from '../dist/final/node/index.mjs';
import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

/**
 Disposable home this child was started with.
 */
const { HOME: home, } = process.env;
if (home === undefined)
  throw new Error('the ReactOS template removal fixture needs HOME set to its disposable home',);
assertMvmFoldersInsideHome({
  home,
  mvmFolders: {
    CACHE_DIR,
    IMAGES_DIR,
    VMS_DIR,
  },
});

/**
 The listed builds, newest first, as the test passes them.
 */
const ids = process.argv
  .slice(2,);

await removeOldReactosFiles({
  builds: ids.map(function buildOf(id,) {
    return {
      archiveName: `reactos-bootcd-${id}-x64-msvc-win-dbg.7z`,
      archiveUrl: 'http://127.0.0.1:9/',
      id,
    };
  },),
  spec: REACTOS_IMAGE,
},);
console.log(`FILES ${JSON.stringify((await readdir(IMAGES_DIR,)).toSorted(),)}`,);
