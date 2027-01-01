/**
 Tests for the search path built from a checkout's folder list: the list's order comes first, a missing folder is left
 out, a repeated entry appears once, an entry that leaves the checkout or holds a colon is passed over, and a checkout
 without a list names the command that writes it.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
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

import {
  CHECKOUT_FOLDER_LIST_RELATIVE_PATH,
  CHECKOUT_FOLDERS_INSTALL_COMMAND,
  searchPathWithCheckoutFolders,
} from './index.ts';

/**
 A disposable base folder holding one checkout and, when a test needs one, a folder beside it.

 @returns the base, the checkout and the disposer
 */
async function makeACheckout(): Promise<{
  readonly base: string;
  readonly checkout: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Disposable folder holding the fixture checkout.
   */
  const temporary = await mkdtempDisposable(join(scratchRoot(), 'checkout-folders-on-search-path-',),);
  /**
   The checkout folder inside the disposable base.
   */
  const checkout = join(temporary.path, 'checkout',);
  await mkdir(checkout, { recursive: true, },);
  return {
    base: temporary.path,
    checkout,
    async [Symbol.asyncDispose]() {
      await temporary[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes the fixture checkout's folder list.

 @param checkout - absolute path of the checkout

 @param lines - folder lines of the list

 */
async function writeList({
  checkout,
  lines,
}: {
  readonly checkout: string;
  readonly lines: readonly string[];
},): Promise<void> {
  /**
   Path of the fixture list.
   */
  const file = join(checkout, CHECKOUT_FOLDER_LIST_RELATIVE_PATH,);
  await mkdir(join(checkout, '.chromapm',), { recursive: true, },);
  await writeFile(file, lines.map(line => `${line}\n`,).join('',),);
}

await describe({
  name: searchPathWithCheckoutFolders.name,
  children: [
    it({
      name: 'puts the checkout folders before the inherited path in the list order',
      fn: async () => {
        await using fixture = await makeACheckout();
        await Promise.all([
          mkdir(join(fixture.checkout, 'first',),),
          mkdir(join(fixture.checkout, 'second',),),
          mkdir(join(fixture.checkout, 'third',),),
        ],);
        await writeList({
          checkout: fixture.checkout,
          lines: ['first', 'second', 'third',],
        },);
        const result = await searchPathWithCheckoutFolders({
          checkout: fixture.checkout,
          searchPath: ['/usr/bin', '/bin',].join(delimiter,),
        },);
        expect(result.split(delimiter,),).toEqual([
          join(fixture.checkout, 'first',),
          join(fixture.checkout, 'second',),
          join(fixture.checkout, 'third',),
          '/usr/bin',
          '/bin',
        ],);
      },
    },),
    it({
      name: 'leaves out a folder the checkout does not hold',
      fn: async () => {
        await using fixture = await makeACheckout();
        await mkdir(join(fixture.checkout, 'present',),);
        await writeList({
          checkout: fixture.checkout,
          lines: ['present', 'missing',],
        },);
        const result = await searchPathWithCheckoutFolders({
          checkout: fixture.checkout,
          searchPath: '/usr/bin',
        },);
        expect(result.split(delimiter,),).toEqual([
          join(fixture.checkout, 'present',),
          '/usr/bin',
        ],);
      },
    },),
    it({
      name: 'puts a repeated entry on the path once and moves an inherited checkout folder to the front',
      fn: async () => {
        await using fixture = await makeACheckout();
        await Promise.all([
          mkdir(join(fixture.checkout, 'first',),),
          mkdir(join(fixture.checkout, 'second',),),
        ],);
        await writeList({
          checkout: fixture.checkout,
          lines: ['first', 'second', 'first',],
        },);
        const result = await searchPathWithCheckoutFolders({
          checkout: fixture.checkout,
          searchPath: [
            '/usr/bin',
            join(fixture.checkout, 'second',),
            '/bin',
            '/usr/bin',
          ].join(delimiter,),
        },);
        expect(result.split(delimiter,),).toEqual([
          join(fixture.checkout, 'first',),
          join(fixture.checkout, 'second',),
          '/usr/bin',
          '/bin',
        ],);
      },
    },),
    it({
      name: 'passes over an entry that leaves the checkout or holds a colon',
      fn: async () => {
        await using fixture = await makeACheckout();
        await Promise.all([
          mkdir(join(fixture.checkout, 'inside',),),
          mkdir(join(fixture.checkout, 'a:b',),),
          mkdir(join(fixture.base, 'outside',),),
        ],);
        await writeList({
          checkout: fixture.checkout,
          lines: ['../outside', '/usr/bin', 'a:b', 'inside',],
        },);
        const result = await searchPathWithCheckoutFolders({
          checkout: fixture.checkout,
          searchPath: '/bin',
        },);
        expect(result.split(delimiter,),).toEqual([
          join(fixture.checkout, 'inside',),
          '/bin',
        ],);
      },
    },),
    it({
      name: 'names the install command when the checkout has no folder list',
      fn: async () => {
        await using fixture = await makeACheckout();
        await mkdir(join(fixture.checkout, '.cache', 'chromapm-bin',), { recursive: true, },);
        /**
         What the call threw.
         */
        let caught: unknown;
        try {
          await searchPathWithCheckoutFolders({
            checkout: fixture.checkout,
            searchPath: '/usr/bin',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        const message = String(caught,);
        expect(message,).toContain('was not installed with a chromapm that writes it',);
        expect(message,).toContain(join(fixture.checkout, CHECKOUT_FOLDER_LIST_RELATIVE_PATH,),);
        expect(message,).toContain(CHECKOUT_FOLDERS_INSTALL_COMMAND,);
      },
    },),
  ],
},);
