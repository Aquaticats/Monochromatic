/**
 Tests for `scratchParent`, which gives each tool a directory under the nearest
 project `node_modules/.monochromatic` or under the user cache directory
 outside a project.

 @module
 */

import {
  mkdir,
  realpath,
  stat,
  symlink,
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

import { scratchParent, } from '../dist/final/node/index.mjs';

/**
 Tool folder name every case asks for, so the path's last segment is checked
 independently of the fixture.
 */
const TOOL_NAME = 'scratch-parent-case-tool';

/**
 Creates a disposable fixture with its own home directory and restores the
 process working directory and environment when the scope exits.

 @param name - fixture folder suffix

 @returns fixture paths and an async disposer

 @example
 ```ts
 await using fixture = await fixtureOf({ name: 'inside-' });
 ```
 */
async function fixtureOf({ name, }: { readonly name: string; },): Promise<{
  readonly directory: string;
  readonly work: string;
  readonly home: string;
  readonly cache: string;
  readonly systemTemporary: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Disposables transferred to the returned fixture once setup succeeds.
   */
  await using cleanup = new AsyncDisposableStack();
  /**
   Fixture root under the harness scratch root, outside every checkout.
   */
  const directory = await usingTempDirectory({ prefix: `scratch-parent-${name}-`, },);
  cleanup.use(directory,);
  /**
   Scratch volume the fixture's home and cache live in.
   */
  const volume = join(directory.path, 'volume',);
  /**
   Working directory the case runs from, after it changes into it.
   */
  const work = join(volume, 'work',);
  /**
   Home directory the fixture gives the process.
   */
  const home = join(volume, 'home',);
  /**
   Cache directory used by an absolute override.
   */
  const cache = join(volume, 'cache',);
  /**
   Directory the process's system temporary directory is pointed at, outside the home directory.
   */
  const systemTemporary = join(directory.path, 'system-temporary',);
  await mkdir(work, { recursive: true, },);
  await mkdir(home, { recursive: true, },);
  await mkdir(systemTemporary, { recursive: true, },);
  cleanup.use(withWorkingDirectory({ path: work, },),);
  cleanup.use(withEnvironmentVariables({
    changes: [
      { name: 'HOME', value: home, },
      { name: 'XDG_CACHE_HOME', },
      { name: 'TMPDIR', value: systemTemporary, },
    ],
  },),);
  /**
   Disposables restored by the returned fixture scope.
   */
  const owned = cleanup.move();
  return {
    directory: directory.path,
    work,
    home,
    cache,
    systemTemporary,
    async [Symbol.asyncDispose](): Promise<void> {
      await owned.disposeAsync();
    },
  };
}

/**
 A tool name reserved for the project-placement cases, distinct from the
 cache-placement cases so a wrong branch cannot pass by name alone.
 */
const PROJECT_TOOL_NAME = 'scratch-parent-project-tool';

await describe({
  name: scratchParent.name,
  // One at a time: each case changes the process working directory and environment.
  concurrency: 1,
  children: [
    //region Project placement

    it({
      name: 'puts the scratch parent under the nearest ancestor node_modules when inside a project',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'inside-project-', },);
        /**
         Project root holding the node_modules directory.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        await mkdir(join(project, 'node_modules',), { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: PROJECT_TOOL_NAME, },);
        expect(parent,).toBe(join(project, 'node_modules', '.monochromatic', PROJECT_TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),

    it({
      name: 'follows a node_modules that is a symbolic link and keeps the link path it walked',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'linked-node-modules-', },);
        /**
         Project root holding the linked node_modules entry.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Real directory the node_modules link points at.
         */
        const store = join(fixture.directory, 'store',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        await mkdir(store, { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        await symlink(store, join(project, 'node_modules',), 'dir',);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: PROJECT_TOOL_NAME, },);
        expect(parent,).toBe(join(project, 'node_modules', '.monochromatic', PROJECT_TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
        // The directory was made through the link, not beside it.
        expect(await realpath(parent,),).toBe(join(store, '.monochromatic', PROJECT_TOOL_NAME,),);
      },
    },),

    //endregion Project placement

    //region User cache placement

    it({
      name: 'falls back to the home cache directory when the folder is outside any project',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'outside-project-', },);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),

    ...['', 'relative-cache',].map(function unusableCache(configured,) {
      return it({
        name: `falls back to the home cache directory when XDG_CACHE_HOME is "${configured}"`,
        fn: async () => {
          await using fixture = await fixtureOf({ name: `cache-${configured === '' ? 'empty' : 'relative'}-`, },);
          process.env.XDG_CACHE_HOME = configured;
          /**
           The resolved scratch parent.
           */
          const parent = await scratchParent({ name: TOOL_NAME, },);
          expect(parent.startsWith('/',),).toBe(true,);
          expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', TOOL_NAME,),);
          expect((await stat(parent,)).isDirectory(),).toBe(true,);
        },
      },);
    },),

    it({
      name: 'falls back to the home cache directory when the project lies inside the system temporary directory',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'inside-system-temporary-directory-', },);
        /**
         Project whose `node_modules` lies inside the fixture's system temporary directory.
         */
        const project = join(fixture.systemTemporary, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        await mkdir(join(project, 'node_modules',), { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', TOOL_NAME,),);
        expect(parent.startsWith(fixture.systemTemporary,),).toBe(false,);
      },
    },),

    it({
      name: 'uses an absolute XDG_CACHE_HOME when the folder is outside any project',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'cache-absolute-', },);
        process.env.XDG_CACHE_HOME = fixture.cache;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(join(fixture.cache, 'monochromatic-dev', TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),

    //endregion User cache placement
  ],
},);
