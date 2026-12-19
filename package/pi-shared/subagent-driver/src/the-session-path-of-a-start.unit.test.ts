/**
 The `PATH` a start reads for a session's own processes, through the environment launcher and without any task runner.

 The fixture is a disposable checkout of its own under the test harness's scratch root, with the launcher's committed declaration
 written by the test, so no checkout of this machine is read and no task runner is started.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  runCommandWithChildProcess,
  environmentSessionPathOfAStart,
} from '../dist/final/node/index.mjs';

/**
 A disposable checkout of this test, removed when the test ends.
 */
type ACheckout = {
  /**
   The checkout's folder.
   */
  readonly folder: string;

  /**
   The checkout-relative entry the launcher declaration puts first on `PATH`.
   */
  readonly firstPathEntry: string;

  /**
   Removes the checkout and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a disposable checkout with the launcher's committed repository declaration.

 @returns the checkout, its first declared `PATH` entry and how to remove it

 @example
 ```ts
 await using checkout = await makeACheckout();
 ```
 */
async function makeACheckout(): Promise<ACheckout> {
  /**
   The checkout's folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'session-path-of-a-start-',),);
  /**
   The declared entry, which the test places at the front of the expected `PATH`.
   */
  const relativeEntry = '.cache/test-bin';
  await mkdir(join(folder, '.git', 'objects',), { recursive: true, },);
  await mkdir(join(folder, '.git', 'refs',), { recursive: true, },);
  await writeFile(join(folder, '.git', 'HEAD',), 'ref: refs/heads/main\n', 'utf8',);
  await mkdir(join(folder, relativeEntry,), { recursive: true, },);
  /**
   The launcher's committed declaration inside this checkout.
   */
  const declarationFolder = join(
    folder,
    'package',
    'environment',
    'launcher',
  );
  await mkdir(declarationFolder, { recursive: true, },);
  await writeFile(
    join(declarationFolder, 'repository-declaration.json',),
    JSON.stringify({
      pathEntries: [relativeEntry,],
      variables: {},
    },),
    { encoding: 'utf8', mode: 0o644, },
  );
  return {
    folder,
    firstPathEntry: join(folder, relativeEntry,),
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: environmentSessionPathOfAStart.name,
  children: [
    it({
      name: 'reads the declared PATH from a disposable checkout without Mise, and node answers on it',
      fn: async () => {
        await using checkout = await makeACheckout();

        const sessionPath = await environmentSessionPathOfAStart({
          run: runCommandWithChildProcess,
          checkoutFolder: checkout.folder,
        },);

        expect(sessionPath.split(':',)[0],).toBe(checkout.firstPathEntry,);
        /**
         What node answered when started on that path.
         */
        const node = await runCommandWithChildProcess({
          command: 'node',
          words: ['--version',],
          folder: checkout.folder,
          environment: { PATH: sessionPath, },
        },);
        expect(node.status,).toBe(0,);
        expect(node.stdout.trim().startsWith('v',),).toBe(true,);
        expect(node.stdout.trim().includes('.',),).toBe(true,);
      },
    },),
  ],
},);
