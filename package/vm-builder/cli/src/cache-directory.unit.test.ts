/**
 Where the account's cache folder is, checked with a fixture environment and a fixture home so no case reads or
 writes the home of the account running the tests (repository rule `HOM`).
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CACHE_FAMILY_FOLDER_NAME,
  packageCacheDirectory,
  PACKAGE_CACHE_FOLDER_NAME,
  resolveCacheHome,
} from '../dist/final/node/cache-directory.mjs';

/**
 Disposable home every case resolves against, spelled out so no case depends on where this repository is checked out.
 */
const FIXTURE_HOME = '/fixture/home';

await describe({
  name: '',
  children: [
    describe({
      name: resolveCacheHome.name,
      children: [
        it({
          name: 'takes an absolute XDG_CACHE_HOME as it is',
          fn: async () => {
            expect(resolveCacheHome({
              env: { XDG_CACHE_HOME: '/declared/cache', },
              homeDirectory: FIXTURE_HOME,
            },),).toBe('/declared/cache',);
          },
        },),
        it({
          name: 'falls back to the home cache directory when XDG_CACHE_HOME is unset',
          fn: async () => {
            expect(resolveCacheHome({
              env: {},
              homeDirectory: FIXTURE_HOME,
            },),).toBe(join(
              FIXTURE_HOME,
              '.cache',
            ),);
          },
        },),
        it({
          name: 'falls back to the home cache directory when XDG_CACHE_HOME is empty',
          fn: async () => {
            expect(resolveCacheHome({
              env: { XDG_CACHE_HOME: '', },
              homeDirectory: FIXTURE_HOME,
            },),).toBe(join(
              FIXTURE_HOME,
              '.cache',
            ),);
          },
        },),
        //region The XDG rule that a relative value is ignored
        // XDG Base Directory Specification: "All paths set in these environment variables must be absolute. If an
        // implementation encounters a relative path in any of these variables it should consider the path invalid and
        // ignore it." A builder that resolved one against its working directory would put a disk image wherever the
        // run happened to start.

        ...['relative/cache', './cache', '~/.cache',].map(function mapRelative(declared,) {
          return it({
            name: `ignores the relative XDG_CACHE_HOME ${declared}`,
            fn: async () => {
              expect(resolveCacheHome({
                env: { XDG_CACHE_HOME: declared, },
                homeDirectory: FIXTURE_HOME,
              },),).toBe(join(
                FIXTURE_HOME,
                '.cache',
              ),);
            },
          },);
        },),

        //endregion The XDG rule that a relative value is ignored
      ],
    },),
    describe({
      name: packageCacheDirectory.name,
      children: [
        it({
          name: 'names the folder after the repository family and the package',
          fn: async () => {
            expect(packageCacheDirectory({ cacheHome: '/declared/cache', },),).toBe(join(
              '/declared/cache',
              'monochromatic-dev',
              'vm-builder',
            ),);
          },
        },),
        it({
          name: 'keeps the two folder names the sibling tools place their caches under',
          fn: async () => {
            expect(CACHE_FAMILY_FOLDER_NAME,).toBe('monochromatic-dev',);
            expect(PACKAGE_CACHE_FOLDER_NAME,).toBe('vm-builder',);
          },
        },),
      ],
    },),
  ],
},);
