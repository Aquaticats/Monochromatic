/**
 Every plugin's verification calls this package, and no file fakes Pi by hand.

 The two describes over fixture files pin the rule itself, and the last one reads
 the checkout this test stands in: it finds the two folders from this file's own
 path, never from the working folder, and fails naming each verification file
 that still holds a hand-written fake or calls nothing here.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PACKAGE_EVERY_VERIFICATION_CALLS,
  fakingSignsInVerificationSource,
  pluginVerificationFiles,
  pluginVerificationsThatFakePiByHand,
} from '../dist/final/node/index.mjs';

//region Where this test looks

/**
 The checkout this test stands in, taken from this file's own path.

 `src` and the package folder are its last two segments, so four steps up is the
 repository root whatever folder the run was started in.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A path one of the two plugin folders holds a verification at.

 `package/pi-plugin` holds one folder per plugin and `package/search-fetch`
 holds its plugin folder directly, so both shapes end in `src` and the file name.
 */
/**
 The one verification of this checkout that starts real `pi` processes, named here
 because it is the case an exemption would have admitted before 2026-12-06.

 It must still import this package, which it does through the registration
 comparison that now runs first in its task.
 */
const A_REAL_SESSIONS_VERIFICATION = 'package/pi-plugin/rate-limit-fallback/src/mise.verify-extension.ts';

/* oxlint-disable no-restricted-syntax/no-regex -- the check is a shape of one short path: anchored at both ends, `[^/]+` and two literals, no nested quantifier, and the input is a path this walk built. */
const A_PLUGIN_VERIFICATION_PATH
  = /^(?:package\/pi-plugin\/[^/]+|package\/search-fetch\/pi-plugin)\/src\/mise\.verify-extension\.ts$/u;
/* oxlint-enable no-restricted-syntax/no-regex */

//endregion Where this test looks

//region The fixture files the rule is pinned against

/**
 Name the plugin verifications are written under, as every plugin's task runs it.
 */
const VERIFICATION_FILE_NAME = 'mise.verify-extension.ts';

/**
 The sign a file that casts a partial fake carries, as twenty-two of the fakes of
 2026-12-01 did.
 */
const THE_CAST_SIGN = 'as unknown as ExtensionAPI';

/**
 The sign a file that restates the whole interface by hand carries, as six of the
 fakes of 2026-12-01 did.
 */
const THE_TYPED_FAKE_SIGN = ': ExtensionAPI = {';

/**
 A verification that casts a partial fake and calls nothing here.

 A stand-in for a plugin's file, not another program's output: the rule reads
 text, so two lines exercise it as a real file would.
 */
const A_FILE_THAT_CASTS_A_PARTIAL_FAKE = [
  `const api = { on: () => undefined } ${THE_CAST_SIGN};`,
  'await api.on("session_start", () => undefined);',
].join('\n',);

/**
 A verification that declares its own fake as the interface and calls nothing here.
 */
const A_FILE_THAT_DECLARES_ITS_OWN_FAKE = [
  `const api${THE_TYPED_FAKE_SIGN} on: () => undefined };`,
  'await api.on("session_start", () => undefined);',
].join('\n',);

/**
 A verification that calls this package and fakes nothing, as every moved one does.
 */
const A_FILE_THAT_CALLS_THE_PACKAGE = [
  `import { verifyBuiltExtension } from '${PACKAGE_EVERY_VERIFICATION_CALLS}/ts';`,
  'await verifyBuiltExtension({});',
].join('\n',);

/**
 A verification that starts real processes and calls this package nowhere, which is
 what `rate-limit-fallback`'s file was until 2026-12-06: it is refused for the import
 it lacks, and its real processes change nothing about that.
 */
const A_FILE_THAT_FAKES_NOTHING = [
  "import { spawn } from 'node:child_process';",
  "await spawn('pi', ['--version']);",
].join('\n',);

/**
 The file a plugin's build script is called by, which is not its verification.
 */
const A_FILE_THAT_IS_NOT_A_VERIFICATION = 'await import("./index.ts");';

/**
 Path of the fixture file that runs real processes and calls this package nowhere.
 */
const THE_FILE_THAT_RUNS_REAL_PROCESSES
  = posix.join('package/pi-plugin/a-plugin-that-runs-real-processes', 'src', VERIFICATION_FILE_NAME,);

/**
 Fixture files under one fixture root, keyed by the path the walk reports.

 One holds real processes and calls this package nowhere, so the case that reads it
 is the one an exemption would have admitted before 2026-12-06.
 */
