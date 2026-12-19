/**
 What the built files of this repository's plugins owe a start: which entry of a manifest one is, what the record of the last refresh
 says, and the lines a start prints about it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type PiPluginBuiltFile,
  PluginManifestUnreadableError,
  builtFilesOfPluginFolder,
  lineOfAClaimThatCouldNotBeMade,
  lineOfAFailedRebuild,
  lineOfAnUnreadableManifest,
  lineOfAnUnreadableRecord,
  lineOfARefreshAnotherStartIsDoing,
  lineOfARefreshThatStopped,
  linesOfTheFilesRebuilt,
  readsAsBuiltFilesStamp,
  stampIsCurrentFor,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 A package folder the lines name, which nothing here reads.
 */
const FOLDER = '/repo/package/pi-plugin/statusline';

/**
 The name of that package.
 */
const NAME = 'statusline';

/**
 A manifest naming the built file Pi loads, which is the shape every plugin of this repository has.
 */
const MANIFEST_OF_A_BUILT_ENTRY = JSON.stringify({
  name: '@monochromatic-dev/pi-plugin-statusline',
  pi: { extensions: ['./dist/final/node/index.mjs',], },
},);

/**
 A manifest naming TypeScript source, which is an entry no build owes.
 */
const MANIFEST_OF_A_SOURCE_ENTRY = JSON.stringify({
  name: '@monochromatic-dev/pi-plugin-statusline',
  pi: { extensions: ['./src/index.ts',], },
},);

/**
 The file the first fixture's manifest names, resolved against its folder.
 */
const BUILT_FILE = `${FOLDER}/dist/final/node/index.mjs`;

/**
 A commit the fixtures call the one main stood at.
 */
const HEAD = 'deadbeefdeadbeefdeadbeefdeadbeefdeadbeef';

/**
 A record a refresh would have written, which is what a start reads instead of building.
 */
