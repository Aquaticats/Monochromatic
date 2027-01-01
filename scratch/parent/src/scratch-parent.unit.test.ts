/**
 Tests for `scratchParent`, which gives each tool a directory under the nearest
 project `node_modules/.monochromatic` or under the user cache directory
 outside a project.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  readdir,
  realpath,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  win32,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  replacePropertyValue,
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

/**
 Whether the test process is the superuser, which passes every file mode
 check, so `chmod` cannot make a fixture read-only.
 */
const IS_SUPERUSER = ((typeof process.getuid) === 'function') && (process.getuid() === 0);

/**
 Mode of a read-only directory fixture: read and traverse, no write.
 */
const READ_ONLY_DIRECTORY_MODE = 0o555;

/**
 Mode that lets the fixture's owner clean up a directory after a read-only
 case.
 */
const WRITABLE_DIRECTORY_MODE = 0o755;

/**
 Changes each directory to the fixture's read-only mode.

 @param directories - directories to make read-only

 @returns resolves after every mode change

 @example
 ```ts
 await makeReadOnly([
   join(project, 'node_modules'),
 ],);
 ```
 */
async function makeReadOnly(directories: readonly string[],): Promise<void> {
  await Promise.all(directories.map(function makeDirectoryReadOnly(directory,) {
    return chmod(directory, READ_ONLY_DIRECTORY_MODE,);
  },),);
}

/**
 Restores owner write access to fixture directories before cleanup.

 @param directories - directories made read-only by the case

 @returns resolves after every mode change

 @example
 ```ts
 await restoreWritable([
   join(project, 'node_modules'),
 ],);
 ```
 */
async function restoreWritable(directories: readonly string[],): Promise<void> {
  await Promise.all(directories.map(function restoreDirectoryWritable(directory,) {
    return chmod(directory, WRITABLE_DIRECTORY_MODE,);
  },),);
}

/**
 Makes fixture directories read-only and returns a scope that restores their
 write access on disposal, so cleanup removes them.

 @param directories - directories the case makes read-only

 @returns async disposable scope restoring owner write access

 @example
 ```ts
 await using readOnlyLock = await lockDirectories([nodeModules,],);
 ```
 */
async function lockDirectories(directories: readonly string[],): Promise<AsyncDisposable> {
  await makeReadOnly(directories,);
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await restoreWritable(directories,);
    },
  };
}

/**
 Runs an operation and returns what it threw.

 @param operation - operation expected to throw

 @returns the caught value, or undefined when the operation did not throw

 @example
 ```ts
 const caught = await caughtFrom(() => stat(missingPath));
 ```
 */
async function caughtFrom(operation: () => Promise<unknown>,): Promise<unknown> {
  try {
    await operation();
    return undefined;
  }
  catch (error: unknown) {
    return error;
  }
}

/**
 Skip reason for cases whose read-only fixture depends on file modes.
 */
