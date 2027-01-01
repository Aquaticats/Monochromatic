/**
 Tests for the Android app's Gradle build cache key, trimming of the local build cache folder, and the step program that
 prints the key and turns on the logging its entries are read from.

 The cache entry names are invented 32-character hexadecimal names, never a captured repository digest: the entry file
 names and the digest are what the case checks, not their content.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,
  gradleBuildCacheDigestOf,
  gradleBuildCacheDirectoryOf,
  gradleBuildCacheEntryNamesFileOf,
  gradleBuildCacheEntryNamesOf,
  gradleBuildCacheFileNamesOf,
  gradleBuildCacheKeyOf,
  gradleUserHomeOf,
  readGradleBuildCacheEntryNames,
  trimGradleBuildCacheToUses,
  writeGradleBuildCacheEntryNames,
  writeGradleBuildCacheLogging,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 A cache entry name of a stand-in Gradle task.
 */
const USED_ENTRY = '0123456789abcdef0123456789abcdef';

/**
 Another cache entry name of a stand-in Gradle task.
 */
const STALE_ENTRY = 'fedcba9876543210fedcba9876543210';

/**
 The cache entry name of the task whose output the build stores.
 */
const STORED_ENTRY = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';

/**
 A second cache entry name the build logs as loaded.
 */
const LOADED_ENTRY = 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';

/**
 A made-up cache family.
 */
const FAMILY = 'some-results-v1';

/**
 The message Gradle logs at info level for a task output it loads from the local build cache.
 */
const LOADED_LINE = `2026-12-26T10:00:00.000Z Loaded cache entry for task ':app:generateUniffiKotlin' with cache key ${LOADED_ENTRY}`;

/**
 The message Gradle logs at info level for a task output it stores in the local build cache.
 */
const STORED_LINE = `Stored cache entry for task ':app:buildHeadingHost' with cache key ${STORED_ENTRY}`;

