/**
 Controls for building compiled dev-tools programs in their base container and
 keeping older archives by age.

 Every builder and provider here is a stand-in: no machine, container or
 provider is reached.
 */

import { spawn as spawnChild, } from 'node:child_process';
import { once, } from 'node:events';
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
import { pathToFileURL, } from 'node:url';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import nanoSpawn, { SubprocessError, } from 'nano-spawn';
import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  COMPILED_PROGRAM_BUILD_LOG_PATH,
  COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
  COMPILED_PROGRAM_OLDER_KEEP_MS,
  buildOnRentedMachine,
  compiledProgramBuildImageOf,
  compiledProgramKey,
  devToolsCompiledBaseOf,
  ensureCompiledProgram,
  pruneOlderKeysOf,
  remoteBuildScriptOf,
  type CompiledProgramBuildProvider,
  type DevToolsCompiledProgramInput,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 One program input with recipe build lines.
 */
const PROGRAM: DevToolsCompiledProgramInput = {
  base: 'ubuntu-26.04',
  buildLines: ['echo build'],
  name: 'git',
  release: '2.56.1',
  sha256: 'aa',
  url: 'https://example/git.tar.xz',
};

/**
 Makes a stand-in provider that records calls and answers the scripted result.

 @param events - list every call appends its name to

 @param options - failure phases and provider identity

 @returns the stand-in provider
 */
function standInProvider(
  events: string[],
  options: {
    readonly destroyRefusals?: number;
    readonly failBuild?: boolean;
    readonly failFetch?: boolean;
    readonly hangBuild?: boolean;
    readonly name?: string;
  } = {},
): CompiledProgramBuildProvider {
  /**
   Provider name used in calls and errors.
   */
  const providerName = options.name ?? 'stand-in';
  /**
   Destroy attempts the stand-in still refuses.
   */
  const refusal = { remaining: options.destroyRefusals ?? 0, };
  return {
    async build({ program, },) {
      events.push(`${providerName}:build:${program.name}`,);
      if (options.failBuild === true)
        throw new Error(`${providerName} build failed in stand-in`,);
      if (options.hangBuild === true)
        await new Promise<void>(function never(_resolve,) {});
    },
    async create({ baseImage, name, },) {
      events.push(`${providerName}:create:${baseImage}:${name}`,);
    },
    async destroy({ name, },) {
      events.push(`${providerName}:destroy:${name}`,);
      if (refusal.remaining > 0) {
        refusal.remaining -= 1;
        throw new Error(`${providerName} destroy refused in stand-in`,);
      }
    },
    async fetch({ program, },) {
      events.push(`${providerName}:fetch:${program.name}`,);
      if (options.failFetch === true)
        throw new Error(`${providerName} fetch failed in stand-in`,);
      return Buffer.from(`stand-in archive ${providerName}`,);
    },
    kind: 'beam-container',
    name: providerName,
  };
}

/**
 Whether one path stands.

 @param path - path to check

 @returns whether the path exists

 @example
 ```ts
 await pathExists('/tmp/a');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Waits for one file to appear.

 @param path - file to wait for

 @param timeoutMs - longest to wait, in milliseconds

 @throws Error when the file did not appear before the bound
 */
async function waitForPath(path: string, timeoutMs: number,): Promise<void> {
  /**
   Moment this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   Pause between two looks, in milliseconds.
   */
  const pauseMs = 10;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look before one pause at the file
    if (await pathExists(path,))
      return;
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks at the file
    await wait(pauseMs,);
  }
  throw new Error(`the file ${path} did not appear within ${String(timeoutMs,)} ms`,);
}

/**
 Exit code of one shell script run.

 @param scriptPath - script file to run

 @returns the script's exit code

 @example
 ```ts
 await scriptExitCode('/tmp/build.sh');
 ```
 */
async function scriptExitCode(scriptPath: string,): Promise<number> {
  try {
    await nanoSpawn(
      'sh',
      [scriptPath,],
      { env: { ...process.env, PATH: process.env.PATH ?? '', }, },
    );
    return 0;
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return error.exitCode ?? (-1);
  }
}

/**
 Whether one build fails.

 @param input - build arguments

 @returns whether the build threw an error

 @example
 ```ts
 await buildFailed({ baseDir, destinationPath, key: 'k', program: PROGRAM, providers: [] });
 ```
 */
async function buildFailed(
  input: Parameters<typeof buildOnRentedMachine>[0],
): Promise<boolean> {
  try {
    await buildOnRentedMachine(input,);
    return false;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return true;
  }
}

/**
 Error message of one failing build, empty when it succeeded.

 @param input - build arguments

 @returns the thrown message or empty text

 @example
 ```ts
 await buildErrorMessage({ baseDir, destinationPath, key: 'k', program: PROGRAM, providers: [] });
 ```
 */
async function buildErrorMessage(
  input: Parameters<typeof buildOnRentedMachine>[0],
): Promise<string> {
  try {
    await buildOnRentedMachine(input,);
    return '';
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    const { message, } = error;
    return message;
  }
}

/**
 Runs the real build script text in a real `sh` with temp paths.

 @param buildLines - build lines whose middle line is tried

 @returns exit code and whether the archive was made
 */
