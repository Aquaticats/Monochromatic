/**
 The `PATH` a start reads for a session's own processes: the checkout's folders from the list `chromapm install` writes,
 then the inherited path.

 The fixture is a disposable checkout of its own under the test harness's scratch root, with the list and the folders a
 checkout holds written by the test, so no checkout of this machine is read and no external program runs.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { environmentSessionPathOfAStart, } from '../dist/final/node/index.mjs';

/**
 A disposable checkout of this test, removed when the test ends.
 */
type ACheckout = {
  /**
   The checkout's folder.
   */
  readonly folder: string;

  /**
   Removes the checkout and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a disposable checkout holding the folders the test names and the folder list it gives.

 @param folders - checkout-relative folders to create

 @param listLines - checkout-relative folder lines of the list

 @returns the checkout and how to remove it

 @example
 ```ts
 await using checkout = await makeACheckout(['.cache/chromapm-bin',], ['.cache/chromapm-bin',]);
 ```
 */
async function makeACheckout(
  folders: readonly string[],
  listLines: readonly string[],
): Promise<ACheckout> {
  /**
   The checkout's folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'session-path-of-a-start-',),);
  await Promise.all(folders.map(async function makeFolder(folderRelative,) {
    await mkdir(join(folder, folderRelative,), { recursive: true, },);
  },),);
  await mkdir(join(folder, '.chromapm',), { recursive: true, },);
  await writeFile(
    join(folder, '.chromapm', 'environment.list',),
    listLines.map(line => `${line}\n`,).join('',),
  );
  return {
    folder,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: environmentSessionPathOfAStart.name,
  children: [
    it({
      name: 'puts every checkout folder that is there before the inherited path, in the list order',
      fn: async () => {
        /**
         The checkout-relative folders the fixture holds.
         */
        const present = [
          '.cache/search-shadow-bin',
          '.cache/chromapm-bin',
          'node_modules/.bin',
          'package/a/b/node_modules/.bin',
          'package/z/y/node_modules/.bin',
        ];
        await using checkout = await makeACheckout(present, present,);
        /**
         The search path the process inherited.
         */
        const inherited = ['/usr/bin', '/bin',].join(delimiter,);

        const sessionPath = await environmentSessionPathOfAStart({
          checkoutFolder: checkout.folder,
          searchPath: inherited,
        },);

        expect(sessionPath.split(delimiter,),).toEqual([
          join(checkout.folder, '.cache', 'search-shadow-bin',),
          join(checkout.folder, '.cache', 'chromapm-bin',),
          join(checkout.folder, 'node_modules', '.bin',),
          join(checkout.folder, 'package', 'a', 'b', 'node_modules', '.bin',),
          join(checkout.folder, 'package', 'z', 'y', 'node_modules', '.bin',),
          '/usr/bin',
          '/bin',
        ],);
      },
    },),
    it({
      name: 'leaves out each folder the checkout does not hold and keeps an inherited entry once',
      fn: async () => {
        await using checkout = await makeACheckout(
          ['.cache/chromapm-bin',],
          ['missing', '.cache/chromapm-bin',],
        );
        /**
         The search path the process inherited.
         */
        const inherited = ['/usr/bin', '/bin', '/usr/bin',].join(delimiter,);

        const sessionPath = await environmentSessionPathOfAStart({
          checkoutFolder: checkout.folder,
          searchPath: inherited,
        },);

        expect(sessionPath.split(delimiter,),).toEqual([
          join(checkout.folder, '.cache', 'chromapm-bin',),
          '/usr/bin',
          '/bin',
        ],);
      },
    },),
  ],
},);
