/**
 When the Android app's checks start: on the app, the crates its native library is built from, its toolchain, and the
 programs of its own job, and on nothing else. The daily run starts them whatever changed.

 The coverage is read against the manifests the repository tracks, read from the repository root: the check chooser's
 own reader takes its working directory for the root, and a test file runs from its package folder.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  anyPathMatches,
  CHECK_CATALOGUE,
  coverageOf,
  manifestGraphOf,
  patternsOfCheck,
  runProgram,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The folder of the job's programs, relative to the repository root.
 */
const PROGRAM_FOLDER = 'package/monorepo-task/core-exec/src/';

/**
 The programs the job's steps run: its three own steps, the tool setup action's, and the one `test.unit` starts.
 */
const JOB_PROGRAMS: readonly string[] = [
  'ci-push-checks-android-app-checks.ts',
  'ci-push-checks-android-app-gradle-build-cache.ts',
  'ci-push-checks-android-app-rust-key.ts',
  'ci-push-checks-android-app-toolchain.ts',
  'repo-tools-setup.ts',
  'root-unit-test-discovery.ts',
];

/**
 The check under test.

 @returns the catalogue's Android app check

 @throws {@link Error} When the catalogue holds none, which would make every case below vacuous

 @example
 ```ts
 androidAppCheck().job;
 ```
 */
function androidAppCheck(): PushCheck {
  /**
   The catalogue's entry.
   */
  const check = CHECK_CATALOGUE.find(function isAndroidApp(candidate: PushCheck,): boolean {
    return candidate.id === 'music-player-android-app';
  },);
  if (check === undefined) throw new Error('the catalogue holds no music-player-android-app check',);
  return check;
}

/**
 Every package and crate manifest the repository tracks.
 */
const MANIFEST_PATHS = (await runProgram({
  program: 'git',
  args: ['-C', REPOSITORY_ROOT, 'ls-files', '--', EXCLUDE_GAMES, ':(glob)package/**/package.json', ':(glob)package/**/Cargo.toml',],
},)).stdout
  .split('\n',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },);

/**
 The dependency graph over them.
 */
const GRAPH = manifestGraphOf(
  await Promise.all(MANIFEST_PATHS.map(async function manifestOf(path: string,) {
    return {
      path,
      text: await readFile(
        `${REPOSITORY_ROOT}${path}`,
        'utf8',
      ),
    };
  },),),
);

/**
 Whether a change to one path starts the check.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 starts('package/music-player/android-app/BUILD'); // true
 ```
 */
function starts(path: string,): boolean {
  return coverageOf({
    check: androidAppCheck(),
    changed: {
      start: 'a-commit',
      paths: new Set([path,],),
    },
    graph: GRAPH,
  },)
    .changeCount > 0;
}

/**
 The catalogue's compose-from-slint Kotlin tests check.

 @returns the check

 @throws {@link Error} When the catalogue holds none

 @example
 ```ts
 composeFromSlintCheck().job;
 ```
 */
function composeFromSlintCheck(): PushCheck {
  /**
   The catalogue's entry.
   */
  const check = CHECK_CATALOGUE.find(function isComposeFromSlint(candidate: PushCheck,): boolean {
    return candidate.id === 'compose-from-slint-kotlin-tests';
  },);
  if (check === undefined) throw new Error('the catalogue holds no compose-from-slint-kotlin-tests check',);
  return check;
}

/**
 Whether a change to one path starts the compose-from-slint Kotlin tests check.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 startsComposeFromSlint('package/compose-from-slint/cli/src/main.rs'); // true
 ```
 */
function startsComposeFromSlint(path: string,): boolean {
  return coverageOf({
    check: composeFromSlintCheck(),
    changed: {
      start: 'a-commit',
      paths: new Set([path,],),
    },
    graph: GRAPH,
  },)
    .changeCount > 0;
}

/**
 Each crate folder the app's native manifest names by a relative path.

 @returns each folder below the repository root

 @example
 ```ts
 crateFoldersOfTheNativeManifest();
 ```
 */