async function runRealBuildScript(
  buildLines: readonly string[],
): Promise<{ readonly archiveExists: boolean; readonly exitCode: number }> {
  /**
   Disposable folder for this script run.
   */
  const base = await mkdtemp(join(scratchRoot(), 'compiled-real-sh-',),);
  /**
   Home folder of the build process.
   */
  const home = join(base, 'home',);
  await mkdir(home, { recursive: true, },);
  /**
   Folder the installer prefix would live under.
   */
  const devToolsRoot = join(base, 'opt',);
  /**
   Archive path the script would create.
   */
  const archivePath = join(base, 'archive.tar.gz',);
  /**
   Script file written from the real builder.
   */
  const scriptPath = join(base, 'build.sh',);
  await writeFile(
    scriptPath,
    remoteBuildScriptOf({
      archivePath,
      devToolsRoot,
      home,
      program: {
        ...PROGRAM,
        buildLines,
      },
    },),
  );
  return {
    archiveExists: await pathExists(archivePath,),
    exitCode: await scriptExitCode(scriptPath,),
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
        const failed = await buildFailed({
          baseDir,
          destinationPath,
          key: 'key',
          program: PROGRAM,
          providers: [standInProvider(events, { failBuild: true, }),],
        },);
        expect(failed,).toBe(true,);
        expect(events.some(function destroyed(event,) {
          return event.includes(':destroy:',);
        },),).toBe(true,);
        expect(events.some(function created(event,) {
          return event.includes(':create:docker.io/library/ubuntu:26.04:',);
        },),).toBe(true,);
        expect(await pathExists(destinationPath,),).toBe(false,);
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
        expect(await readFile(destinationPath, 'utf8',),).toBe('stand-in archive stand-in',);
        expect(events.some(function created(event,) {
          return event.includes(':create:docker.io/cachyos/cachyos-v4:latest:',);
        },),).toBe(true,);
        expect(events.some(function destroyed(event,) {
          return event.includes(':destroy:',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'the real script text in sh ends status 1 and leaves no archive when a middle build line fails',
      fn: async () => {
        for (const buildLines of [
          ['true', 'false', 'true',],
          ['true', 'mvm-no-such-build-program-xyz', 'true',],
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- one failing script text per case
          const result = await runRealBuildScript(buildLines,);
          expect(result.exitCode,).toBe(1,);
          expect(result.archiveExists,).toBe(false,);
        }
      },
    },),
    it({
      name: 'a provider that dies in build is destroyed and the next provider builds the archive',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-fallback-',),);
        /**
         Destination the second provider writes.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        /**
         Calls both providers recorded.
         */
        const events: string[] = [];
        await buildOnRentedMachine({
          baseDir,
          destinationPath,
          key: 'key',
          program: PROGRAM,
          providers: [
            standInProvider(
              events,
              { failBuild: true, name: 'first', },
            ),
            standInProvider(
              events,
              { name: 'second', },
            ),
          ],
        },);
        expect(await readFile(destinationPath, 'utf8',),).toBe('stand-in archive second',);
        expect(events.some(function destroyed(event,) {
          return event.startsWith('first:destroy:',);
        },),).toBe(true,);
        expect(events.includes('second:fetch:git',),).toBe(true,);
      },
    },),
    it({
      name: 'when every provider dies the error names each provider reason and leaves no archive',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-all-fail-',),);
        /**
         Destination the failed build must not write.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        /**
         Calls both providers recorded.
         */
        const events: string[] = [];
        const message = await buildErrorMessage({
          baseDir,
          destinationPath,
          key: 'key',
          program: PROGRAM,
          providers: [
            standInProvider(
              events,
              { failBuild: true, name: 'first', },
            ),
            standInProvider(
              events,
              { failFetch: true, name: 'second', },
            ),
          ],
        },);
        expect(message,).toContain('first build failed in stand-in',);
        expect(message,).toContain('second fetch failed in stand-in',);
        expect(events.filter(function destroyed(event,) {
          return event.includes(':destroy:',);
        },).length,).toBe(2,);
        expect(await pathExists(destinationPath,),).toBe(false,);
      },
    },),
    it({
      name: 'a hanging build ends at its bound, destroys its machine even when destroy is refused once, and names the program and its log',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-hang-',),);
        /**
         Destination the hung build must not write.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        /**
         Calls the stand-in recorded.
         */
        const events: string[] = [];
        /**
         Short bound the case gives the build, in milliseconds.
         */
        const boundMs = 200;
        /**
         Moment the case gives up waiting for the bound, in milliseconds.
         */
        const waitMs = 2_000;
        using _bound = withEnvironmentVariables({
          changes: [
            {
              name: COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
              value: String(boundMs,),
            },
          ],
        },);
        /**
         What the hung build threw or answered.
         */
        const caught: unknown = await Promise.race([
          (async function tryBuild(): Promise<unknown> {
            try {
              await buildOnRentedMachine({
                baseDir,
                destinationPath,
                key: 'key',
                program: PROGRAM,
                providers: [standInProvider(events, { destroyRefusals: 1, hangBuild: true, },),],
              },);
            }
            catch (error: unknown) {
              return error;
            }
            throw new Error('the hanging build was not bounded',);
          })(),
          wait(waitMs,).then(function late() {
            throw new Error('the hanging build was not bounded',);
          },),
        ],);
        expect(caught,).toBeInstanceOf(Error,);
        const { message, } = caught as Error;
        expect(message,).toContain('the build of git 2.56.1',);
        expect(message,).toContain(COMPILED_PROGRAM_BUILD_LOG_PATH,);
        expect(events.filter(function destroyed(event,) {
          return event.includes(':destroy:',);
        },).length,).toBe(2,);
        expect(await pathExists(destinationPath,),).toBe(false,);
      },
    },),
    it({
      name: 'a build ended by SIGTERM destroys its machine before the process ends even when another listener re-raises an unhandled signal',
      fn: async () => {
        /**
         Folder this case builds in.
         */
        const baseDir = await mkdtemp(join(scratchRoot(), 'compiled-build-sigterm-',),);
        /**
         Path the stand-in records its calls in.
         */
        const eventsPath = join(baseDir, 'events.txt',);
        /**
         Marker the stand-in writes once its build runs and its second signal listener stands.
         */
        const readyPath = join(baseDir, 'ready.txt',);
        /**
         Built package entry the child imports.
         */
        const indexUrl = pathToFileURL(join(import.meta.dirname, '..', 'dist', 'final', 'node', 'index.mjs',),).href;
        /**
         Program the child calls the build for.
         */
        const childScript = `
import { appendFileSync, writeFileSync, } from 'node:fs';
const { buildOnRentedMachine, } = await import(${JSON.stringify(indexUrl,)});
const eventsPath = ${JSON.stringify(eventsPath,)};
const readyPath = ${JSON.stringify(readyPath,)};
function record(event) { appendFileSync(eventsPath, event + '\\n'); }
function onSignal(signal) {
  process.removeListener('SIGTERM', onSignal);
  if (process.listenerCount(signal) === 0)
    process.kill(process.pid, signal);
}
const provider = {
  kind: 'beam-container',
  name: 'stand-in',
  async create() { record('create'); },
  async build() {
    process.on('SIGTERM', onSignal);
    writeFileSync(readyPath, 'ready\\n');
    await new Promise(function never(_resolve) {});
  },
  async fetch() { record('fetch'); return Buffer.alloc(0); },
  async destroy() {
    await new Promise(function wait(resolve) { setTimeout(resolve, 100); });
    record('destroy');
  },
};
try {
  await buildOnRentedMachine({
    baseDir: ${JSON.stringify(baseDir,)},
    destinationPath: ${JSON.stringify(join(baseDir, 'git.tar.gz',),)},
    key: 'key',
    program: { base: 'ubuntu-26.04', buildLines: ['true'], name: 'git', release: '2.56.1', sha256: 'aa', url: 'https://example/git.tar.xz' },
    providers: [provider],
  });
} catch (error) {
  record('threw:' + String(error));
}
`;
        /**
         Child process running one build.
         */
        const child = spawnChild(
          process.execPath,
          [
            '--input-type=module-typescript',
            '-e',
            childScript,
          ],
          { stdio: ['ignore', 'ignore', 'pipe',], },
        );
        await using _child = {
          [Symbol.dispose](): void {
            if ((child.exitCode === null) && (child.signalCode === null))
              child.kill('SIGKILL',);
          },
        };
        await waitForPath(readyPath, 10_000,);
        child.kill('SIGTERM',);
        const ending = await Promise.race([
          once(child, 'exit',),
          wait(5_000,).then(function late() {
            throw new Error('the build process did not end after SIGTERM',);
          },),
        ],);
        expect(ending[1],).toBe('SIGTERM',);
        const events = await readFile(eventsPath, 'utf8',);
        expect(events,).toContain('create\n',);
        expect(events,).toContain('destroy\n',);
        /**
         Destination the interrupted build must not write.
         */
        const destinationPath = join(baseDir, 'git.tar.gz',);
        expect(await pathExists(destinationPath,),).toBe(false,);
      },
    },),
    it({
      name: 'a second bake uses the archive that stands and asks the builder once',
      fn: async () => {
        /**
         Cache folder of this case.
         */
        const cacheDir = await mkdtemp(join(scratchRoot(), 'compiled-cache-hit-',),);
        /**
         Calls the stand-in builder recorded.
         */
        const builds: string[] = [];
        /**
         Stand-in builder that counts calls.

         @param input - destination path the archive is written to
         */
        async function builder({ destinationPath, }: { readonly destinationPath: string; },): Promise<void> {
          builds.push('build',);
          await writeFile(destinationPath, 'stand-in archive',);
        }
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
        expect(builds.length,).toBe(1,);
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
      name: 'names the Ubuntu 26.04 base and build image',
      fn: async () => {
        expect(devToolsCompiledBaseOf({ system: 'ubuntu', },),).toBe('ubuntu-26.04',);
        expect(compiledProgramBuildImageOf('ubuntu-26.04',),).toBe('docker.io/library/ubuntu:26.04',);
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