await describe({
  name: 'the Android app Gradle build cache',
  children: [
    describe({
      name: gradleBuildCacheEntryNamesOf.name,
      children: [
        it({
          name: 'reads the cache entry names Gradle logs as loaded or stored, once each and sorted, and nothing from any other line',
          fn: async () => {
            expect(gradleBuildCacheEntryNamesOf({
              lines: [
                LOADED_LINE,
                STORED_LINE,
                LOADED_LINE,
                '> Task :app:testDebugUnitTest',
                'Loaded cache entry for task \':app:x\' with cache key not-a-cache-key',
              ],
            },),).toStrictEqual([
              STORED_ENTRY,
              LOADED_ENTRY,
            ].toSorted(),);
          },
        },),
        it({
          name: 'reads no entry name from a line that names a task without a cache key',
          fn: async () => {
            expect(gradleBuildCacheEntryNamesOf({
              lines: [
                "Loaded cache entry for task ':app:x'",
                "Stored cache entry for task ':app:x'",
              ],
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: gradleBuildCacheDigestOf.name,
      children: [
        it({
          name: 'hashes the sorted file names, so another order is the same digest and another name is a new one',
          fn: async () => {
            expect(gradleBuildCacheDigestOf({ fileNames: ['a', 'b',], },),).toBe('7e18f737311b2dc3b2f269dd78396b0351f14fb66efa879f768cb23181883c78',);
            expect(gradleBuildCacheDigestOf({ fileNames: ['b', 'a',], },),).toBe(gradleBuildCacheDigestOf({ fileNames: ['a', 'b',], },),);
            expect(gradleBuildCacheDigestOf({ fileNames: ['a', 'b', 'c',], },),).not.toBe(gradleBuildCacheDigestOf({ fileNames: ['a', 'b',], },),);
          },
        },),
      ],
    },),
    describe({
      name: gradleBuildCacheKeyOf.name,
      children: [
        it({
          name: 'puts the family and the runner system and architecture before the digest of the file names, and needs all three',
          fn: async () => {
            /**
             A digest of two file names.
             */
            const digest = gradleBuildCacheDigestOf({ fileNames: ['a', 'b',], },);
            expect(gradleBuildCacheKeyOf({
              family: FAMILY,
              os: 'Linux',
              arch: 'X64',
              fileNames: ['b', 'a',],
            },),).toBe(`${FAMILY}-Linux-X64-${digest}`,);
            expect(gradleBuildCacheKeyOf({
              family: FAMILY,
              os: 'Linux',
              arch: 'X64',
              fileNames: ['a', 'b', 'c',],
            },),).not.toBe(`${FAMILY}-Linux-X64-${digest}`,);
            for (const missing of [{ os: '', }, { arch: '', }, { family: '', },]) {
              expect(() => gradleBuildCacheKeyOf({
                family: FAMILY,
                os: 'Linux',
                arch: 'X64',
                fileNames: ['a',],
                ...missing,
              },),).toThrow('are all needed',);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'the Gradle user home and cache folder paths',
      children: [
        it({
          name: 'takes GRADLE_USER_HOME when set, else HOME\'s .gradle folder, and puts build-cache-1 below caches',
          fn: async () => {
            expect(gradleUserHomeOf({ environment: { HOME: '/home/runner', }, },),).toBe('/home/runner/.gradle',);
            expect(gradleUserHomeOf({
              environment: {
                HOME: '/home/runner',
                GRADLE_USER_HOME: '/work/gradle',
              },
            },),).toBe('/work/gradle',);
            expect(gradleBuildCacheDirectoryOf({ environment: { HOME: '/home/runner', }, },),)
              .toBe('/home/runner/.gradle/caches/build-cache-1',);
            expect(gradleBuildCacheEntryNamesFileOf({ environment: { RUNNER_TEMP: '/tmp/runner', }, },),)
              .toBe(`/tmp/runner/${GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME}`,);
            expect(() => gradleBuildCacheEntryNamesFileOf({ environment: {}, },),).toThrow('RUNNER_TEMP is not set',);
            expect(() => gradleUserHomeOf({ environment: {}, },),).toThrow('GRADLE_USER_HOME nor HOME',);
          },
        },),
      ],
    },),
    describe({
      name: trimGradleBuildCacheToUses.name,
      children: [
        it({
          name: 'removes the entries the build did not use or write and keeps the metadata files, with the sizes it reports',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'gradle-build-cache-', },);
            /**
             The stand-in local build cache folder.
             */
            const cache = join(directory.path, 'build-cache-1',);
            await mkdir(cache, { recursive: true, },);
            await Promise.all([
              writeFile(join(cache, USED_ENTRY,), 'used',),
              writeFile(join(cache, STALE_ENTRY,), 'stale',),
              writeFile(join(cache, 'gc.properties',), '',),
              writeFile(join(cache, 'build-cache-1.lock',), '',),
              writeFile(join(cache, `${STALE_ENTRY}-1.part`,), 'part',),
            ],);
            /**
             What trimming left.
             */
            const trimmed = await trimGradleBuildCacheToUses({
              directory: cache,
              entryNames: [USED_ENTRY,],
            },);
            expect(trimmed,).toStrictEqual({
              kept: [
                'build-cache-1.lock',
                'gc.properties',
                USED_ENTRY,
              ].toSorted(),
              removed: [
                `${STALE_ENTRY}-1.part`,
                STALE_ENTRY,
              ].toSorted(),
              keptBytes: 4,
              removedBytes: 9,
            },);
            expect((await readdir(cache,)).toSorted(),).toStrictEqual([
              'build-cache-1.lock',
              'gc.properties',
              USED_ENTRY,
            ].toSorted(),);
          },
        },),
      ],
    },),
    describe({
      name: 'the cache entry names file and folder listing',
      children: [
        it({
          name: 'writes the valid entry names once each in sorted order, reads them back, and refuses a line that names no entry',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'gradle-build-cache-names-', },);
            /**
             The stand-in names file.
             */
            const path = join(directory.path, GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,);
            await writeGradleBuildCacheEntryNames({
              path,
              entryNames: [
                STORED_ENTRY,
                USED_ENTRY,
                STORED_ENTRY,
                'not-a-cache-entry-name',
              ],
            },);
            expect(await readFile(path, 'utf8',),).toBe(`${[STORED_ENTRY, USED_ENTRY,].toSorted().join('\n',)}\n`,);
            expect(await readGradleBuildCacheEntryNames({ path, },),).toStrictEqual([STORED_ENTRY, USED_ENTRY,].toSorted(),);
            await writeFile(path, 'not-a-cache-entry-name\n', 'utf8',);
            await expect(readGradleBuildCacheEntryNames({ path, },),).rejects.toThrow('no Gradle cache entry name',);
          },
        },),
        it({
          name: 'lists only the files of the build cache folder, sorted',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'gradle-build-cache-files-', },);
            await mkdir(join(directory.path, 'nested',), { recursive: true, },);
            await Promise.all([
              writeFile(join(directory.path, STORED_ENTRY,), '',),
              writeFile(join(directory.path, USED_ENTRY,), '',),
            ],);
            expect(await gradleBuildCacheFileNamesOf({ directory: directory.path, },),)
              .toStrictEqual([STORED_ENTRY, USED_ENTRY,].toSorted(),);
          },
        },),
      ],
    },),
    describe({
      name: writeGradleBuildCacheLogging.name,
      children: [
        it({
          name: 'writes org.gradle.logging.level=info, keeps other properties, replaces another level and adds no second line',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'gradle-build-cache-logging-', },);
            /**
             The stand-in Gradle user home.
             */
            const home = join(directory.path, 'gradle',);
            /**
             The properties file the function writes.
             */
            const path = await writeGradleBuildCacheLogging({ gradleUserHome: home, },);
            expect(path,).toBe(join(home, 'gradle.properties',),);
            expect(await readFile(path, 'utf8',),).toBe('org.gradle.logging.level=info\n',);
            await writeGradleBuildCacheLogging({ gradleUserHome: home, },);
            expect(await readFile(path, 'utf8',),).toBe('org.gradle.logging.level=info\n',);
            await writeFile(path, 'org.gradle.caching=true\norg.gradle.logging.level=debug\n', 'utf8',);
            await writeGradleBuildCacheLogging({ gradleUserHome: home, },);
            expect(await readFile(path, 'utf8',),).toBe('org.gradle.caching=true\norg.gradle.logging.level=info\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'the step program',
      children: [
        it({
          name: 'writes the runner\'s Gradle logging level in prepare mode',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The prepare step's run.
             */
            const run = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-gradle-build-cache.ts',
              args: ['prepare',],
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('Gradle build cache logging is set to info',);
            expect(await readFile(join(fixture.root, '.gradle', 'gradle.properties',), 'utf8',),)
              .toBe('org.gradle.logging.level=info\n',);
          },
        },),
        it({
          name: 'trims the cache folder, prints the key and writes key and changed to GITHUB_OUTPUT, and marks an equal restored key unchanged',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The stand-in local build cache folder.
             */
            const cache = join(fixture.root, '.gradle', 'caches', 'build-cache-1',);
            await mkdir(cache, { recursive: true, },);
            await Promise.all([
              writeFile(join(cache, USED_ENTRY,), 'used',),
              writeFile(join(cache, STALE_ENTRY,), 'stale',),
              writeFile(join(cache, 'gc.properties',), '',),
              writeFile(join(cache, 'build-cache-1.lock',), '',),
            ],);
            await writeFile(join(fixture.runnerTemp, GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,), `${USED_ENTRY}\n`, 'utf8',);
            /**
             The first run's answer.
             */
            const first = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-gradle-build-cache.ts',
              env: {
                GRADLE_FAMILY: FAMILY,
                RUNNER_OS: 'Linux',
                RUNNER_ARCH: 'X64',
              },
            },);
            expect(first.status,).toBe(0,);
            /**
             The key the first run printed.
             */
            const key = `${FAMILY}-Linux-X64-${gradleBuildCacheDigestOf({
              fileNames: [
                'build-cache-1.lock',
                'gc.properties',
                USED_ENTRY,
              ].toSorted(),
            },)}`;
            expect(first.stdout,).toContain(`Gradle build cache kept 3 of 4 files (4 bytes) and removed 1 files (5 bytes)`,);
            expect(first.stdout,).toContain(`Gradle build cache key: ${key}`,);
            expect(first.githubOutput,).toBe(`key=${key}\nchanged=true\n`,);
            expect((await readdir(cache,)).toSorted(),).toStrictEqual([
              'build-cache-1.lock',
              'gc.properties',
              USED_ENTRY,
            ].toSorted(),);
            /**
             The second run, which restores the key the first one saved.
             */
            const second = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-gradle-build-cache.ts',
              env: {
                GRADLE_FAMILY: FAMILY,
                RUNNER_OS: 'Linux',
                RUNNER_ARCH: 'X64',
                RESTORED_KEY: key,
              },
            },);
            expect(second.status,).toBe(0,);
            expect(second.githubOutput,).toBe(`key=${key}\nchanged=false\n`,);
            expect(second.stdout,).toContain(`Restored Gradle build cache key: ${key}`,);
          },
        },),
        it({
          name: 'refuses to save when the check step wrote no cache entry name, and leaves the folder as it was',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The stand-in local build cache folder.
             */
            const cache = join(fixture.root, '.gradle', 'caches', 'build-cache-1',);
            await mkdir(cache, { recursive: true, },);
            await writeFile(join(cache, STALE_ENTRY,), 'stale',);
            await writeFile(join(fixture.runnerTemp, GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,), '', 'utf8',);
            /**
             The refused run.
             */
            const run = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-gradle-build-cache.ts',
              env: {
                RUNNER_OS: 'Linux',
                RUNNER_ARCH: 'X64',
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('names no Gradle build cache entry',);
            expect((await readdir(cache,)).toSorted(),).toStrictEqual([STALE_ENTRY,],);
          },
        },),
      ],
    },),
  ],
},);
