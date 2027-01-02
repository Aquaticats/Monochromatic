/**
 Tests that a large store of Pants goes, and that a small one and one in use stay.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  open,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { throwAwayLargePantsStore, } from '../dist/final/node/testing.mjs';

/**
 Content of each database the fixture writes.
 */
const CONTENT = 'what one part of the store holds';

/**
 Makes a store with one part in two of its databases.

 @param root - throwaway folder

 @returns path of the store, path of one of its files, and the size of both together
 */
async function makeStore(root: string,): Promise<{ readonly bytes: number; readonly file: string; readonly store: string; }> {
  const store = join(root, 'lmdb_store',);
  const files = ['files', 'directories',].map(function fileOf(name,) {
    return join(store, name, 'a', 'data.mdb',);
  },);
  await Promise.all(files.map(async function makeFile(file,): Promise<void> {
    await mkdir(join(file, '..',), { recursive: true, },);
    await writeFile(file, CONTENT,);
  },),);
  return {
    bytes: CONTENT.length * files.length,
    file: files[0] ?? '',
    store,
  };
}

await describe({
  name: throwAwayLargePantsStore.name,
  children: [
    it({
      name: 'keeps a store that is not past the limit',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-store-small-', },);
        const { bytes, store, } = await makeStore(folder.path,);
        const line = await throwAwayLargePantsStore({ store, largeBytes: bytes, },);
        expect(existsSync(store,),).toBe(true,);
        expect(line,).toContain('kept, it holds',);
      },
    },),
    it({
      name: 'throws a store past the limit away and leaves nothing beside it',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-store-large-', },);
        const { bytes, store, } = await makeStore(folder.path,);
        const line = await throwAwayLargePantsStore({ store, largeBytes: bytes - 1, },);
        expect(existsSync(store,),).toBe(false,);
        expect(existsSync(`${store}.thrown-away-by-the-daily-update`,),).toBe(false,);
        expect(line,).toContain('thrown away',);
      },
    },),
    it({
      name: 'keeps a large store while a process has one of its files open, and takes it afterwards',
      skip: process.platform === 'linux' ? false : 'only Linux shows which files a process has open',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-store-open-', },);
        const { bytes, file, store, } = await makeStore(folder.path,);
        const handle = await open(file, 'r',);
        const whileOpen = await throwAwayLargePantsStore({ store, largeBytes: bytes - 1, },);
        const stood = existsSync(store,);
        await handle.close();
        await throwAwayLargePantsStore({ store, largeBytes: bytes - 1, },);
        expect(stood,).toBe(true,);
        expect(whileOpen,).toContain('a running process uses it',);
        expect(existsSync(store,),).toBe(false,);
      },
    },),
    it({
      name: 'keeps a large store on a machine that does not show open files',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-store-no-procfs-', },);
        const { bytes, store, } = await makeStore(folder.path,);
        await throwAwayLargePantsStore({ store, largeBytes: bytes - 1, procRoot: join(folder.path, 'no-procfs',), },);
        expect(existsSync(store,),).toBe(true,);
      },
    },),
    it({
      name: 'removes what an interrupted update left, and says nothing is wrong when there is no store',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-store-interrupted-', },);
        const store = join(folder.path, 'lmdb_store',);
        const left = `${store}.thrown-away-by-the-daily-update`;
        await mkdir(left,);
        await writeFile(join(left, 'rest',), CONTENT,);
        const line = await throwAwayLargePantsStore({ store, },);
        expect(existsSync(left,),).toBe(false,);
        expect(line,).toContain('kept, it holds 0.0 GiB',);
      },
    },),
  ],
},);
