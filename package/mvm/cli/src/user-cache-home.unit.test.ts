/**
 Tests for the rule that decides what `XDG_CACHE_HOME` means.

 The specification says a relative value is invalid and is to be ignored, which
 is what `package/git-policy/cli/src/native/invocation/git_version_cache.rs`
 (`cache_directory`) does for its own cache. A program that reads a relative
 value literally writes its cache under whatever directory it was started in,
 which is a checkout, a worktree, or a folder that does not exist.

 @module
 */

import { mkdtempDisposable, } from 'node:fs/promises';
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
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { userCacheHome, } from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The fixture home directory every case builds its fallback from, created under
 the harness scratch root: no case reads or writes a real home.
 */
await using homeDirectory = await mkdtempDisposable(join(scratchRoot(), 'mvm-user-cache-home-',),);
const HOME = homeDirectory.path;
const FALLBACK = join(HOME, '.cache',);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: userCacheHome.name,
      children: [
        it({
          name: 'reads an absolute XDG_CACHE_HOME as the cache home',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: '/var/cache/somebody',
            },),).toBe('/var/cache/somebody',);
          },
        },),
        it({
          name: 'falls back to .cache in the home directory when the variable is unset',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: '',
            },),).toBe(FALLBACK,);
          },
        },),
        it({
          name: 'ignores a relative XDG_CACHE_HOME, as the base directory rules say',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: 'cache',
            },),).toBe(FALLBACK,);
          },
        },),
        it({
          name: 'ignores a relative path that starts with a dot',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: './cache',
            },),).toBe(FALLBACK,);
          },
        },),
        it({
          name: 'ignores a value that only looks absolute',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: ' /var/cache/somebody',
            },),).toBe(FALLBACK,);
          },
        },),
        it({
          name: 'keeps an absolute value ending in a separator readable as one path',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: '/var/cache/somebody/',
            },),).toBe('/var/cache/somebody/',);
          },
        },),
      ],
    },),

    describe({
      name: 'on each system, the cache folder of mvm stays the same on Linux and macOS and uses LOCALAPPDATA on Windows',
      concurrency: 1,
      children: [
        it({
          name: 'pins the Linux folder under home .cache',
          fn: async () => {
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: '/fixture/home', },
                { name: 'XDG_CACHE_HOME', },
              ],
            },);
            expect(userCacheHome({ home: '/fixture/home', xdgCacheHome: '', },),).toBe('/fixture/home/.cache',);
          },
        },),
        it({
          name: 'puts the Windows cache base under LOCALAPPDATA monochromatic-dev',
          fn: async () => {
            /**
             Windows home folder the case gives the process.
             */
            const windowsHome = String.raw`C:\Users\example`;
            /**
             Local application data folder Windows names.
             */
            const localAppData = win32.join(windowsHome, 'AppData', 'Local',);
            using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'win32', },);
            using _env = withEnvironmentVariables({
              changes: [
                { name: 'HOME', value: windowsHome, },
                { name: 'LOCALAPPDATA', value: localAppData, },
                { name: 'XDG_CACHE_HOME', },
              ],
            },);
            expect(userCacheHome({ home: windowsHome, xdgCacheHome: '', },),)
              .toBe(win32.join(localAppData, 'monochromatic-dev',),);
          },
        },),
      ],
    },),
  ],
},);
