/**
 Checks the decision itself: what a dispatch request names, which changed paths reach every platform, and what a run
 therefore builds.

 The rule is the owner's decision of 2026-12-06
 (`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`, round two, "Touched only"). The
 decision is read from the built entry point (`../dist/final/node/testing.mjs`), which is the artifact the workflow's step
 programs import, so a branch whose selection disagrees with this file fails here.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  decide,
  EVERY_PLATFORM_REQUEST,
  parseRequest,
  PLATFORM_INPUTS,
  PLATFORMS,
  type Platform,
  quotedValueAfter,
  type ReleasePlan,
  ReleasePlatformRequestError,
  SHARED_INPUTS,
  sharedInputsTouchedBy,
  platformsTouchedBy,
  tableNameOf,
  UNUSED_LEG_RUNNER,
  wideningsOf,
} from '../dist/final/node/testing-music-player-release.mjs';

//region Shared inputs of these tests

/**
 The version every release file name of these tests carries.
 */
const VERSION = '0.1.15';

/**
 Every identifier the table holds, in the release's order.
 */
const IDS = PLATFORMS.map(function idOf(platform: Platform,): string {
  return platform.id;
},);

/**
 The repository's root, where the paths of the inputs start.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Folders of this repository a crate is built from: its own and those of its path dependencies, theirs included.

 A dependency only tests use is left out, as no release is built from it.

 @param app - The app's crate folder, from the repository's root

 @returns the folders, the app's own first

 @example
 ```ts
 const folders = await foldersBuiltInto('package/music-player/desktop-app',);
 ```
 */
async function foldersBuiltInto(app: string,): Promise<readonly string[]> {
  /**
   Folders found so far. The loop also visits those added while it runs.
   */
  const found = new Set<string>([app,],);
  for (const folder of found) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a manifest names the next ones to read
    const manifest = await readFile(
      join(
        repositoryRoot,
        folder,
        'Cargo.toml',
      ),
      'utf8',
    );
    /**
     The table the current line sits in, or an empty string before the first one.
     */
    let table = '';
    for (const line of manifest.split('\n',)) {
      if (line.startsWith('[',)) table = tableNameOf(line,);
      if (table === 'dev-dependencies') continue;
      /**
       The path this line names, or an empty string when it names none.
       */
      const path = quotedValueAfter({
        line,
        key: 'path',
      },);
      if (path.startsWith('../',))
        found.add(posix.join(folder, path,),);
    }
  }
  return [...found,];
}

/**
 Decides a plan and returns the refusal it threw.

 @param options - The request, the dry-run flag, whether the run is on `main`, and the changed paths

 @returns the refusal

 @example
 ```ts
 const refusal = refusalOf({ request: ['android',], dryRun: false, onMain: true, changedPaths: [], },);
 ```
 */
function refusalOf(
  options: {
    readonly request: readonly string[];
    readonly dryRun: boolean;
    readonly onMain: boolean;
    readonly changedPaths: readonly string[];
  },
): unknown {
  try {
    decide({ ...options, version: VERSION, },);
  }
  catch (error) {
    return error;
  }
  throw new Error('The decision accepted a request it should have refused.',);
}

/**
 Decides a plan for a dry run on a branch of `main`.

 @param request - The platform identifiers the request named
 @param changedPaths - Every path the branch changed against `main`

 @returns the plan

 @example
 ```ts
 const plan = planOf({ request: ['android',], changedPaths: [], },);
 ```
 */
function planOf(
  {
    request,
    changedPaths,
  }: {
    readonly request: readonly string[];
    readonly changedPaths: readonly string[];
  },
): ReleasePlan {
  return decide({
    request,
    dryRun: true,
    onMain: false,
    changedPaths,
    version: VERSION,
  },);
}

//endregion Shared inputs of these tests

