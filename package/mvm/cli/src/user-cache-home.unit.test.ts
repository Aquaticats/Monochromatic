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
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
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
  ],
},);
