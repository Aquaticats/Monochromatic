/**
 The Android device tests check's judgment of an instrumented run: the emulator starts headless on the app's target
 image, and only a green task whose runner summary shows every executed case passed is a pass.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ANDROID_DEVICE_TASKS,
  emulatorArgumentsOf,
  instrumentedSummaryOf,
  instrumentedVerdictOf,
  tasksOf,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 The instrumented runner's closing summary line for a whole suite that passed.
 */
const PASSING_OUTPUT = 'Selected classes: a.Test; tests: 19; passed: 19; skipped: 0; failed: 0';

await describe({
  name: '',
  children: [
    describe({
      name: 'the emulator arguments',
      children: [
        it({
          name: 'boot the disposable AVD headless with no audio, no snapshot and the software renderer',
          fn: async () => {
            /**
             The arguments the job starts the emulator with.
             */
            const args = emulatorArgumentsOf({ avdName: 'ci-android-device', },);
            for (const expected of [
              '-no-window',
              '-no-snapshot',
              '-no-audio',
              '-no-boot-anim',
              'swiftshader',
              '-no-metrics',
            ]) expect(args,).toContain(expected,);
            expect(args[args.indexOf('-avd',) + 1],).toBe('ci-android-device',);
          },
        },),
      ],
    },),
    describe({
      name: 'the instrumented runner summary',
      children: [
        it({
          name: 'reads the counts from the runner\'s fixed summary line and answers no summary for other output',
          fn: async () => {
            expect(instrumentedSummaryOf({ output: PASSING_OUTPUT, },),).toStrictEqual({
              present: true,
              value: {
                tests: 19,
                passed: 19,
                skipped: 0,
                failed: 0,
              },
            },);
            expect(instrumentedSummaryOf({ output: 'BUILD SUCCESSFUL', },).present,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the instrumented run verdict',
      children: [
        it({
          name: 'passes only when the task ended green with every summary case passed and none skipped',
          fn: async () => {
            expect(instrumentedVerdictOf({
              status: 0,
              output: PASSING_OUTPUT,
            },).passed,).toBe(true,);
            expect(instrumentedVerdictOf({
              status: 1,
              output: PASSING_OUTPUT,
            },).passed,).toBe(false,);
            expect(instrumentedVerdictOf({
              status: 0,
              output: 'Selected classes: a.Test; tests: 19; passed: 18; skipped: 0; failed: 1',
            },).passed,).toBe(false,);
            expect(instrumentedVerdictOf({
              status: 0,
              output: 'Selected classes: a.Test; tests: 19; passed: 18; skipped: 1; failed: 0',
            },).passed,).toBe(false,);
            expect(instrumentedVerdictOf({
              status: 0,
              output: 'Selected classes: a.Test; tests: 0; passed: 0; skipped: 0; failed: 0',
            },).passed,).toBe(false,);
            expect(instrumentedVerdictOf({
              status: 0,
              output: 'BUILD SUCCESSFUL',
            },).passed,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the task lines',
      children: [
        it({
          name: 'runs the two instrumented tasks the list no job runs held and refuses an empty list',
          fn: async () => {
            expect(tasksOf({ text: ANDROID_DEVICE_TASKS, },),).toStrictEqual([
              ['//package/music-player/android-app:test:instrumented',],
              ['//package/music-player/android-app:test:instrumented.device',],
            ],);
            expect(function empty() {
              tasksOf({ text: '   ', },);
            },).toThrow('names no task',);
          },
        },),
      ],
    },),
  ],
},);
