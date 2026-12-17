import {
  mkdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  withEnvironmentVariables,
  withWorkingDirectory,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { scratchParent, } from '../dist/final/node/scratch-parent.mjs';

/**
 Builds a scratch fixture whose working directory has no `node_modules` ancestor
 and whose home and cache live inside the fixture.

 @param name - Fixture folder suffix.

 @returns The fixture paths and a disposer restoring the process state.

 @example
 ```ts
 await using fixture = await fixtureOf('empty-cache');
 ```
 */
async function fixtureOf({ name, }: { readonly name: string; },): Promise<{
  readonly home: string;
  readonly cache: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Fixture root under the harness scratch root, owned from creation so failed
   setup restores process state and removes the directory.
   */
  const directory = await usingTempDirectory({ prefix: `scratch-parent-${name}-`, },);
  /**
   Working directory of the check.
   */
  const work = join(directory.path, 'work',);
  /**
   Home directory of the check.
   */
  const home = join(directory.path, 'home',);
  /**
   Cache directory used by an absolute override.
   */
  const cache = join(directory.path, 'cache',);
  await using cleanup = new AsyncDisposableStack();
  cleanup.use(directory,);
  await mkdir(work,);
  await mkdir(home,);
  cleanup.use(withWorkingDirectory({ path: work, },),);
  cleanup.use(withEnvironmentVariables({
    changes: [
      {
        name: 'HOME',
        value: home,
      },
      { name: 'XDG_CACHE_HOME', },
    ],
  },),);
  /**
   Disposables restored by the returned fixture scope.
   */
  const owned = cleanup.move();
  return {
    home,
    cache,
    async [Symbol.asyncDispose](): Promise<void> {
      await owned.disposeAsync();
    },
  };
}

await describe({
  name: scratchParent.name,
  // One at a time: each case changes the process working directory and environment.
  concurrency: 1,
  children: [
    ...['', 'relative-cache',].map(function unusableCache(configured,) {
      return it({
        name: `falls back to the default cache directory when XDG_CACHE_HOME is "${configured}"`,
        fn: async () => {
          await using fixture = await fixtureOf({ name: `cache-${configured === '' ? 'empty' : 'relative'}-`, },);
          process.env.XDG_CACHE_HOME = configured;
          /**
           The resolved scratch parent.
           */
          const parent = await scratchParent();
          expect(parent.startsWith('/',),).toBe(true,);
          expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', 'wg-quicker',),);
          expect((await stat(parent,)).isDirectory(),).toBe(true,);
        },
      },);
    },),
    it({
      name: 'uses an absolute XDG_CACHE_HOME',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'cache-absolute-', },);
        process.env.XDG_CACHE_HOME = fixture.cache;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent();
        expect(parent,).toBe(join(fixture.cache, 'monochromatic-dev', 'wg-quicker',),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),
  ],
},);
