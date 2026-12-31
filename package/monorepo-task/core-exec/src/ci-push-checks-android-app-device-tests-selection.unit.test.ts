/**
 When the Android app's device tests check starts: on the app, the crates its native library is built from, its
 toolchain and the job's own programs, and on nothing else. The daily run starts it whatever changed.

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
import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  CHECK_CATALOGUE,
  coverageOf,
  manifestGraphOf,
  runProgram,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The id of the check under test.
 */
const CHECK_ID = 'music-player-android-device-tests';

/**
 The device tests check.

 @returns the catalogue's device tests check

 @throws {@link Error} When the catalogue holds none, which would make every case below vacuous

 @example
 ```ts
 deviceTestsCheck().job;
 ```
 */
function deviceTestsCheck(): PushCheck {
  /**
   The catalogue's entry.
   */
  const check = CHECK_CATALOGUE.find(function isDeviceTests(candidate: PushCheck,): boolean {
    return candidate.id === CHECK_ID;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${CHECK_ID} check`,);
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
 Whether a change to one path starts the device tests check.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 starts('package/music-player/android-app/app/src/main/AndroidManifest.xml'); // true
 ```
 */
function starts(path: string,): boolean {
  return coverageOf({
    check: deviceTestsCheck(),
    changed: {
      start: 'a-commit',
      paths: new Set([path,],),
    },
    graph: GRAPH,
  },)
    .changeCount > 0;
}

await describe({
  name: '',
  children: [
    describe({
      name: 'what starts the Android app\'s device tests check',
      children: [
        it({
          name: 'starts on the app, its native crate and the toolchain that builds both APKs',
          fn: async () => {
            for (const path of [
              'package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt',
              'package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/NativeBridgeTest.kt',
              'package/music-player/android-app/rust/src/lib.rs',
              'package/music-player/desktop-app/Cargo.toml',
              'chromapm.lock.json',
              '.github/workflows/push-checks.yml',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: true, },);
          },
        },),
        it({
          name: 'does not start on another package, another workflow, another check\'s program or a root file the app does not read',
          fn: async () => {
            for (const path of [
              'package/music-player/desktop-app/src/main.rs',
              'package/logger/core/src/index.ts',
              '.github/workflows/cargo-publish.yml',
              'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-packages.ts',
              'oxlint.config.ts',
              'README.md',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: false, },);
          },
        },),
        it({
          name: 'runs the full instrumented suite in a job of its own',
          fn: async () => {
            /**
             The device tests check.
             */
            const check = deviceTestsCheck();
            expect(check.job,).toBe('music-player-android-device-tests',);
            expect(check.platform,).toBe('linux',);
            expect(check.task,).toBe('//package/music-player/android-app:test:instrumented',);
          },
        },),
      ],
    },),
  ],
},);