const FIXTURE_FILES = new Map<string, string>([
  [
    posix.join('package/pi-plugin/a-plugin-that-casts-a-partial-fake', 'src', VERIFICATION_FILE_NAME,),
    A_FILE_THAT_CASTS_A_PARTIAL_FAKE,
  ],
  [
    posix.join('package/pi-plugin/a-plugin-that-declares-its-own-fake', 'src', VERIFICATION_FILE_NAME,),
    A_FILE_THAT_DECLARES_ITS_OWN_FAKE,
  ],
  [
    posix.join('package/pi-plugin/a-plugin-that-calls-the-package', 'src', VERIFICATION_FILE_NAME,),
    A_FILE_THAT_CALLS_THE_PACKAGE,
  ],
  [
    THE_FILE_THAT_RUNS_REAL_PROCESSES,
    A_FILE_THAT_FAKES_NOTHING,
  ],
  [
    posix.join('package/pi-plugin/a-plugin-with-another-file', 'src', 'verify-extension.ts',),
    A_FILE_THAT_IS_NOT_A_VERIFICATION,
  ],
  [
    posix.join('package/search-fetch/pi-plugin', 'src', VERIFICATION_FILE_NAME,),
    A_FILE_THAT_CALLS_THE_PACKAGE,
  ],
]);

/**
 Path of the fixture file that casts a partial fake.
 */
const THE_CAST_FIXTURE = posix.join('package/pi-plugin/a-plugin-that-casts-a-partial-fake', 'src', VERIFICATION_FILE_NAME,);

/**
 Path of the fixture file that declares its own fake.
 */
const THE_TYPED_FIXTURE = posix.join('package/pi-plugin/a-plugin-that-declares-its-own-fake', 'src', VERIFICATION_FILE_NAME,);

/**
 Path of the fixture file under `package/pi-plugin` that calls this package.
 */
const THE_CALLS_FIXTURE
  = posix.join('package/pi-plugin/a-plugin-that-calls-the-package', 'src', VERIFICATION_FILE_NAME,);

/**
 Path of the fixture file under `package/search-fetch`, which calls this package too.
 */
const THE_SEARCH_FETCH_FIXTURE = posix.join('package/search-fetch/pi-plugin', 'src', VERIFICATION_FILE_NAME,);


//endregion The fixture files the rule is pinned against

//region The fixture tree

/**
 A tree shaped as the repository is, holding the fixture files above.

 It lives under the test scratch root, never the system temporary folder, and it
 is removed when this file's suites have all run.
 */
await using fixture = await mkdtempDisposable(join(
  scratchRoot(),
  'plugin-verifications-that-fake-pi-by-hand-',
),);

await Promise.all([...FIXTURE_FILES,].map(async function writesOne([path, source,],) {
  await mkdir(dirname(join(
    fixture.path,
    path,
  ),), { recursive: true, },);
  await writeFile(join(
    fixture.path,
    path,
  ), source,);
},));

//endregion The fixture tree

