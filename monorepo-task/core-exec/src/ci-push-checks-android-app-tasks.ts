/**
 The Android app's host checks: which task of `package/music-player/android-app/BUILD` runs each, and what shows it did its
 work.

 @module
 */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ANDROID_APP_APK,
  ANDROID_APP_DEVICE_TEST_APK,
  ANDROID_APP_LINT_REPORT,
  apkEvidenceOf,
  lintReportEvidenceOf,
  type CapturedRun,
} from './ci-push-checks-android-app-file-evidence.ts';
import {
  ANDROID_APP_JUNIT_FOLDER,
  ANDROID_APP_TEST_FOLDER,
  junitSuitesIn,
  suiteEvidenceOf,
  testFilesIn,
} from './ci-push-checks-android-app-junit.ts';
import {
  clippyEvidenceOf,
  detektEvidenceOf,
  nativeTestEvidenceOf,
  typeScriptTestEvidenceOf,
  type AndroidAppEvidence,
} from './ci-push-checks-android-app-output-evidence.ts';

/**
 What a task's evidence is read from.
 */
export type AndroidAppEvidenceSource = {
  /**
   The repository.
   */
  readonly checkout: string;
  /**
   What the task printed, both streams, a line at a time.
   */
  readonly lines: readonly string[];
  /**
   The SDK's `aapt2`, which reads an APK's manifest.
   */
  readonly aapt2: string;
  /**
   How a program is run and read.
   */
  readonly run: CapturedRun;
};

/**
 One host check of the app.
 */
export type AndroidAppTask = {
  /**
   The task, as `//<package>:<task>`.
   */
  readonly task: string;
  /**
   Plain words for the log.
   */
  readonly title: string;
  /**
   What the task writes that its evidence reads, removed before it runs so that the evidence is of this run.
   */
  readonly clears: readonly string[];
  /**
   What the finished task left to show it did its work.
   */
  readonly evidenceOf: (source: AndroidAppEvidenceSource,) => AndroidAppEvidence | Promise<AndroidAppEvidence>;
};

/**
 The package's task prefix.
 */
const PACKAGE = '//package/music-player/android-app';

/**
 The task that builds the app's native library and writes the jniLibs the APKs carry.
 */
export const ANDROID_APP_BUILD_NATIVE_TASK: string = `${PACKAGE}:build:native`;

/**
 The task that depends on {@link ANDROID_APP_BUILD_NATIVE_TASK} and so runs it in the same leg.
 */
export const ANDROID_APP_RUST_BUILD_DEPENDENT_TASK: string = `${PACKAGE}:test:instrumented:build`;

/**
 The task that checks the app's Rust part with Clippy on both ABIs.
 */
export const ANDROID_APP_RUST_CLIPPY_TASK: string = `${PACKAGE}:lint:clippy`;

/**
 The host checks in the order they run: the quickest verdicts first, and the APK build, the longest, last.
 */
export const ANDROID_APP_TASKS: readonly AndroidAppTask[] = [
  {
    task: `${PACKAGE}:test:native`,
    title: 'Rust tests of the native library, on the host',
    clears: [],
    evidenceOf({ lines, },): AndroidAppEvidence {
      return nativeTestEvidenceOf(lines,);
    },
  },
  {
    task: ANDROID_APP_RUST_CLIPPY_TASK,
    title: 'Clippy of the native library, both ABIs',
    clears: [],
    evidenceOf({ lines, },): AndroidAppEvidence {
      return clippyEvidenceOf(lines,);
    },
  },
  {
    task: `${PACKAGE}:test:unit:app`,
    title: 'the app\'s own unit tests, all of them',
    clears: [ANDROID_APP_JUNIT_FOLDER,],
    async evidenceOf({ checkout, },): Promise<AndroidAppEvidence> {
      return suiteEvidenceOf({
        suites: await junitSuitesIn(join(
          checkout,
          ANDROID_APP_JUNIT_FOLDER,
        ),),
        testFiles: await testFilesIn(join(
          checkout,
          ANDROID_APP_TEST_FOLDER,
        ),),
      },);
    },
  },
  {
    task: `${PACKAGE}:test:unit`,
    title: 'TypeScript tests of the device test runner',
    clears: [],
    evidenceOf({ lines, },): AndroidAppEvidence {
      return typeScriptTestEvidenceOf(lines,);
    },
  },
  {
    task: `${PACKAGE}:lint:detekt`,
    title: 'detekt',
    clears: [],
    evidenceOf({ lines, },): AndroidAppEvidence {
      return detektEvidenceOf(lines,);
    },
  },
  {
    task: `${PACKAGE}:lint:android`,
    title: 'Android Lint',
    clears: [ANDROID_APP_LINT_REPORT,],
    async evidenceOf({ checkout, },): Promise<AndroidAppEvidence> {
      return await lintReportEvidenceOf({ checkout, },);
    },
  },
  {
    task: ANDROID_APP_RUST_BUILD_DEPENDENT_TASK,
    title: 'the APKs of the device tests, built and not run',
    clears: [
      ANDROID_APP_APK,
      ANDROID_APP_DEVICE_TEST_APK,
    ],
    async evidenceOf({
      checkout,
      aapt2,
      run,
    },): Promise<AndroidAppEvidence> {
      return await apkEvidenceOf({
        checkout,
        aapt2,
        run,
      },);
    },
  },
];

/**
 Removes what a task's evidence reads, so a file an earlier run left never answers for this one.

 @param checkout - the repository

 @param task - the task about to run

 @example
 ```ts
 await clearBefore({ checkout, task: ANDROID_APP_TASKS[0] });
 ```
 */
export async function clearBefore({
  checkout,
  task,
}: {
  readonly checkout: string;
  readonly task: AndroidAppTask;
},): Promise<void> {
  await Promise.all(task.clears
    .map(async function remove(path: string,): Promise<void> {
      await rm(
        join(
          checkout,
          path,
        ),
        {
          recursive: true,
          force: true,
        },
      );
    },),);
}