const READ_ONLY_SKIP = IS_SUPERUSER
  ? 'the superuser passes every file mode check'
  : false;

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

    it({
      name: 'keeps an existing writable project parent with its work and writes no probe file there',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'existing-writable-project-', },);
        /**
         Project root holding the writable node_modules directory.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        /**
         Existing scratch parent under the project.
         */
        const projectParent = join(project, 'node_modules', '.monochromatic', PROJECT_TOOL_NAME,);
        /**
         Work already stored in the project scratch parent.
         */
        const existingWork = join(projectParent, 'existing-work.txt',);
        await mkdir(projectParent, { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        await writeFile(existingWork, 'kept in project',);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: PROJECT_TOOL_NAME, },);
        expect(parent,).toBe(projectParent,);
        expect(await readFile(existingWork, 'utf8',),).toBe('kept in project',);
        expect(await readdir(projectParent,),).toEqual(['existing-work.txt',],);
        const cacheError = await caughtFrom(() => stat(
          join(fixture.home, '.cache', 'monochromatic-dev', PROJECT_TOOL_NAME,),
        ),);
        expect(cacheError,).toHaveProperty('code', 'ENOENT',);
      },
    },),

    it({
      name: 'falls back to the home cache when an existing project parent is read-only and keeps its work',
      skip: READ_ONLY_SKIP,
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'existing-read-only-project-', },);
        /**
         Project root holding the read-only scratch tree.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        /**
         Project node_modules directory, read-only with the scratch tree.
         */
        const nodeModules = join(project, 'node_modules',);
        /**
         Directory under node_modules that holds tool scratch.
         */
        const monochromatic = join(nodeModules, '.monochromatic',);
        /**
         Existing scratch parent under the project.
         */
        const projectParent = join(monochromatic, PROJECT_TOOL_NAME,);
        /**
         Work already stored in the project scratch parent.
         */
        const existingWork = join(projectParent, 'existing-work.txt',);
        await mkdir(projectParent, { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        await writeFile(existingWork, 'kept across fallback',);
        await using readOnlyLock = await lockDirectories([
          projectParent,
          monochromatic,
          nodeModules,
        ],);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: PROJECT_TOOL_NAME, },);
        expect(parent,).toBe(
          join(fixture.home, '.cache', 'monochromatic-dev', PROJECT_TOOL_NAME,),
        );
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
        expect(await readFile(existingWork, 'utf8',),).toBe('kept across fallback',);
      },
    },),

    it({
      name: 'falls back to the home cache when an absent project parent is under a read-only project',
      skip: READ_ONLY_SKIP,
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'absent-read-only-project-', },);
        /**
         Project root whose node_modules is read-only.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        /**
         Read-only node_modules directory with no scratch tree yet.
         */
        const nodeModules = join(project, 'node_modules',);
        /**
         Project scratch parent the call must not create.
         */
        const projectParent = join(nodeModules, '.monochromatic', PROJECT_TOOL_NAME,);
        await mkdir(nested, { recursive: true, },);
        await mkdir(nodeModules, { recursive: true, },);
        await using readOnlyLock = await lockDirectories([nodeModules,],);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: PROJECT_TOOL_NAME, },);
        expect(parent,).toBe(
          join(fixture.home, '.cache', 'monochromatic-dev', PROJECT_TOOL_NAME,),
        );
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
        const projectParentError = await caughtFrom(() => stat(projectParent,),);
        expect(projectParentError,).toHaveProperty('code', 'ENOENT',);
      },
    },),

    it({
      name: 'reports both failures when the read-only project fallback is also unusable',
      skip: READ_ONLY_SKIP,
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'unusable-fallback-', },);
        /**
         Project root whose scratch directory is read-only.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        /**
         Project node_modules directory, read-only with the scratch tree.
         */
        const nodeModules = join(project, 'node_modules',);
        /**
         Directory under node_modules that holds tool scratch.
         */
        const monochromatic = join(nodeModules, '.monochromatic',);
        /**
         Existing scratch parent under the project.
         */
        const projectParent = join(monochromatic, PROJECT_TOOL_NAME,);
        /**
         Work already stored in the project scratch parent.
         */
        const existingWork = join(projectParent, 'existing-work.txt',);
        /**
         Read-only user cache directory used as the fallback.
         */
        const cache = join(fixture.directory, 'cache',);
        /**
         Fallback path the call tries to create.
         */
        const cacheParent = join(cache, 'monochromatic-dev', PROJECT_TOOL_NAME,);
        await mkdir(projectParent, { recursive: true, },);
        await mkdir(nested, { recursive: true, },);
        await mkdir(cache, { recursive: true, },);
        await writeFile(existingWork, 'kept when fallback fails',);
        await using readOnlyLock = await lockDirectories([
          projectParent,
          monochromatic,
          nodeModules,
          cache,
        ],);
        process.chdir(nested,);
        process.env.XDG_CACHE_HOME = cache;
        const caught = await caughtFrom(() => scratchParent({ name: PROJECT_TOOL_NAME, },),);
        expect(caught,).toBeInstanceOf(Error,);
        const failure = caught as Error;
        expect(failure.message,).toContain(projectParent,);
        expect(failure.message,).toContain(cacheParent,);
        expect(failure.message,).toContain('EACCES',);
        expect(failure.cause,).toHaveProperty('code', 'EACCES',);
        expect(await readFile(existingWork, 'utf8',),).toBe('kept when fallback fails',);
      },
    },),

    it({
      name: 'propagates an unrelated project directory error without trying the fallback',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'unrelated-project-error-', },);
        /**
         Project root whose scratch container is a regular file.
         */
        const project = join(fixture.directory, 'project',);
        /**
         Nested working directory under the project.
         */
        const nested = join(project, 'src', 'deep',);
        /**
         Project node_modules directory.
         */
        const nodeModules = join(project, 'node_modules',);
        /**
         Regular file occupying the .monochromatic directory path.
         */
        const blocker = join(nodeModules, '.monochromatic',);
        await mkdir(nested, { recursive: true, },);
        await mkdir(nodeModules, { recursive: true, },);
        await writeFile(blocker, 'not a directory',);
        process.chdir(nested,);
        delete process.env.XDG_CACHE_HOME;
        const caught = await caughtFrom(() => scratchParent({ name: PROJECT_TOOL_NAME, },),);
        expect(caught,).toHaveProperty('code', 'ENOTDIR',);
        expect(await readFile(blocker, 'utf8',),).toBe('not a directory',);
        const cacheError = await caughtFrom(() => stat(
          join(fixture.home, '.cache', 'monochromatic-dev', PROJECT_TOOL_NAME,),
        ),);
        expect(cacheError,).toHaveProperty('code', 'ENOENT',);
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

    it({
      name: 'keeps the Linux user cache path under home .cache',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'linux-path-', },);
        delete process.env.XDG_CACHE_HOME;
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),

    it({
      name: 'keeps the macOS user cache path under home .cache',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'macos-path-', },);
        delete process.env.XDG_CACHE_HOME;
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'darwin', },);
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(join(fixture.home, '.cache', 'monochromatic-dev', TOOL_NAME,),);
        expect((await stat(parent,)).isDirectory(),).toBe(true,);
      },
    },),

    it({
      name: 'puts the Windows user cache path under LOCALAPPDATA monochromatic-dev',
      fn: async () => {
        await using fixture = await fixtureOf({ name: 'windows-path-', },);
        /**
         Whether the test process itself runs on Windows, so the fixture path is already a Windows path.
         */
        const hostIsWindows = process.platform === 'win32';
        /**
         Windows home folder the case gives the process on a host whose paths are not Windows.
         */
        const windowsHome = String.raw`C:\Users\example`;
        /**
         Local application data folder Windows names, kept inside the fixture on a Windows host.
         */
        const localAppData = hostIsWindows
          ? join(fixture.directory, 'local-app-data',)
          : win32.join(windowsHome, 'AppData', 'Local',);
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'win32', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: hostIsWindows ? fixture.home : windowsHome, },
            { name: 'LOCALAPPDATA', value: localAppData, },
            { name: 'XDG_CACHE_HOME' },
          ],
        },);
        /**
         The resolved scratch parent.
         */
        const parent = await scratchParent({ name: TOOL_NAME, },);
        expect(parent,).toBe(win32.join(localAppData, 'monochromatic-dev', TOOL_NAME,),);
      },
    },),

    //endregion User cache placement
  ],
},);