await describe({
  name: 'music-player release selection',
  children: [
    //region The request

    describe({
      name: parseRequest.name,
      children: [
        it({
          name: `returns every platform for "${EVERY_PLATFORM_REQUEST}"`,
          fn: async function everyPlatform() {
            expect(parseRequest(EVERY_PLATFORM_REQUEST,),).toEqual(IDS,);
          },
        },),
        it({
          name: 'keeps the words in the order they were written, without repeats',
          fn: async function keepsOrder() {
            expect(parseRequest('android, linux-x64,android',),).toEqual(['android', 'linux-x64',],);
          },
        },),
        it({
          name: 'ignores spacing and letter case a person types',
          fn: async function ignoresSpacing() {
            expect(parseRequest('  Windows-X64  ',),).toEqual(['windows-x64',],);
          },
        },),
        it({
          name: 'refuses an empty list rather than build nothing',
          fn: async function refusesEmpty() {
            expect(function blanks() {
              return parseRequest(' , , ',);
            },).toThrow('The platforms input is empty.',);
            expect(function nothing() {
              return parseRequest('',);
            },).toThrow('The platforms input is empty.',);
          },
        },),
        it({
          name: 'refuses a name the workflow does not build, so a misspelt platform cannot pass in a dry run',
          fn: async function refusesUnknown() {
            expect(function typo() {
              return parseRequest('linux-x64,macos-x64',);
            },).toThrow('The platforms input names "macos-x64", which this workflow does not build.',);
          },
        },),
        it({
          name: 'refuses "all" mixed with other names',
          fn: async function refusesMixed() {
            expect(function mixed() {
              return parseRequest('all,android',);
            },).toThrow('mixes "all" with other names',);
          },
        },),
      ],
    },),

    //endregion The request

    //region What a change reaches

    describe({
      name: 'the changed paths',
      children: [
        it({
          name: 'has a platform input list for every platform, so no platform silently has none',
          fn: async function everyPlatformHasInputs() {
            for (const id of IDS) {
              expect(PLATFORM_INPUTS[id],).toBeDefined();
              expect(PLATFORM_INPUTS[id]?.length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'reaches the desktop and Alpine platforms for a desktop source file, and not the Android one',
          fn: async function desktopOnly() {
            expect(platformsTouchedBy(['package/music-player/desktop-app/src/main.rs',],),)
              .toEqual([
                'linux-x64',
                'linux-arm64',
                'macos-arm64',
                'windows-x64',
                'windows-x64-gnu',
                'windows-arm64',
                'linux-musl-x64',
                'linux-musl-arm64',
                'linux-flatpak-x64',
              ],);
          },
        },),
        it({
          name: 'reaches Android for the desktop window file, its embedded icon and the generator its build runs',
          fn: async function androidReadsTheSlintFiles() {
            for (const path of [
              'package/music-player/desktop-app/ui/app_window.slint',
              'package/music-player/desktop-app/asset/icon.svg',
              'package/compose-from-slint/cli/src/main.rs',
              'package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt',
            ]) expect(platformsTouchedBy([path,],),).toContain('android',);
          },
        },),
        it({
          name: 'reaches the Flatpak alone for what only its tests inside the runtime read',
          fn: async function flatpakTestsOnly() {
            expect(platformsTouchedBy(['package/starting-and-watching-programs/core-rust/src/lib.rs',],),)
              .toEqual(['linux-flatpak-x64',],);
          },
        },),
        it({
          name: 'reaches every platform for every shared Rust library',
          fn: async function sharedCore() {
            expect(platformsTouchedBy(['package/music-player/search-core/src/lib.rs',],),)
              .toEqual(IDS,);
            expect(platformsTouchedBy(['package/music-player/truepeak-core/src/lib.rs',],),)
              .toEqual(IDS,);
            expect(platformsTouchedBy(['package/music-player/paired-text/src/lib.rs',],),)
              .toEqual(IDS,);
            expect(platformsTouchedBy(['package/music-player/sound-output-recovery/src/lib.rs',],),)
              .toEqual(IDS,);
          },
        },),
        it({
          name: 'reaches every desktop platform and not Android for the desktop notification crate',
          fn: async function desktopNotification() {
            expect(platformsTouchedBy(['package/desktop-notification/core-rust/src/lib.rs',],),)
              .toEqual(IDS.filter(function onDesktop(id: string,): boolean {
                return id !== 'android';
              },),);
          },
        },),
        ...([
          ['package/music-player/desktop-app', 'linux-x64',],
          ['package/music-player/android-app/rust', 'android',],
        ] as const).map(function builtFrom([app, platform,],) {
          return it({
            name: `reaches ${platform} for every crate of this repository that ${app} is built from`,
            fn: async function everyCrate() {
              /**
               Every crate folder of the app.
               */
              const folders = await foldersBuiltInto(app,);
              expect(folders.length,).toBeGreaterThan(1,);
              expect(folders.filter(function isMissed(folder,): boolean {
                return !platformsTouchedBy([`${folder}/src/lib.rs`,],).includes(platform,);
              },),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'reaches no platform for a document',
          fn: async function noPlatform() {
            expect(platformsTouchedBy(['doc/runbook/release-the-music-player.md',],),).toEqual([],);
          },
        },),
        ...([
          ['chromapm.lock.json',],
          ['pnpm-lock.yaml',],
          ['pnpm-workspace.yaml',],
          ['package.json',],
          ['rust-catalog.toml',],
          ['.cargo/config.toml',],
          ['.github/workflows/music-player-release.yml',],
          ['.github/actions/pants-setup/action.yml',],
          ['package/monorepo-task/core-exec/src/music-player-release-plan.ts',],
        ] as const).map(function shared([path,]: readonly [string,]) {
          return it({
            name: `counts ${path} as a shared input, which reaches every platform`,
            fn: async function sharedInput() {
              expect(sharedInputsTouchedBy([path,],),).toHaveLength(1,);
            },
          },);
        },),
        it({
          name: 'counts no shared input for a path that is not one',
          fn: async function notShared() {
            expect(sharedInputsTouchedBy(['package/linter/monochromatic-lint/src/main.rs',],),).toEqual([],);
          },
        },),
        it({
          name: 'leaves a package\'s own cargo settings to the platform inputs, which reach the desktop builds and not the Android one',
          fn: async function nestedCargoSettings() {
            const nested = 'package/music-player/desktop-app/.cargo/config.toml';
            expect(sharedInputsTouchedBy([nested,],),).toEqual([],);
            expect(platformsTouchedBy([nested,],),).toHaveLength(9,);
            expect(platformsTouchedBy([nested,],),).not.toContain('android',);
          },
        },),
        it({
          name: 'names the changed path that touched each shared input, so a log says what changed and not only which rule fired',
          fn: async function wideningNames() {
            expect(wideningsOf(['.cargo/config.toml', 'unrelated.md',],),).toEqual([
              {
                path: '.cargo/',
                reason: 'the cargo settings every Rust build reads',
                matched: ['.cargo/config.toml',],
              },
            ],);
          },
        },),
        it({
          name: 'covers every entry of the shared list with a matcher it can be found by',
          fn: async function sharedEntriesUsable() {
            for (const input of SHARED_INPUTS) {
              expect(['path', 'folder',],).toContain(input.match,);
              expect(input.reason.length,).toBeGreaterThan(0,);
            }
          },
        },),
        ...([
          ['package/music-player/desktop-app/Cargo.lock',],
          ['package/pnpm-shadow/cli/Cargo.lock',],
        ] as const).map(function ownLock([path,]: readonly [string,]) {
          return it({
            name: `leaves the lock file ${path} out of the shared inputs, so a Rust bump builds only what its own entry reaches`,
            fn: async function lockIsNotShared() {
              expect(sharedInputsTouchedBy([path,],),).toEqual([],);
            },
          },);
        },),
      ],
    },),

    //endregion What a change reaches

    //region The decision

    describe({
      name: decide.name,
      children: [
        it({
          name: 'builds what a branch dry run asks for when no shared input changed',
          fn: async function branchSubset() {
            const plan = planOf({ request: ['android',], changedPaths: ['doc/runbook/release-the-music-player.md',], },);
            expect(plan.selected,).toEqual(['android',],);
            expect(plan.widenedBy,).toEqual([],);
          },
        },),
        it({
          name: 'builds every platform on main, whose tree a release publishes',
          fn: async function onMain() {
            const plan = decide({
              request: ['android',],
              dryRun: true,
              onMain: true,
              changedPaths: [],
              version: VERSION,
            },);
            expect(plan.selected,).toEqual(IDS,);
            expect(plan.widenedBy,).toEqual([],);
          },
        },),
        it({
          name: 'builds every platform for a shared input, and records which ones changed',
          fn: async function widened() {
            const plan = planOf({ request: ['android',], changedPaths: ['pnpm-lock.yaml',], },);
            expect(plan.selected,).toEqual(IDS,);
            expect(plan.widenedBy.map(function pathOf(widening,) {
              return widening.path;
            },),).toEqual(['pnpm-lock.yaml',],);
          },
        },),
        it({
          name: 'leaves a real release to build every platform, and refuses one asked for a subset',
          fn: async function realRelease() {
            const every = decide({
              request: IDS,
              dryRun: false,
              onMain: true,
              changedPaths: [],
              version: VERSION,
            },);
            expect(every.selected,).toEqual(IDS,);
            expect(refusalOf({ request: ['android',], dryRun: false, onMain: true, changedPaths: [], },),)
              .toBeInstanceOf(ReleasePlatformRequestError,);
          },
        },),
        it({
          name: 'reports the platforms a change reaches that the run does not build',
          fn: async function notBuilt() {
            const plan = planOf({ request: ['linux-x64',], changedPaths: ['package/music-player/android-app/rust/src/lib.rs',], },);
            expect(plan.notBuilt,).toEqual(['android',],);
          },
        },),
        it({
          name: 'reports the changed paths no platform and no shared input is known to cover',
          fn: async function unclaimed() {
            const plan = planOf({ request: ['linux-x64',], changedPaths: ['package/linter/monochromatic-lint/src/main.rs',], },);
            expect(plan.unclaimed,).toEqual(['package/linter/monochromatic-lint/src/main.rs',],);
          },
        },),
        it({
          name: 'never publishes an empty matrix, and names the runner of the leg a skipped job carries',
          fn: async function placeholderLegs() {
            const plan = planOf({ request: ['android',], changedPaths: [], },);
            expect(plan.matrices.desktop,).toEqual([{ runner: UNUSED_LEG_RUNNER, },],);
          },
        },),
        it({
          name: 'switches on the jobs of the platforms it builds and no other',
          fn: async function jobSwitches() {
            const plan = planOf({ request: ['windows-arm64', 'linux-musl-x64',], changedPaths: [], },);
            expect(plan.jobs,).toEqual({
              'build-linux-x64': false,
              'build-desktop': true,
              'build-flatpak': false,
              'build-android': false,
            },);
          },
        },),
        it({
          name: 'switches on the Flatpak job and the desktop notices, and no desktop job, for the Flatpak alone',
          fn: async function flatpakAlone() {
            const plan = planOf({ request: ['linux-flatpak-x64',], changedPaths: [], },);
            expect(plan.jobs,).toEqual({
              'build-linux-x64': false,
              'build-desktop': false,
              'build-flatpak': true,
              'build-android': false,
            },);
            expect(plan.desktopNotices,).toBe(true,);
            expect(planOf({ request: ['android',], changedPaths: [], },).desktopNotices,).toBe(false,);
          },
        },),
        it({
          name: 'promises the release files of the platforms it builds',
          fn: async function releaseFiles() {
            const plan = planOf({ request: ['android',], changedPaths: [], },);
            expect(plan.releaseFiles,).toEqual([
              'music-player-0.1.15-android-arm64-v8a.apk',
              'music-player-0.1.15-android-third-party-licenses.txt',
              'music-player-0.1.15-android-x86_64.apk',
            ],);
          },
        },),
      ],
    },),

    //endregion The decision
  ],
},);
