// Unit tests for reading the configuration, the account file, target paths, headers trees and object markers.

import {
  rm,
  writeFile,
} from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  headersTreePaths,
  installedBuiltFor,
  isValidRelease,
  kernelMarker,
  missingMarkerObjects,
  parseAccount,
  parseConfig,
  parseTargetReleases,
  recipePkgbuildPath,
  verifiedHeadersTree,
} from '../dist/final/node/index.mjs';
import {
  makeFixture,
  writeObjects,
} from './fixture.ts';


/**
 Runs one call and returns the plain failure sentence it threw, or the error's text when it is another error.

 @param call - the promise to await

 @returns the failure text
 */
async function failureText(call: Promise<unknown>,): Promise<string> {
  try {
    await call;
    return '';
  }
  catch (error) {
    if (Error.isError(error,) && ('plain' in error)) return String(error.plain,);
    return String(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: parseConfig.name,
      children: [
        it({
          name: 'reads the two keys and ignores comments and blank lines',
          fn: async function readsKeys() {
            /**
             The parsed configuration.
             */
            const config = parseConfig({
              text: '# installed\n\nrecipe_dir=/a/recipe\nbuild_user=builder\n',
            },);
            expect(config,).toEqual({
              recipeDir: '/a/recipe',
              buildUser: 'builder',
            },);
          },
        },),
        it({
          name: 'refuses a file missing either key',
          fn: async function refusesMissing() {
            expect(function missingRecipe() {
              parseConfig({
                text: 'build_user=builder\n',
              },);
            },).toThrow('recipe_dir',);
            expect(function missingUser() {
              parseConfig({
                text: 'recipe_dir=/a\n',
              },);
            },).toThrow('build_user',);
          },
        },),
      ],
    },),
    describe({
      name: parseAccount.name,
      children: [
        it({
          name: 'reads the uid, gid and home of the named account',
          fn: async function readsAccount() {
            /**
             The parsed account.
             */
            const account = parseAccount({
              text: 'root:x:0:0:Root:/root:/bin/sh\nbuilder:x:1234:1235:Builder:/var/tmp/builder-home:/bin/sh\n',
              userName: 'builder',
            },);
            expect(account,).toEqual({
              uid: 1_234,
              gid: 1_235,
              home: '/var/tmp/builder-home',
            },);
          },
        },),
        it({
          name: 'refuses an account that is absent or names non-numeric ids',
          fn: async function refusesAbsent() {
            expect(function absent() {
              parseAccount({
                text: 'root:x:0:0:Root:/root:/bin/sh\n',
                userName: 'builder',
              },);
            },).toThrow('names no account',);
            expect(function malformed() {
              parseAccount({
                text: 'builder:x:not-a-number:1:Builder:/var/tmp/builder-home:/bin/sh\n',
                userName: 'builder',
              },);
            },).toThrow('names no account',);
          },
        },),
      ],
    },),
    describe({
      name: isValidRelease.name,
      children: [
        it({
          name: 'accepts release characters and refuses a leading mark or a slash',
          fn: async function checksReleases() {
            expect(isValidRelease({
              release: '7.3.9-1-cachyos',
            },),).toBe(true,);
            expect(isValidRelease({
              release: './7.3.9',
            },),).toBe(false,);
            expect(isValidRelease({
              release: '7.3.9/../x',
            },),).toBe(false,);
            expect(isValidRelease({
              release: '',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: parseTargetReleases.name,
      children: [
        it({
          name: 'reads one release once and ignores blank lines and a leading slash',
          fn: async function readsReleases() {
            expect(parseTargetReleases({
              text: '\nusr/lib/modules/7.3.9-1-cachyos/build/Makefile\n/usr/lib/modules/7.3.9-1-cachyos/build/Makefile\n',
            },),).toEqual(['7.3.9-1-cachyos',],);
            expect(parseTargetReleases({
              text: '',
            },),).toEqual([],);
          },
        },),
        it({
          name: 'refuses a path of another shape or an unsafe release name',
          fn: async function refusesPaths() {
            expect(function otherPath() {
              parseTargetReleases({
                text: 'usr/share/other/Makefile\n',
              },);
            },).toThrow('does not recognise',);
            expect(function unsafe() {
              parseTargetReleases({
                text: 'usr/lib/modules/../build/Makefile\n',
              },);
            },).toThrow('unsafe',);
          },
        },),
      ],
    },),
    describe({
      name: headersTreePaths.name,
      children: [
        it({
          name: 'builds the tree, Makefile and release file paths',
          fn: async function buildsPaths() {
            expect(headersTreePaths({
              release: '7.3.9-1-cachyos',
              modulesDir: '/m',
            },),).toEqual({
              treeDir: '/m/7.3.9-1-cachyos/build',
              makefilePath: '/m/7.3.9-1-cachyos/build/Makefile',
              releaseFilePath: '/m/7.3.9-1-cachyos/build/include/config/kernel.release',
            },);
            expect(recipePkgbuildPath({
              recipeDir: '/recipe',
            },),).toBe('/recipe/PKGBUILD',);
          },
        },),
      ],
    },),
    describe({
      name: missingMarkerObjects.name,
      children: [
        it({
          name: 'reports a missing object and one built for another kernel',
          fn: async function reportsMissing() {
            await using fixture = await makeFixture({
              installedRelease: '7.3.9-1-cachyos',
            },);
            expect(await missingMarkerObjects({
              objectDir: fixture.paths.objectDir,
              release: '7.3.9-1-cachyos',
            },),).toEqual([],);
            expect(await installedBuiltFor({
              objectDir: fixture.paths.objectDir,
              release: '7.3.9-1-cachyos',
            },),).toBe(true,);
            expect(await missingMarkerObjects({
              objectDir: fixture.paths.objectDir,
              release: '7.3.10-1-cachyos',
            },),).toHaveLength(3,);
            expect(await installedBuiltFor({
              objectDir: fixture.paths.objectDir,
              release: '7.3.10-1-cachyos',
            },),).toBe(false,);
            expect(kernelMarker({
              release: '7.3.9-1-cachyos',
            },).toString('utf8',),).toContain('/usr/lib/modules/7.3.9-1-cachyos/build/',);
          },
        },),
        it({
          name: 'reports an object folder with none of the objects',
          fn: async function reportsAbsent() {
            await using fixture = await makeFixture({},);
            expect(await missingMarkerObjects({
              objectDir: fixture.paths.objectDir,
              release: fixture.release,
            },),).toHaveLength(3,);
            await writeObjects({
              objectDir: fixture.paths.objectDir,
              release: fixture.release,
            },);
            expect(await missingMarkerObjects({
              objectDir: fixture.paths.objectDir,
              release: fixture.release,
              names: ['one.o',],
            },),).toEqual(['one.o',],);
          },
        },),
      ],
    },),
    describe({
      name: verifiedHeadersTree.name,
      children: [
        it({
          name: 'accepts a tree whose release file names the release',
          fn: async function acceptsTree() {
            await using fixture = await makeFixture({},);
            expect(await verifiedHeadersTree({
              release: fixture.release,
              modulesDir: fixture.paths.modulesDir,
            },),).toBe(`${fixture.paths.modulesDir}/${fixture.release}/build`,);
          },
        },),
        it({
          name: 'refuses a tree whose Makefile is absent or whose release file names another kernel',
          fn: async function refusesTree() {
            await using fixture = await makeFixture({},);
            expect(
              await failureText(verifiedHeadersTree({
                release: 'missing-release',
                modulesDir: fixture.paths.modulesDir,
              },),),
            ).toContain('not installed',);
            await writeFile(
              `${fixture.paths.modulesDir}/${fixture.release}/build/include/config/kernel.release`,
              'another-release\n',
              'utf8',
            );
            expect(
              await failureText(verifiedHeadersTree({
                release: fixture.release,
                modulesDir: fixture.paths.modulesDir,
              },),),
            ).toContain('names another kernel',);
            await writeFile(
              `${fixture.paths.modulesDir}/${fixture.release}/build/Makefile`,
              '',
              'utf8',
            );
            await writeFile(
              `${fixture.paths.modulesDir}/${fixture.release}/build/include/config/kernel.release`,
              `${fixture.release}\n`,
              'utf8',
            );
            await rm(`${fixture.paths.modulesDir}/${fixture.release}/build/Makefile`,);
            expect(
              await failureText(verifiedHeadersTree({
                release: fixture.release,
                modulesDir: fixture.paths.modulesDir,
              },),),
            ).toContain('not installed',);
          },
        },),
      ],
    },),
  ],
},);
