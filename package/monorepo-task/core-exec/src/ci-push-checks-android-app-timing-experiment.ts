#!/usr/bin/env node

/**
 Temporary paired experiments for the Android app unit test leg, run on the same GitHub machine after the normal leg.

 This file belongs to the trial branch only and is deleted with it.
 */

import { spawnSync, } from 'node:child_process';
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

/**
 The Android app package folder.
 */
const ANDROID_APP = 'package/music-player/android-app';

/**
 Where the experiment's summary and command output are kept.
 */
const EXPERIMENTS_DIR = join(
  ANDROID_APP,
  'timing-experiments',
);

/**
 The summary file.
 */
const SUMMARY_PATH = join(
  EXPERIMENTS_DIR,
  'summary.log',
);

mkdirSync(
  EXPERIMENTS_DIR,
  { recursive: true, },
);
writeFileSync(
  SUMMARY_PATH,
  '',
);

/**
 Appends a line to the summary and prints it.

 @param line - the line
 */
function say(line: string,): void {
  console.log(line,);
  appendFileSync(
    SUMMARY_PATH,
    `${line}\n`,
  );
}

/**
 The current time as an ISO string.

 @returns the timestamp
 */
function nowIso(): string {
  return new Date().toISOString();
}

/**
 Runs one Gradle command in the Android app folder and records its output and wall time.

 @param options - the command
 *
 * @returns its exit status and wall time
 */
function runGradle({
  label,
  arm,
  args,
  envExtra = {},
}: {
  readonly label: string;
  readonly arm?: string;
  readonly args: readonly string[];
  readonly envExtra?: Readonly<Record<string, string>>;
},): {
  readonly status: number | null;
  readonly elapsedMilliseconds: number;
} {
  const env: Record<string, string | undefined> = { ...process.env, };
  delete env.MP_TIMING_ARM;
  delete env.MP_TIMING_FORKS;
  delete env.MP_TIMING_DISABLE;
  if (arm !== undefined) env.MP_TIMING_ARM = arm;
  for (const [name, value,] of Object.entries(envExtra,)) env[name] = value;
  const started = Date.now();
  say(`EXPERIMENT_START ${label} at=${nowIso()} args=${args.join(' ',)}`,);
  const result = spawnSync(
    './gradlew',
    [...args,],
    {
      cwd: ANDROID_APP,
      env,
      encoding: 'utf8',
      maxBuffer: 256 * 1024 * 1024,
    },
  );
  const elapsedMilliseconds = Date.now() - started;
  const output = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
  writeFileSync(
    join(
      EXPERIMENTS_DIR,
      `${label}.out`,
    ),
    output,
  );
  say(`EXPERIMENT_END ${label} status=${String(result.status,)} signal=${String(result.signal,)} elapsed_ms=${String(elapsedMilliseconds,)} at=${nowIso()}`,);
  const markers = output.split('\n',)
    .filter(function isMarker(line: string,): boolean {
      return /configuration cache|Configuration cache|BUILD SUCCESSFUL|BUILD FAILED|tests found in/u.test(line,);
    },)
    .slice(-20,);
  for (const line of markers) say(`EXPERIMENT_MARKER ${label}: ${line}`,);
  return {
    status: result.status,
    elapsedMilliseconds,
  };
}

//region Configuration cache
// The normal build has org.gradle.configuration-cache=false, so this measures a fresh store and then a reuse on the same
// machine, with the timing init script switched off because BuildListener does not support the configuration cache.
runGradle({
  label: 'config-first',
  args: [
    ':app:testDebugUnitTest',
    '--dry-run',
    '--configuration-cache',
    '--no-daemon',
    '--console=plain',
  ],
  envExtra: { MP_TIMING_DISABLE: '1', },
},);
runGradle({
  label: 'config-second',
  args: [
    ':app:testDebugUnitTest',
    '--dry-run',
    '--configuration-cache',
    '--no-daemon',
    '--console=plain',
  ],
  envExtra: { MP_TIMING_DISABLE: '1', },
},);
//endregion Configuration cache

//region Kept Gradle build cache with unchanged sources
// Keep the Gradle user home, which holds the local build cache the baseline filled, and remove every build output a
// fresh checkout would not have. Cargo's registry stays warm here, unlike a fresh GitHub runner.
say('EXPERIMENT_PREP clearing build outputs and keeping the Gradle user home',);
rmSync(
  'package/music-player/android-app/app/build',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/build',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/.gradle',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/rust/target',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/uniffi-bindgen/target',
  { recursive: true, force: true, },
);
runGradle({
  label: 'warm-cache',
  arm: 'warm-cache',
  args: [
    ':app:testDebugUnitTest',
    '--no-daemon',
    '--console=plain',
  ],
},);
if (existsSync('package/music-player/android-app/app/build/test-results/testDebugUnitTest',)) {
  const files = readdirSync('package/music-player/android-app/app/build/test-results/testDebugUnitTest',);
  say(`WARM_CACHE_JUNIT_PRESENT count=${String(files.length,)} files=${files.slice(
    0,
    10,
  )
    .join(',',)}`,);
} else {
  say('WARM_CACHE_JUNIT_ABSENT',);
}
//endregion Kept Gradle build cache with unchanged sources

//region Test processes in turns
// The normal build on four processors uses two test processes. Clear only the test task's outputs between arms so the
// compile tasks stay up to date and each arm measures just the test task in a fresh Gradle invocation.
rmSync(
  'package/music-player/android-app/app/build/test-results/testDebugUnitTest',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/app/build/reports/tests/testDebugUnitTest',
  { recursive: true, force: true, },
);
runGradle({
  label: 'forks-1',
  arm: 'forks-1',
  args: [
    ':app:testDebugUnitTest',
    '--no-daemon',
    '--console=plain',
    '--no-build-cache',
  ],
  envExtra: { MP_TIMING_FORKS: '1', },
},);
rmSync(
  'package/music-player/android-app/app/build/test-results/testDebugUnitTest',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/app/build/reports/tests/testDebugUnitTest',
  { recursive: true, force: true, },
);
runGradle({
  label: 'forks-4',
  arm: 'forks-4',
  args: [
    ':app:testDebugUnitTest',
    '--no-daemon',
    '--console=plain',
    '--no-build-cache',
  ],
  envExtra: { MP_TIMING_FORKS: '4', },
},);
rmSync(
  'package/music-player/android-app/app/build/test-results/testDebugUnitTest',
  { recursive: true, force: true, },
);
rmSync(
  'package/music-player/android-app/app/build/reports/tests/testDebugUnitTest',
  { recursive: true, force: true, },
);
runGradle({
  label: 'forks-2-repeat',
  arm: 'forks-2-repeat',
  args: [
    ':app:testDebugUnitTest',
    '--no-daemon',
    '--console=plain',
    '--no-build-cache',
  ],
  envExtra: { MP_TIMING_FORKS: '2', },
},);
//endregion Test processes in turns

say('EXPERIMENT_DONE',);
