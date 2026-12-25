/**
 Controls for building compiled dev-tools programs in their base container and
 keeping older archives by age.

 Every builder and provider here is a stand-in: no machine, container or
 provider is reached.
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  COMPILED_PROGRAM_OLDER_KEEP_MS,
  buildOnRentedMachine,
  compiledProgramKey,
  ensureCompiledProgram,
  pruneOlderKeysOf,
  type CompiledProgramBuildProvider,
  type DevToolsCompiledProgramInput,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 One program input with recipe build lines.
 */
const PROGRAM: DevToolsCompiledProgramInput = {
  base: 'ubuntu-24.04',
  buildLines: ['echo build'],
  name: 'git',
  release: '2.56.1',
  sha256: 'aa',
  url: 'https://example/git.tar.xz',
};

/**
 Makes a stand-in provider that records calls and answers the scripted result.

 @param events - list every call appends its name to

 @param fail - whether the build step fails

 @returns the stand-in provider
 */
function standInProvider(
  events: string[],
  fail = false,
): CompiledProgramBuildProvider {
  return {
    async build({ program, },) {
      events.push(`build:${program.name}`,);
      if (fail)
        throw new Error('build failed in stand-in',);
    },
    async create({ baseImage, name, },) {
      events.push(`create:${baseImage}:${name}`,);
    },
    async destroy({ name, },) {
      events.push(`destroy:${name}`,);
    },
    async fetch({ program, },) {
      events.push(`fetch:${program.name}`,);
      return Buffer.from('stand-in archive',);
    },
    kind: 'beam-container',
    name: 'stand-in',
  };
}

//endregion Fixtures

await describe({
  name: 'compiled dev-tools program builds',
  concurrency: 1,
  children: [
    it({
      name: 'a failed build removes its environment and leaves no half archive',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-fail-',),);
        /**
         Destination the failed build must not write.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        /**
         Calls the stand-in recorded.
         */
        const events: string[] = [];
        let failed = false;
        try {
          await buildOnRentedMachine({
            baseDir,
            destinationPath,
            key: 'key',
            program: PROGRAM,
            providers: [standInProvider(events, true),],
          },);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
          failed = true;
        }
        expect(failed,).toBe(true,);
        expect(events.some(function destroyed(event,) {
          return event.startsWith('destroy:',);
        },),).toBe(true,);
        expect(events.some(function created(event,) {
          return event.startsWith('create:docker.io/library/ubuntu:24.04:',);
        },),).toBe(true,);
        let exists = true;
        try {
          await stat(destinationPath,);
        }
        catch {
          exists = false;
        }
        expect(exists,).toBe(false,);
        expect(await readdir(baseDir,),).toEqual([],);
      },
    },),
    it({
      name: 'a successful build destroys its environment and writes the archive',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-ok-',),);
        /**
         Destination the build writes.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        /**
         Calls the stand-in recorded.
         */
        const events: string[] = [];
        await buildOnRentedMachine({
          baseDir,
          destinationPath,
          key: 'key',
          program: {
            ...PROGRAM,
            base: 'cachyos-v4',
          },
          providers: [standInProvider(events,),],
        },);
        expect(await readFile(destinationPath, 'utf8',),).toBe('stand-in archive',);
        expect(events.some(function created(event,) {
          return event.startsWith('create:docker.io/cachyos/cachyos-v4:latest:',);
        },),).toBe(true,);
        expect(events.some(function destroyed(event,) {
          return event.startsWith('destroy:',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'a second bake uses the archive that stands and asks the builder once',
      fn: async () => {
        /**
         Cache folder of this case.
         */
        const cacheDir = await mkdtemp(join(scratchRoot(), 'compiled-cache-hit-',),);
        let builds = 0;
        /**
         Stand-in builder that counts calls.
         */
        const builder = async function build({ destinationPath, }: { readonly destinationPath: string; },): Promise<void> {
          builds += 1;
          await writeFile(destinationPath, 'stand-in archive',);
        };
        await ensureCompiledProgram({
          builder,
          cacheDir,
          program: PROGRAM,
        },);
        await ensureCompiledProgram({
          builder,
          cacheDir,
          program: PROGRAM,
        },);
        expect(builds,).toBe(1,);
      },
    },),
    it({
      name: 'the key changes with base, release and build steps',
      fn: async () => {
        /**
         Key of the unchanged input.
         */
        const original = compiledProgramKey(PROGRAM,);
        expect(compiledProgramKey({ ...PROGRAM, base: 'cachyos-v4', },),).not.toBe(original,);
        expect(compiledProgramKey({ ...PROGRAM, release: '9.9.9', },),).not.toBe(original,);
        expect(compiledProgramKey({ ...PROGRAM, buildLines: ['echo other'], },),).not.toBe(original,);
      },
    },),
    it({
      name: 'pruning removes only archives older than a day and always keeps the newest',
      fn: async () => {
        /**
         Root folder holding the cache keys.
         */
        const root = await mkdtemp(join(scratchRoot(), 'compiled-prune-',),);
        /**
         Keys with ages: the newest also old, one old, one young.
         */
        const newestKey = 'git-cachyos-v4-1-newest';
        const oldKey = 'git-cachyos-v4-old';
        const youngKey = 'git-cachyos-v4-young';
        for (const key of [newestKey, oldKey, youngKey,]) {
          // oxlint-disable-next-line no-await-in-loop -- one fixture folder at a time
          await mkdir(join(root, key,),);
        }
        /**
         Older time than a day before now.
         */
        const oldSeconds = (Date.now() - COMPILED_PROGRAM_OLDER_KEEP_MS - 60_000) / 1_000;
        for (const key of [newestKey, oldKey,]) {
          // oxlint-disable-next-line no-await-in-loop -- one fixture folder at a time
          await utimes(join(root, key,), oldSeconds, oldSeconds,);
        }
        await pruneOlderKeysOf({
          base: 'cachyos-v4',
          name: 'git',
          newestKey,
          root,
        },);
        expect((await readdir(root,)).toSorted(),).toEqual([newestKey, youngKey,].toSorted(),);
      },
    },),
  ],
},);
