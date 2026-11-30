/**
 Tests for the rule that decides what `XDG_CACHE_HOME` means.

 The specification says a relative value is invalid and is to be ignored, which
 is what `package/git-policy/cli/src/native/invocation/git_version_cache.rs`
 (`cache_directory`) does for its own cache. A program that reads a relative
 value literally writes its cache under whatever directory it was started in,
 which is a checkout, a worktree, or a folder that does not exist.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { userCacheHome, } from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The home directory every case builds its fallback from, made up and never the
 account's: no case reads or writes a real home.
 */
const HOME = '/a/home/the-rule-builds-from';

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
            },),).toBe('/a/home/the-rule-builds-from/.cache',);
          },
        },),
        it({
          name: 'ignores a relative XDG_CACHE_HOME, as the base directory rules say',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: 'cache',
            },),).toBe('/a/home/the-rule-builds-from/.cache',);
          },
        },),
        it({
          name: 'ignores a relative path that starts with a dot',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: './cache',
            },),).toBe('/a/home/the-rule-builds-from/.cache',);
          },
        },),
        it({
          name: 'ignores a value that only looks absolute',
          fn: async () => {
            expect(userCacheHome({
              home: HOME,
              xdgCacheHome: ' /var/cache/somebody',
            },),).toBe('/a/home/the-rule-builds-from/.cache',);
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