const STAMP = {
  head: HEAD,
  refreshedAt: '2026-11-30T02:23:39-05:00',
  files: { statusline: 'a'.repeat(64,), },
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: builtFilesOfPluginFolder.name,
      children: [
        it({
          name: 'names the built file the manifest declares',
          fn: async () => {
            const built: readonly PiPluginBuiltFile[] = builtFilesOfPluginFolder({
              name: NAME,
              folder: FOLDER,
              manifestText: MANIFEST_OF_A_BUILT_ENTRY,
            },);

            expect(built,).toHaveLength(1,);
            expect(built.at(0,)?.builtFile,).toBe(BUILT_FILE,);
            expect(built.at(0,)?.name,).toBe(NAME,);
            expect(built.at(0,)?.folder,).toBe(FOLDER,);
          },
        },),
        it({
          name: 'names nothing for an entry TypeScript source answers, which no build owes',
          fn: async () => {
            const built = builtFilesOfPluginFolder({
              name: NAME,
              folder: FOLDER,
              manifestText: MANIFEST_OF_A_SOURCE_ENTRY,
            },);

            expect(built,).toHaveLength(0,);
          },
        },),
        it({
          name: 'names nothing for a package that declares no extension at all',
          fn: async () => {
            const built = builtFilesOfPluginFolder({
              name: NAME,
              folder: FOLDER,
              manifestText: JSON.stringify({ name: 'a-package-with-no-pi-field', },),
            },);

            expect(built,).toHaveLength(0,);
          },
        },),
        it({
          name: 'names nothing for a declaration that is not a list of texts',
          fn: async () => {
            const built = builtFilesOfPluginFolder({
              name: NAME,
              folder: FOLDER,
              manifestText: JSON.stringify({ pi: { extensions: 7, }, },),
            },);

            expect(built,).toHaveLength(0,);
          },
        },),
        it({
          name: 'refuses a manifest that is not JSON, naming the folder',
          fn: async () => {
            let caught: unknown;
            try {
              builtFilesOfPluginFolder({
                name: NAME,
                folder: FOLDER,
                manifestText: 'not json at all',
              },);
            }
            catch (error) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(PluginManifestUnreadableError,);
            expect((caught as PluginManifestUnreadableError).folder,).toBe(FOLDER,);
            expect((caught as Error).message,).toContain(FOLDER,);
          },
        },),
      ],
    },),

    describe({
      name: readsAsBuiltFilesStamp.name,
      children: [
        it({
          name: 'reads a record a refresh wrote',
          fn: async () => {
            const read = readsAsBuiltFilesStamp({ text: JSON.stringify(STAMP,), },);

            expect(read.stamp?.head,).toBe(HEAD,);
            expect(read.stamp?.files.statusline,).toBe(STAMP.files.statusline,);
          },
        },),
        it({
          name: 'reads no record from a text that is not JSON',
          fn: async () => {
            const read = readsAsBuiltFilesStamp({ text: 'half a file', },);

            expect(read.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'reads no record from a JSON value that names no commit',
          fn: async () => {
            const read = readsAsBuiltFilesStamp({ text: JSON.stringify({ refreshedAt: STAMP.refreshedAt, files: {}, },), },);

            expect(read.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'keeps only the fingerprints the record spells as text',
          fn: async () => {
            const read = readsAsBuiltFilesStamp({
              text: JSON.stringify({
                head: HEAD,
                refreshedAt: STAMP.refreshedAt,
                files: { statusline: 'a'.repeat(64,), spawn: 4, },
              },),
            },);

            expect(Object.keys(read.stamp?.files ?? {},),).toStrictEqual(['statusline',],);
          },
        },),
      ],
    },),

    describe({
      name: stampIsCurrentFor.name,
      children: [
        it({
          name: 'trusts a record of the commit the checkout stands at',
          fn: async () => {
            expect(stampIsCurrentFor({ recorded: { stamp: STAMP, }, head: HEAD, },),).toBe(true,);
          },
        },),
        it({
          name: 'trusts no record of another commit',
          fn: async () => {
            expect(stampIsCurrentFor({ recorded: { stamp: STAMP, }, head: 'cafef00d', },),).toBe(false,);
          },
        },),
        it({
          name: 'trusts no record when the folder holds none',
          fn: async () => {
            expect(stampIsCurrentFor({ recorded: {}, head: HEAD, },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: linesOfTheFilesRebuilt.name,
      children: [
        it({
          name: 'says nothing when no built file changed, which a merge that touched no bundle leaves',
          fn: async () => {
            expect(linesOfTheFilesRebuilt({
              mainCheckout: '/repo',
              head: HEAD,
              rebuilt: [],
              offered: 17,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names the checkout, the commit and every plugin it rebuilt',
          fn: async () => {
            const lines = linesOfTheFilesRebuilt({
              mainCheckout: '/repo',
              head: HEAD,
              rebuilt: ['statusline', 'spawn',],
              offered: 17,
            },);

            expect(lines,).toHaveLength(1,);
            expect(lines.at(0,),).toContain('2 of 17',);
            expect(lines.at(0,),).toContain(HEAD,);
            expect(lines.at(0,),).toContain('statusline, spawn',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfAFailedRebuild.name,
      children: [
        it({
          name: 'names the plugin, what the build answered and the command that mends it by hand',
          fn: async () => {
            const line = lineOfAFailedRebuild({
              mainCheckout: '/repo',
              plugin: {
                name: 'package/pi-plugin/statusline',
                folder: FOLDER,
                builtFile: BUILT_FILE,
              },
              head: HEAD,
              reason: 'exit status 1',
            },);

            expect(line,).toContain('package/pi-plugin/statusline',);
            expect(line,).toContain('exit status 1',);
            expect(line,).toContain('pants --no-pantsd export-codegen //package/pi-plugin/statusline:build',);
            expect(line,).toContain('so this start loads the file',);
            // The task path comes from the plugin's own folder, so a plugin outside the folder the refresh used to read mends from its
            // own place: `package/search-fetch/pi-plugin` owes `//package/search-fetch/pi-plugin:build`.
            expect(lineOfAFailedRebuild({
              mainCheckout: '/repo',
              plugin: {
                name: 'package/search-fetch/pi-plugin',
                folder: '/repo/package/search-fetch/pi-plugin',
                builtFile: '/repo/package/search-fetch/pi-plugin/dist/final/node/index.mjs',
              },
              head: HEAD,
              reason: 'exit status 1',
            },),).toContain('pants --no-pantsd export-codegen //package/search-fetch/pi-plugin:build',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfAnUnreadableManifest.name,
      children: [
        it({
          name: 'names the manifest and what the reader answered',
          fn: async () => {
            const line = lineOfAnUnreadableManifest({
              folder: FOLDER,
              reason: 'Unexpected token',
            },);

            expect(line,).toContain('/repo/package/pi-plugin/statusline/package.json',);
            expect(line,).toContain('Unexpected token',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfAnUnreadableRecord.name,
      children: [
        it({
          name: 'says the built files are all built again, and why',
          fn: async () => {
            const line = lineOfAnUnreadableRecord({ mainCheckout: '/repo', reason: 'Unexpected token', },);

            expect(line,).toContain('/repo',);
            expect(line,).toContain('Unexpected token',);
            expect(line,).toContain('is built again',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfAClaimThatCouldNotBeMade.name,
      children: [
        it({
          name: 'says no start may claim the refresh, and why',
          fn: async () => {
            const line = lineOfAClaimThatCouldNotBeMade({ mainCheckout: '/repo', reason: 'EACCES', },);

            expect(line,).toContain('/repo',);
            expect(line,).toContain('EACCES',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfARefreshAnotherStartIsDoing.name,
      children: [
        it({
          name: 'says the start went ahead on the files that were there',
          fn: async () => {
            const line = lineOfARefreshAnotherStartIsDoing({ mainCheckout: '/repo', },);

            expect(line,).toContain('/repo',);
            expect(line,).toContain('loads the files that were there',);
          },
        },),
      ],
    },),

    describe({
      name: lineOfARefreshThatStopped.name,
      children: [
        it({
          name: 'names the checkout and what stopped the refresh, and says the start went ahead on the files that are there',
          fn: async () => {
            const line = lineOfARefreshThatStopped({ mainCheckout: '/repo', reason: 'EACCES: permission denied', },);

            expect(line,).toContain('/repo',);
            expect(line,).toContain('EACCES: permission denied',);
            expect(line,).toContain('loads the files that are there',);
          },
        },),
      ],
    },),
  ],
},);
