/**
 The guard that keeps an mvm test away from the account's real image, machine
 and cache folders.

 `IMAGES_DIR`, `VMS_DIR` and `CACHE_DIR` in `config.ts` are constants computed
 when the module loads, so a test that loads mvm before it sets its disposable
 `HOME` and `XDG_CACHE_HOME` computes the real account's folders. Every test that
 writes, moves or removes images, templates or machine folders calls
 {@link assertMvmFoldersInsideHome} after loading mvm and before its first case,
 so that mistake ends the test with a refusal instead of changing a real folder.

 @module
 */

import {
  relative,
  resolve,
  sep,
} from 'node:path';

//region Folders

/**
 The folders mvm computed when it loaded.
 */
export type MvmFolders = {
  /**
   Directory for every file mvm can make again.
   */
  readonly CACHE_DIR: string;
  /**
   Directory for downloaded images, installer files and baked templates.
   */
  readonly IMAGES_DIR: string;
  /**
   Directory holding one folder per local machine.
   */
  readonly VMS_DIR: string;
};

/**
 Whether a folder sits strictly inside a home directory.

 The comparison is lexical on resolved paths: a folder that does not exist yet
 is judged by the path mvm computed for it, and a sibling sharing the home's name
 prefix (`/homes/a` against `/home`) is outside.

 @param folder - computed folder path to judge

 @param home - disposable home directory that must contain it

 @returns true when the folder is inside the home

 @example
 ```ts
 folderIsInsideHome({ folder: '/fixture/home/cache/mvm/images', home: '/fixture/home' }); // true
 folderIsInsideHome({ folder: '/home/user/.cache/mvm/images', home: '/fixture/home' }); // false
 ```
 */
function folderIsInsideHome({
  folder,
  home,
}: {
  readonly folder: string;
  readonly home: string;
},): boolean {
  /**
   Path of the folder measured from the home directory.
   */
  const fromHome = relative(
    resolve(home,),
    resolve(folder,),
  );
  return (fromHome !== '')
    && (fromHome !== '..')
    && (!fromHome.startsWith(`..${sep}`,));
}

/**
 Refuses a test whose mvm folders are not inside its disposable home.

 A test loads mvm after setting `HOME` and `XDG_CACHE_HOME` to its disposable
 home, then asks this after the import and before its first case. The first
 folder outside the home throws a sentence naming that folder's role and path,
 so the test ends before any case writes, moves or removes anything.

 @param home - the test's own disposable home directory

 @param mvmFolders - the loaded mvm module, whose computed folders are checked

 @throws Error naming the first mvm folder outside the disposable home

 @example
 ```ts
 const mvm = await import('../dist/final/node/index.mjs');
 assertMvmFoldersInsideHome({ home, mvmFolders: mvm });
 ```
 */
export function assertMvmFoldersInsideHome({
  home,
  mvmFolders,
}: {
  readonly home: string;
  readonly mvmFolders: MvmFolders;
},): void {
  /**
   Each computed folder with the role its refusal names, in the order a test
   meets them.
   */
  const folders = [
    {
      folder: mvmFolders.IMAGES_DIR,
      role: 'images folder',
    },
    {
      folder: mvmFolders.VMS_DIR,
      role: 'machines folder',
    },
    {
      folder: mvmFolders.CACHE_DIR,
      role: 'cache folder',
    },
  ] as const;
  for (const {
    folder,
    role,
  } of folders) {
    if (!folderIsInsideHome({
      folder,
      home,
    },)) {
      throw new Error(
        `mvm's ${role} ${folder} is not inside this test's disposable home ${resolve(home,)}; set HOME and XDG_CACHE_HOME to that home before loading mvm`,
      );
    }
  }
}

//endregion Folders
