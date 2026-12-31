/**
 When the Kotlin linter's tests start: on everything they open, much of it outside the linter's package, and on what builds
 or runs their job.

 The coverage is read against this checkout's tracked files, from the repository root: a test file runs from its package
 folder.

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
 The folder of the job's programs, relative to the repository root.
 */
const PROGRAM_FOLDER = 'package/monorepo-task/core-exec/src/';

/**
 The check under test.

 @returns the catalogue's Kotlin linter check

 @throws {@link Error} When the catalogue holds none, which would make every case below vacuous

 @example
 ```ts
 linterCheck().job;
 ```
 */
function linterCheck(): PushCheck {
  /**
   The catalogue's entry.
   */
  const check = CHECK_CATALOGUE.find(function isLinter(candidate: PushCheck,): boolean {
    return candidate.id === 'linter-kotlin';
  },);
  if (check === undefined) throw new Error('the catalogue holds no linter-kotlin check',);
  return check;
}

/**
 Whether a change to one path starts the check. No pattern of the check names a package folder with dependencies, so an
 empty dependency graph answers as the repository's own would.

 @param path - the changed path

 @returns whether the check reads it

 @example
 ```ts
 starts('.idea/kotlinc.xml'); // true
 ```
 */
function starts(path: string,): boolean {
  return coverageOf({
    check: linterCheck(),
    changed: {
      start: 'a-commit',
      paths: new Set([path,],),
    },
    graph: manifestGraphOf([],),
  },)
    .changeCount > 0;
}

/**
 Every package `BUILD` file the repository tracks.
 */
const BUILD_FILES = (await runProgram({
  program: 'git',
  args: ['-C', REPOSITORY_ROOT, 'ls-files', '--', EXCLUDE_GAMES, ':(glob)package/*/*/BUILD',],
},)).stdout
  .split('\n',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },);

await describe({
  name: '',
  children: [
    describe({
      name: 'what starts the Kotlin linter\'s tests',
      children: [
        it({
          name: 'starts on the linter, on what its tests open outside it, and on what builds its job',
          fn: async () => {
            for (const path of [
              'package/linter/kotlin/src/main/kotlin/dev/monochromatic/detekt/RequireKDoc.kt',
              'package/linter/kotlin/gradle.properties',
              'package/linter/kotlin/BUILD',
              '.idea/kotlinc.xml',
              'package/music-player/android-app/BUILD',
              'package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt',
              'package/music-player/android-app/uncovered/Stray.kt',
              'package/a-new/package/src/main/kotlin/Stray.kt',
              'chromapm.lock.json',
              '.github/workflows/push-checks.yml',
              `${PROGRAM_FOLDER}ci-push-checks-linter-kotlin-logic.ts`,
              `${PROGRAM_FOLDER}ci-push-checks-android-app-toolchain.ts`,
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: true, },);
          },
        },),
        it({
          name: 'does not start on what no test opens: another package\'s BUILD or TypeScript, the app\'s resources, another workflow or a lock of another language',
          fn: async () => {
            for (const path of [
              'package/logger/core/BUILD',
              'package/logger/core/src/index.ts',
              'package/music-player/android-app/app/src/main/AndroidManifest.xml',
              '.github/workflows/cargo-publish.yml',
              'pnpm-lock.yaml',
              'README.md',
            ]) expect({ path, starts: starts(path,), },).toStrictEqual({ path, starts: false, },);
          },
        },),
        it({
          name: 'starts on the BUILD file of every package that runs detekt, which its coverage test reads',
          fn: async () => {
            /**
             The `BUILD` files the coverage test examines: those that name the detekt task.
             */
            const detekt = BUILD_FILES.filter(function runsDetekt(path: string,): boolean {
              return readFileSync(
                `${REPOSITORY_ROOT}${path}`,
                'utf8',
              ).includes('detektCheck',);
            },);
            expect(detekt,).toContain('package/linter/kotlin/BUILD',);
            expect(detekt,).toContain('package/music-player/android-app/BUILD',);
            // A package listed here runs detekt and is missing from the check's `reads`.
            expect(detekt.filter(function isMissed(path: string,): boolean {
              return !starts(path,);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'starts on every module its step imports, however far down',
          fn: async () => {
            /**
             The modules still to read.
             */
            const pending = ['ci-push-checks-linter-kotlin.ts',];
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
            expect(read.size,).toBeGreaterThan(1,);
            expect([...read,].filter(function isMissed(name: string,): boolean {
              return !starts(`${PROGRAM_FOLDER}${name}`,);
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
