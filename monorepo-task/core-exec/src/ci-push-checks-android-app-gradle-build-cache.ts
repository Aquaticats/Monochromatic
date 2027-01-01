#!/usr/bin/env node

/**
 The Gradle build cache steps of the `music-player-android-app` job of `.github/workflows/push-checks.yml`.

 With `prepare`, it makes the runner's Gradle log the build cache entries it loads and stores into the user
 `gradle.properties` file. Without an argument, it reads the entry names the check step wrote to `RUNNER_TEMP`, removes
 from the local build cache folder every file other than those entries and Gradle's metadata, computes the cache key
 from the sorted names of the files left, prints it and appends `key` and `changed` to `GITHUB_OUTPUT`.

 Reads `HOME` or `GRADLE_USER_HOME`, `GRADLE_FAMILY` (the first part of the key), `RUNNER_TEMP`, `RUNNER_OS`, `RUNNER_ARCH`,
 `RESTORED_KEY` and `GITHUB_OUTPUT`.
 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node and no dependency
 installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-gradle-build-cache.ts prepare
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-gradle-build-cache.ts
 ```
 */

import {
  gradleBuildCacheDirectoryOf,
  gradleBuildCacheEntryNamesFileOf,
  gradleBuildCacheFileNamesOf,
  gradleBuildCacheKeyOf,
  gradleUserHomeOf,
  readGradleBuildCacheEntryNames,
  writeGradleBuildCacheLogging,
} from './ci-push-checks-android-app-gradle-build-cache-logic.ts';
import { trimGradleBuildCacheToUses, } from './ci-push-checks-android-app-gradle-build-cache-trim.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The first argument that selects the prepare mode.
 */
const PREPARE_MODE = 'prepare';

/**
 Turns on Gradle's build cache logging in the runner's Gradle user home.
 */
async function prepareGradleBuildCacheLogging(): Promise<void> {
  /**
   The file the logging level was written to.
   */
  const path = await writeGradleBuildCacheLogging({ gradleUserHome: gradleUserHomeOf({ environment: process.env, },), });
  say(`Gradle build cache logging is set to info in ${path}`,);
}

/**
 Trims the local Gradle build cache folder to the entries the build used or wrote, then names and prints its key.
 */
async function nameTheGradleBuildCache(): Promise<void> {
  /**
   The runner's environment.
   */
  const environment = process.env;
  /**
   The local Gradle build cache folder.
   */
  const directory = gradleBuildCacheDirectoryOf({ environment, },);
  /**
   The runner temporary file the check step wrote the entry names to.
   */
  const entryNamesPath = gradleBuildCacheEntryNamesFileOf({ environment, },);
  /**
   The cache entry names the build loaded or stored.
   */
  const entryNames = await readGradleBuildCacheEntryNames({ path: entryNamesPath, },);
  if (entryNames.length === 0) {
    throw new Error(`${entryNamesPath} names no Gradle build cache entry, so the build left no entry this step can keep; check that Gradle runs at info level and writes its Loaded and Stored cache entry lines.`,);
  }
  /**
   What trimming the folder kept and removed.
   */
  const trimmed = await trimGradleBuildCacheToUses({
    directory,
    entryNames,
  },);
  /**
   The names of the files in the folder after trimming, which the key hashes.
   */
  const fileNames = await gradleBuildCacheFileNamesOf({ directory, },);
  if (fileNames.length === 0) {
    throw new Error(`${directory} holds no file after trimming, so the Gradle build cache would save nothing.`,);
  }
  /**
   The key of this build's cache entry.
   */
  const key = gradleBuildCacheKeyOf({
    family: requiredEnvironment('GRADLE_FAMILY',),
    os: requiredEnvironment('RUNNER_OS',),
    arch: requiredEnvironment('RUNNER_ARCH',),
    fileNames,
  },);
  /**
   The key the restore step restored, or the empty string when it restored none.
   */
  const restoredKey = environment.RESTORED_KEY ?? '';
  /**
   Whether this build's folder differs from the one it restored.
   */
  const changed = key !== restoredKey;
  /**
   What trimming kept and removed.
   */
  const {
    kept,
    removed,
    keptBytes,
    removedBytes,
  } = trimmed;
  /**
   The files the folder held before trimming.
   */
  const totalFiles = kept.length + removed.length;
  say(`Gradle build cache kept ${String(kept.length,)} of ${String(totalFiles,)} files (${String(keptBytes,)} bytes) and removed ${String(removed.length,)} files (${String(removedBytes,)} bytes)`,);
  say(`Gradle build cache key: ${key}`,);
  if (restoredKey !== '') say(`Restored Gradle build cache key: ${restoredKey}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `key=${key}\nchanged=${changed ? 'true' : 'false'}\n`,
  },);
}

await runStep(async function androidAppGradleBuildCache(): Promise<void> {
  /**
   The mode the step asked for, the key mode when it passed no argument.
   */
  const mode = process.argv[2] ?? '';
  if (mode === PREPARE_MODE) {
    await prepareGradleBuildCacheLogging();
    return;
  }
  if (mode === '') {
    await nameTheGradleBuildCache();
    return;
  }
  throw new Error(`${PREPARE_MODE} is the only argument this step takes; ${JSON.stringify(mode,)} names no mode.`,);
},);
