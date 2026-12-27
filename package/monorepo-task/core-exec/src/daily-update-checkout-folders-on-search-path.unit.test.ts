/**
 Tests for the search path the daily update gives its steps: the checkout's own folders come first in the order the
 repository declaration named them, a folder the checkout does not hold is left out, and everything the process inherited
 stays behind them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { mkdir, mkdtempDisposable, writeFile, } from 'node:fs/promises';
import { delimiter, join, } from 'node:path';

import {
  CHECKOUT_FOLDERS_ON_SEARCH_PATH,
  searchPathWithCheckoutFolders,
} from '../dist/final/node/testing.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: searchPathWithCheckoutFolders.name,
      children: [
        it({
          name: 'puts every folder the checkout holds before the inherited path, in the declared order',
          fn: async () => {
            await using temporary = await mkdtempDisposable(join(scratchRoot(), 'daily-update-checkout-path-',),);
            await Promise.all(CHECKOUT_FOLDERS_ON_SEARCH_PATH.map(async function makeFolder(folder,) {
              await mkdir(join(temporary.path, folder,), { recursive: true, },);
            },),);
            const inherited = ['/usr/bin', '/bin',].join(delimiter,);
            const result = await searchPathWithCheckoutFolders({
              checkout: temporary.path,
              searchPath: inherited,
            },);
            expect(result.split(delimiter,),).toEqual([
              ...CHECKOUT_FOLDERS_ON_SEARCH_PATH.map(folder => join(temporary.path, folder,),),
              '/usr/bin',
              '/bin',
            ],);
          },
        },),
        it({
          name: 'leaves out each folder the checkout does not hold',
          fn: async () => {
            await using temporary = await mkdtempDisposable(join(scratchRoot(), 'daily-update-checkout-path-missing-',),);
            /**
             The two folders the fixture checkout holds, one from the declaration's start and one from its end.
             */
            const present = [
              CHECKOUT_FOLDERS_ON_SEARCH_PATH[0] ?? '',
              CHECKOUT_FOLDERS_ON_SEARCH_PATH.at(-1,) ?? '',
            ];
            await Promise.all(present.map(async function makeFolder(folder,) {
              await mkdir(join(temporary.path, folder,), { recursive: true, },);
            },),);
            const result = await searchPathWithCheckoutFolders({
              checkout: temporary.path,
              searchPath: '/usr/bin',
            },);
            expect(result.split(delimiter,),).toEqual([
              ...present.map(folder => join(temporary.path, folder,),),
              '/usr/bin',
            ],);
          },
        },),
        it({
          name: 'keeps one inherited folder once and moves a checkout folder the inherited path held to the front',
          fn: async () => {
            await using temporary = await mkdtempDisposable(join(scratchRoot(), 'daily-update-checkout-path-duplicate-',),);
            /**
             The checkout folder the inherited path already holds.
             */
            const present = join(temporary.path, CHECKOUT_FOLDERS_ON_SEARCH_PATH.at(-1,) ?? '',);
            await mkdir(present, { recursive: true, },);
            const result = await searchPathWithCheckoutFolders({
              checkout: temporary.path,
              searchPath: ['/usr/bin', present, '/bin', '/usr/bin',].join(delimiter,),
            },);
            expect(result.split(delimiter,),).toEqual([
              present,
              '/usr/bin',
              '/bin',
            ],);
          },
        },),
        it({
          name: 'leaves a file where a folder belongs off the path and adds nothing else',
          fn: async () => {
            await using temporary = await mkdtempDisposable(join(scratchRoot(), 'daily-update-checkout-path-file-',),);
            /**
             The declared folder whose name the fixture puts a file at.
             */
            const notAFolder = CHECKOUT_FOLDERS_ON_SEARCH_PATH[0] ?? '';
            await mkdir(join(temporary.path, notAFolder, '..',), { recursive: true, },);
            await writeFile(join(temporary.path, notAFolder,), 'not a folder\n',);
            const result = await searchPathWithCheckoutFolders({
              checkout: temporary.path,
              searchPath: '/usr/bin:/bin',
            },);
            expect(result,).toBe('/usr/bin:/bin',);
          },
        },),
        it({
          name: 'returns the inherited path alone when there is no checkout and no inherited path',
          fn: async () => {
            await using temporary = await mkdtempDisposable(join(scratchRoot(), 'daily-update-checkout-path-empty-',),);
            expect(await searchPathWithCheckoutFolders({
              checkout: temporary.path,
            },),).toBe('',);
            expect(await searchPathWithCheckoutFolders({
              checkout: temporary.path,
              searchPath: '',
            },),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
