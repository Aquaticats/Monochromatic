import {
  mkdir,
  mkdtemp,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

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
  readonly directory: string;
  readonly work: string;
  readonly home: string;
  readonly cache: string;
  readonly previousCwd: string;
  readonly previousHome: string | undefined;
  readonly previousCache: string | undefined;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Fixture root under the harness scratch root.
   */
  const directory = await mkdtemp(join(scratchRoot(), `scratch-parent-${name}-`,),);
  /**
   Working directory of the check.
   */
  const work = join(directory, 'work',);
  /**
   Home directory of the check.
   */
  const home = join(directory, 'home',);
  /**
   Cache directory used by an absolute override.
   */
  const cache = join(directory, 'cache',);
  await mkdir(work,);
  await mkdir(home,);
  const previousCwd = process.cwd();
  const { HOME: previousHome, XDG_CACHE_HOME: previousCache, } = process.env;
  process.chdir(work,);
  process.env.HOME = home;
  return {
    directory,
    work,
    home,
    cache,
    previousCwd,
    previousHome,
    previousCache,
    async [Symbol.asyncDispose](): Promise<void> {
      process.chdir(previousCwd,);
      if (previousHome === undefined)
        delete process.env.HOME;
      else
        process.env.HOME = previousHome;
      if (previousCache === undefined)
        delete process.env.XDG_CACHE_HOME;
      else
        process.env.XDG_CACHE_HOME = previousCache;
      await rm(directory, { force: true, recursive: true, },);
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
