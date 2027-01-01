/**
 How fast the search path of a checkout is built: about as fast as reading the list once and looking at each folder
 once, which is what it has to do.

 @module
 */

import {
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { expectWithinTimesOfControl, } from '@monochromatic-dev/test-harness-core/ts/time-against-control-with-report.ts';

import {
  CHECKOUT_FOLDER_LIST_RELATIVE_PATH,
  searchPathWithCheckoutFolders,
} from './index.ts';

/**
 Folders of the test's checkout, about as many as the list of this repository names.
 */
const FOLDERS = 100;

/**
 Times each side does its work in one turn, so that a turn is long enough to be timed.
 */
const ROUNDS_IN_A_TURN = 20;

/**
 Most times as long as the control the building may take.

 Measured on 2026-12-27, fastest of five turns: 1.11 and 1.19 times, and 2.88 times with a list that is read again for
 each folder.
 */
const MOST_TIMES = 2;

/**
 Does one piece of work several times, one after the other.

 @param work - the piece of work

 @returns milliseconds it took
 */
async function timed(work: () => Promise<void>,): Promise<number> {
  /**
   When the turn began.
   */
  const began = performance.now();
  for (let round = 0; round < ROUNDS_IN_A_TURN; round += 1)
    // The rounds are timed as one stretch, so they must not run beside each other.
    // oxlint-disable-next-line no-await-in-loop
    await work();
  return performance.now() - began;
}

await describe({
  name: 'how fast the search path of a checkout is built',
  children: [
    it({
      name: 'takes about as long as reading the list once and looking at each folder once',
      fn: async () => {
        await using checkout = await usingTempDirectory({ prefix: 'how-fast-the-search-path-', },);
        /**
         Lines of the list.
         */
        const lines = Array.from(
          { length: FOLDERS, },
          (_unused, index,) => `package/folder-${String(index,)}/node_modules/.bin`,
        );
        /**
         Path of the list.
         */
        const list = join(
          checkout.path,
          CHECKOUT_FOLDER_LIST_RELATIVE_PATH,
        );
        await Promise.all([
          join(
            list,
            '..',
          ),
          ...lines.map(line => join(
            checkout.path,
            line,
          )),
        ].map(async function makeFolder(folder,) {
          await mkdir(
            folder,
            { recursive: true, },
          );
        },),);
        await writeFile(
          list,
          `${lines.join('\n',)}\n`,
        );
        await expectWithinTimesOfControl({
          what: 'the search path of a checkout',
          mostTimes: MOST_TIMES,
          subject: async function buildIt(): Promise<number> {
            return await timed(async function buildOnce() {
              expect(await searchPathWithCheckoutFolders({
                checkout: checkout.path,
                searchPath: '/usr/bin',
              },),).toContain(checkout.path,);
            },);
          },
          control: async function readAndLook(): Promise<number> {
            return await timed(async function readAndLookOnce() {
              /**
               The list, read without the package.
               */
              const text = await readFile(
                list,
                'utf8',
              );
              await Promise.all(text.trimEnd().split('\n',).map(async function look(line,) {
                await stat(join(
                  checkout.path,
                  line,
                ),);
              },),);
            },);
          },
        },);
      },
      timeout: 120_000,
    },),
  ],
},);