function crateFoldersOfTheNativeManifest(): readonly string[] {
  /**
   The native crate's manifest.
   */
  const manifest = readFileSync(
    `${REPOSITORY_ROOT}package/music-player/android-app/rust/Cargo.toml`,
    'utf8',
  );
  /**
   The crate's folder, which its relative paths start from.
   */
  const from = new URL('package/music-player/android-app/rust/', 'file:///',);
  return manifest.split('path = "../',)
    .slice(1,)
    .map(function folderOf(rest: string,): string {
      return new URL(`../${rest.slice(
        0,
        rest.indexOf('"',),
      )}/`, from,)
        .pathname
        .slice(1,);
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'what starts the Android app check',
      children: [
        it({
          name: 'starts on the app, and on each crate its native library is built from, found through the manifest below the package folder',
          fn: async () => {
            /**
             The crate folders the native manifest names.
             */
            const crates = crateFoldersOfTheNativeManifest();
            expect(crates.length,).toBeGreaterThan(0,);
            expect(crates,).toContain('package/music-player/truepeak-core/',);
            expect(starts('package/music-player/android-app/app/src/main/AndroidManifest.xml',),).toBe(true,);
            expect(crates.filter(function isMissed(folder: string,): boolean {
              return !starts(`${folder}src/lib.rs`,);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'starts on the version its build reads, detekt\'s rules and the toolchain',
          fn: async () => {
            for (const path of [
              'package/music-player/desktop-app/Cargo.toml',
              'package/music-player/desktop-app/ui/app_window.slint',
              'package/music-player/desktop-app/asset/icon.svg',
              'package/compose-from-slint/cli/src/main.rs',
              'package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt',
              'package/linter/kotlin/detekt.yml',
              'chromapm.lock.json',
              'chromapm.plan.jsonc',
              'clippy.toml',
              '.cargo/config.toml',
              '.github/workflows/push-checks.yml',
              '.github/actions/pants-setup/action.yml',
              'package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: true, },);
          },
        },),
        it({
          name: 'does not start on another package, another workflow, another check\'s program or a root file that builds nothing of the app',
          fn: async () => {
            for (const path of [
              'package/music-player/desktop-app/src/main.rs',
              'package/logger/core/src/index.ts',
              '.github/workflows/cargo-publish.yml',
              `${PROGRAM_FOLDER}ci-push-checks-oxlint-packages.ts`,
              `${PROGRAM_FOLDER}ci-push-checks-catalogue.data.ts`,
              `${PROGRAM_FOLDER}package-test-kinds-tasks.ts`,
              'oxlint.config.ts',
              'pnpm-lock.yaml',
              'README.md',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: false, },);
          },
        },),
        it({
          name: 'leaves every check on the shared inputs but those of its own job and the Rust checks with jobs of their own',
          fn: async () => {
            expect(CHECK_CATALOGUE.filter(function replacesShared(check: PushCheck,): boolean {
              return check.sharedInputs !== undefined;
            },)
              .map(function idOf(check: PushCheck,): string {
                return check.id;
              },),).toStrictEqual([
                'closure-rust',
                'compose-from-slint-kotlin-tests',
                'linter-kotlin',
                'music-player-android-app',
                'music-player-android-device-tests',
                'music-player-desktop-e2e',
                'music-player-desktop-sound',
                'music-player-desktop-tests',
                'oxlint-packages',
                'rust-lint',
                'windows-crate-tests',
                'windows-firewall-tests',
              ],);
          },
        },),
        it({
          name: 'starts on every module the programs of its job import, however far down',
          fn: async () => {
            /**
             The programs' modules still to read.
             */
            const pending = [...JOB_PROGRAMS,];
            /**
             The modules read.
             */
            const read = new Set<string>();
            /**
             The module names of the folder, which tells a sibling import from any other.
             */
            const siblings = new Set(readdirSync(`${REPOSITORY_ROOT}${PROGRAM_FOLDER}`,),);
            while (pending.length > 0) {
              /**
               The module being read.
               */
              const name = pending.pop() ?? '';
              if (read.has(name,)) continue;
              read.add(name,);
              for (const part of readFileSync(
                `${REPOSITORY_ROOT}${PROGRAM_FOLDER}${name}`,
                'utf8',
              ).split("from './",)
                .slice(1,)) {
                /**
                 The imported module's file name.
                 */
                const imported = part.slice(
                  0,
                  part.indexOf("'",),
                );
                if (siblings.has(imported,)) pending.push(imported,);
              }
            }
            /**
             The patterns the check reads.
             */
            const patterns = patternsOfCheck({
              check: androidAppCheck(),
              graph: GRAPH,
            },);
            expect(read.size,).toBeGreaterThan(JOB_PROGRAMS.length,);
            expect([...read,].filter(function isMissed(name: string,): boolean {
              return !anyPathMatches({
                path: `${PROGRAM_FOLDER}${name}`,
                patterns,
              },);
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'what starts the compose-from-slint Kotlin tests',
      children: [
        it({
          name: 'starts on the generator, its support code, its examples, the compile-test suite and the player\'s .slint files',
          fn: async () => {
            for (const path of [
              'package/compose-from-slint/cli/src/main.rs',
              'package/compose-from-slint/cli/example/open_pill.slint',
              'package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt',
              'package/compose-from-slint/compile-test/app/src/test/kotlin/dev/monochromatic/composeslints/GeneratedPlayerScreensCompileTest.kt',
              'package/music-player/desktop-app/ui/app_window.slint',
            ]) expect({ path, starts: startsComposeFromSlint(path,), },).toStrictEqual({ path, starts: true, },);
          },
        },),
        it({
          name: 'starts on every module its step imports, however far down',
          fn: async () => {
            const pending = ['ci-push-checks-check-tasks.ts',];
            const read = new Set<string>();
            const siblings = new Set(readdirSync(`${REPOSITORY_ROOT}${PROGRAM_FOLDER}`,),);
            while (pending.length > 0) {
              const name = pending.pop() ?? '';
              if (read.has(name,)) continue;
              read.add(name,);
              for (const part of readFileSync(
                `${REPOSITORY_ROOT}${PROGRAM_FOLDER}${name}`,
                'utf8',
              ).split("from './",)
                .slice(1,)) {
                const imported = part.slice(
                  0,
                  part.indexOf("'",),
                );
                if (siblings.has(imported,)) pending.push(imported,);
              }
            }
            expect(read.size,).toBeGreaterThan(1,);
            expect([...read,].filter(function isMissed(name: string,): boolean {
              return !startsComposeFromSlint(`${PROGRAM_FOLDER}${name}`,);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'does not start for a change of the app alone',
          fn: async () => {
            for (const path of [
              'package/music-player/android-app/BUILD',
              'package/music-player/android-app/app/src/main/AndroidManifest.xml',
              'package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt',
            ]) expect({ path, starts: startsComposeFromSlint(path,), },).toStrictEqual({ path, starts: false, },);
          },
        },),
      ],
    },),
  ],
},);