await describe({
  name: '',
  children: [
    //region The walk itself

    describe({
      name: pluginVerificationFiles.name,
      children: [
        it({
          name: 'names every verification file in both plugin folders, sorted, and no other file',
          fn: async function namesEveryVerification(): Promise<void> {
            expect(await pluginVerificationFiles({ root: fixture.path, },),).toEqual(
              [...FIXTURE_FILES.keys(),]
                .filter(function isAVerification(path,) {
                  return path.endsWith(`/${VERIFICATION_FILE_NAME}`,);
                },)
                .toSorted(),
            );
          },
        },),
      ],
    },),

    //endregion The walk itself

    //region What the walk refuses

    describe({
      name: pluginVerificationsThatFakePiByHand.name,
      children: [
        it({
          name: 'refuses the file that casts a partial fake, and says it calls nothing here',
          fn: async function refusesTheCast(): Promise<void> {
            /**
             Every file the fixture tree's walk refused.
             */
            const refused = await pluginVerificationsThatFakePiByHand({ root: fixture.path, },);
            /**
             What it said about the cast one.
             */
            const reasons = refused
              .filter(function isTheCastOne(file,) {
                return file.path === THE_CAST_FIXTURE;
              },)
              .map(function reasonsOf(file,) {
                return file.reasons.join('; ',);
              },)
              .join('; ',);
            expect(reasons,).toContain(THE_CAST_SIGN,);
            expect(reasons,).toContain(PACKAGE_EVERY_VERIFICATION_CALLS,);
          },
        },),

        it({
          name: 'refuses the file that declares its own fake as the interface',
          fn: async function refusesTheTypedFake(): Promise<void> {
            /**
             Every file the fixture tree's walk refused.
             */
            const refused = await pluginVerificationsThatFakePiByHand({ root: fixture.path, },);
            expect(refused.map(function pathOf(file,) {
              return file.path;
            },).toSorted(),).toEqual([
              THE_CAST_FIXTURE,
              THE_FILE_THAT_RUNS_REAL_PROCESSES,
              THE_TYPED_FIXTURE,
            ].toSorted(),);
            expect(refused
              .filter(function isTheTypedOne(file,) {
                return file.path === THE_TYPED_FIXTURE;
              },)
              .map(function reasonsOf(file,) {
                return file.reasons.join('; ',);
              },)
              .join('; ',),).toContain(THE_TYPED_FAKE_SIGN,);
          },
        },),

        it({
          name: 'refuses a file that runs real processes and calls this package nowhere, whatever it fakes',
          fn: async function refusesTheOneThatCallsNothing(): Promise<void> {
            /**
             Every file the fixture tree's walk refused.
             */
            const refused = await pluginVerificationsThatFakePiByHand({ root: fixture.path, },);
            /**
             What it said about the file that calls this package nowhere.
             */
            const reasons = refused
              .filter(function isTheOneThatCallsNothing(file,) {
                return file.path === THE_FILE_THAT_RUNS_REAL_PROCESSES;
              },)
              .map(function reasonsOf(file,) {
                return file.reasons.join('; ',);
              },)
              .join('; ',);
            expect(reasons,).toContain(PACKAGE_EVERY_VERIFICATION_CALLS,);
            expect(reasons,).not.toContain(THE_CAST_SIGN,);
          },
        },),

        it({
          name: 'admits a file that calls this package, in either plugin folder',
          fn: async function admitsTheMovedOnes(): Promise<void> {
            /**
             Every file the fixture tree's walk refused.
             */
            const refused = await pluginVerificationsThatFakePiByHand({ root: fixture.path, },);
            expect(refused.map(function pathOf(file,) {
              return file.path;
            },),).not.toContain(THE_SEARCH_FETCH_FIXTURE,);
            expect(refused.map(function pathOf(file,) {
              return file.path;
            },),).not.toContain(THE_CALLS_FIXTURE,);
          },
        },),
      ],
    },),

    //endregion What the walk refuses

    //region The signs themselves

    describe({
      name: fakingSignsInVerificationSource.name,
      children: [
        it({
          name: 'names both signs in one text, in the order the two fakes used them',
          fn: async function namesBothSigns(): Promise<void> {
            expect(fakingSignsInVerificationSource({
              source: `${A_FILE_THAT_CASTS_A_PARTIAL_FAKE}\n${A_FILE_THAT_DECLARES_ITS_OWN_FAKE}`,
            },),).toEqual([THE_CAST_SIGN, THE_TYPED_FAKE_SIGN,],);
          },
        },),

        it({
          name: 'names none in a text that calls this package',
          fn: async function namesNone(): Promise<void> {
            expect(fakingSignsInVerificationSource({ source: A_FILE_THAT_CALLS_THE_PACKAGE, },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The signs themselves

    //region This checkout

    describe({
      name: 'the plugin verifications of this checkout',
      children: [
        it({
          name: 'names no verification that fakes Pi by hand or calls nothing here',
          fn: async function refusesNone(): Promise<void> {
            /**
             Every verification file of this checkout the walk refused.
             */
            const refused = await pluginVerificationsThatFakePiByHand({ root: REPOSITORY_ROOT, },);
            expect(refused,).toEqual([],);
          },
        },),

        it({
          name: 'walks a verification in each folder that holds plugins, the one that runs real sessions among them',
          fn: async function walksBothFolders(): Promise<void> {
            /**
             Every verification file of this checkout.
             */
            const paths = await pluginVerificationFiles({ root: REPOSITORY_ROOT, },);
            expect(paths.length,).toBeGreaterThan(0,);
            expect(paths,).toContain(A_REAL_SESSIONS_VERIFICATION,);
            expect(paths.some(function isUnderThePlugins(path,) {
              return path.startsWith('package/pi-plugin/',);
            },),).toBe(true,);
            expect(paths.some(function isUnderSearchFetch(path,) {
              return path.startsWith('package/search-fetch/pi-plugin/',);
            },),).toBe(true,);
            expect(paths.filter(function isNotAPluginVerification(path,) {
              return !A_PLUGIN_VERIFICATION_PATH.test(path,);
            },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion This checkout
  ],
},);
