/**
 The Android app's device test check outside the emulator's own process: the emulator flags it starts with, and the
 verdict from the instrumented runner's summary line.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The emulator and its image

/**
 The serial the emulator started on console port 5554 answers to.
 */
export const DEVICE_SERIAL: string = 'emulator-5554';

/**
 The name of the disposable AVD the job creates.
 */
export const ANDROID_AVD_NAME: string = 'ci-android-device';

/**
 The hardware profile the disposable AVD copies.
 */
export const ANDROID_AVD_DEVICE: string = 'pixel_6';

/**
 The size of the disposable AVD's SD card, which holds the pushed audio fixtures.
 */
export const ANDROID_AVD_SDCARD: string = '512M';

/**
 The SDK package that provides the emulator binary.
 */
export const EMULATOR_PACKAGE: string = 'emulator';

/**
 The system image package path as `sdkmanager` and `android sdk install` list it.

 The image is the automated test device image of API 37.2 for x86_64: the emulator is the app's target API, x86_64 is
 the ABI the app's native library is cross-compiled for, and the automated test image carries no launcher or store the
 tests do not use.
 */
export const SYSTEM_IMAGE_PATH: string = 'system-images/android-37.2/aosp_atd/x86_64';

/**
 The system image package as `avdmanager --package` spells it.
 */
export const SYSTEM_IMAGE_PACKAGE: string = SYSTEM_IMAGE_PATH.replaceAll(
  '/',
  ';',
);

/**
 The memory the emulator guest gets, in megabytes.
 */
export const EMULATOR_MEMORY_MEGABYTES: string = '4096';

/**
 The processor cores the emulator guest gets.
 */
export const EMULATOR_CORES: string = '2';

/**
 The two instrumented tasks the check runs, one per line, in the order the job runs them.

 `test.instrumented` runs the app's whole instrumented suite; `test.instrumented.device` runs the phone and library
 fixture test on the same emulator.
 */
export const ANDROID_DEVICE_TASKS: string = '//package/music-player/android-app:test:instrumented\n//package/music-player/android-app:test:instrumented.device';

//endregion The emulator and its image

//region The emulator's arguments

/**
 The emulator arguments that boot the disposable AVD headless on a machine with no screen, with a software renderer and
 no snapshot.

 @param avdName - the AVD to boot

 @returns the arguments after the emulator binary

 @example
 ```ts
 emulatorArgumentsOf({ avdName: ANDROID_AVD_NAME }).includes('-no-window'); // true
 ```
 */
export function emulatorArgumentsOf({
  avdName,
}: {
  readonly avdName: string;
},): readonly string[] {
  return [
    '-avd',
    avdName,
    '-no-window',
    '-no-snapshot',
    '-no-audio',
    '-no-boot-anim',
    '-gpu',
    'swiftshader',
    '-camera-back',
    'none',
    '-camera-front',
    'none',
    '-memory',
    EMULATOR_MEMORY_MEGABYTES,
    '-cores',
    EMULATOR_CORES,
    '-no-metrics',
  ];
}

//endregion The emulator's arguments

//region The instrumented runner's summary

/**
 The totals the instrumented runner prints in its closing summary line.
 */
export type InstrumentedSummary = {
  /**
   The count of cases the runner executed.
   */
  readonly tests: number;
  /**
   The count of cases the runner reported passed.
   */
  readonly passed: number;
  /**
   The count of cases the runner reported skipped.
   */
  readonly skipped: number;
  /**
   The count of cases the runner reported failed.
   */
  readonly failed: number;
};

/**
 What the instrumented task came to: whether it ran the whole suite green, and the lines that say why or why not.
 */
export type InstrumentedVerdict = {
  /**
   Whether the task ended green and its summary shows every executed case passed.
   */
  readonly passed: boolean;
  /**
   The lines naming the counts or the failure.
   */
  readonly lines: readonly string[];
};

/**
 The summary line the app's instrumented runner prints at the end of a passing run.

 Its shape is written by `package/music-player/android-app/bin/instrumented-runner.ts:686-690`.
 */
/* oxlint-disable no-restricted-syntax/no-regex -- why regex: the runner's one fixed summary line has named numeric fields; input-bound: one line of the task's output; backtracking-safety: anchored literal separators and digit runs with no nesting. */
const SUMMARY_PATTERN = /Selected classes: (?<classes>[^;]*); tests: (?<tests>\d+); passed: (?<passed>\d+); skipped: (?<skipped>\d+); failed: (?<failed>\d+)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Reads the runner's closing summary line out of the task's output.

 @param output - the output the task printed

 @returns the summary's counts, or nothing when no summary line appeared

 @example
 ```ts
 instrumentedSummaryOf({ output: 'Selected classes: a.Test; tests: 1; passed: 1; skipped: 0; failed: 0' });
 ```
 */
export function instrumentedSummaryOf({
  output,
}: {
  readonly output: string;
},): Absence<InstrumentedSummary> {
  /**
   The summary line's fields, when the output holds one.
   */
  const match = SUMMARY_PATTERN.exec(output,);
  if (match === null) return NOTHING_FOUND;
  /**
   The named fields of the matched line.
   */
  const groups = match.groups ?? {};
  return present({
    tests: Math.trunc(Number(groups.tests ?? '',)),
    passed: Math.trunc(Number(groups.passed ?? '',)),
    skipped: Math.trunc(Number(groups.skipped ?? '',)),
    failed: Math.trunc(Number(groups.failed ?? '',)),
  },);
}

/**
 Judges the instrumented task by its exit status and the summary line its runner prints.

 @param status - the task's exit status

 @param output - what the task printed

 @returns whether the suite passed, with the lines stating its counts or why it did not

 @example
 ```ts
 instrumentedVerdictOf({ status: 0, output: 'Selected classes: a.Test; tests: 1; passed: 1; skipped: 0; failed: 0' }).passed; // true
 ```
 */
export function instrumentedVerdictOf({
  status,
  output,
}: {
  readonly status: number;
  readonly output: string;
},): InstrumentedVerdict {
  /**
   The runner's summary, when it printed one.
   */
  const summary = instrumentedSummaryOf({ output, },);
  if (!summary.present) {
    return {
      passed: false,
      lines: [
        `the instrumented task ended with status ${String(status,)} and printed no summary line, so no test is known to have run`,
      ],
    };
  }
  /**
   The summary's counts, read once.
   */
  const {
    tests,
    passed: passedCount,
    skipped,
    failed,
  } = summary.value;
  /**
   The counts line a reader compares with the job log.
   */
  const counts = `instrumented tests: ${String(tests,)} total, ${String(passedCount,)} passed, ${String(skipped,)} skipped, ${String(failed,)} failed`;
  /**
   Whether the status and the counts both say the whole suite passed.
   */
  const passed = (status === 0)
    && (tests > 0)
    && (failed === 0)
    && (skipped === 0)
    && (passedCount === tests);
  if (passed) {
    return {
      passed: true,
      lines: [counts,],
    };
  }
  return {
    passed: false,
    lines: [
      counts,
      status === 0
        ? 'the instrumented task ended green, but its summary shows cases that did not pass or no executed case'
        : `the instrumented task ended with status ${String(status,)}`,
    ],
  };
}

//endregion The instrumented runner's summary
