#!/usr/bin/env node

/**
 The check step of the `music-player-android-device-tests` job of `.github/workflows/push-checks.yml`: it installs the
 emulator and its system image into the locked Android SDK, creates a disposable AVD, boots the emulator headless,
 runs the instrumented tasks the workflow gives it, and ends the emulator afterwards whatever happened.

 Reads `TASKS` (one Pants task line each; defaults to the two device test tasks), `ANDROID_HOME` (set by the toolchain
 step) and `RUNNER_TEMP`. Imports only `node:` modules and sibling files that do, because the job runs it with the
 runner's Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-device-tests.ts
 ```
 */

import { join, } from 'node:path';

import {
  adbCapture,
  waitForBoot,
  ensureKvmUsable,
  MILLISECONDS_PER_SECOND,
  startEmulator,
} from './ci-push-checks-android-app-device-tests-emulator.ts';
import {
  ANDROID_AVD_NAME,
  ANDROID_DEVICE_TASKS,
} from './ci-push-checks-android-app-device-tests-logic.ts';
import {
  tasksOf,
  runInstrumentedTasks,
} from './ci-push-checks-android-app-device-tests-run.ts';
import {
  commandLineToolsBinOf,
  createAvd,
  installEmulatorPackages,
} from './ci-push-checks-android-app-device-tests-sdk.ts';
import { commandLineOfTask, } from './ci-push-checks-task-list-logic.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Checks that the emulator booted the disposable AVD of this job, not another AVD of the machine.

 @param adb - the adb program

 @throws {@link Error} When the emulator names another AVD
 */
async function verifyDisposableAvd({ adb, }: { readonly adb: string; },): Promise<void> {
  /**
   The emulator's own answer naming the AVD it booted.
   */
  const avdPath = await adbCapture({
    adb,
    args: [
      'emu',
      'avd',
      'path',
    ],
  },);
  /**
   The answer without its trailing line breaks.
   */
  const path = avdPath.stdout
    .trim();
  if (!path.includes(`${ANDROID_AVD_NAME}.avd`,)) {
    throw new Error(`the emulator answered adb emu avd path with "${path}", which is not the disposable ${ANDROID_AVD_NAME} AVD`,);
  }
}

/**
 The summary lines of the step: each task's verdict and how long the whole step took.

 @param verdicts - each task's verdict in the order the tasks ran

 @param totalMilliseconds - how long the whole step took

 @returns the lines for the log and the step summary
 */
function summaryLinesOf({
  verdicts,
  totalMilliseconds,
}: {
  readonly verdicts: Awaited<ReturnType<typeof runInstrumentedTasks>>;
  readonly totalMilliseconds: number;
},): readonly string[] {
  return [
    ...verdicts.flatMap(function linesOf(entry,): readonly string[] {
      /**
       The verdict's own lines, indented under the task's line.
       */
      const detail = entry.verdict
        .lines
        .map(function indented(line: string,): string {
          return `  ${line}`;
        },);
      return [
        `${entry.verdict
          .passed ? 'PASSED' : 'FAILED'}: ${entry.task} in ${String(Math.round(entry.milliseconds / MILLISECONDS_PER_SECOND,),)} s`,
        ...detail,
      ];
    },),
    `TIMING: total ${String(Math.round(totalMilliseconds,),)} ms`,
  ];
}

await runStep(async function androidDeviceTests(): Promise<void> {
  /**
   The step's start, for the total timing line.
   */
  const startedAt = performance.now();
  /**
   The checkout root.
   */
  const checkout = process.cwd();
  /**
   The locked Android SDK the toolchain step installed.
   */
  const androidHome = requiredEnvironment('ANDROID_HOME',);
  /**
   The runner's temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The task lines the workflow gave this step.
   */
  const tasks = tasksOf({ text: process.env
    .TASKS
    ?? ANDROID_DEVICE_TASKS, },);
  await ensureKvmUsable({ checkout, },);
  /**
   The SDK's command-line tools folder.
   */
  const binFolder = await commandLineToolsBinOf(androidHome,);
  /**
   The disposable AVD home under the runner's temporary folder.
   */
  const avdHome = join(
    runnerTemp,
    'android-avd',
  );
  await installEmulatorPackages({
    androidHome,
    binFolder,
  },);
  await createAvd({
    avdHome,
    androidHome,
    binFolder,
    runnerTemp,
  },);
  /**
   When the emulator started, for the boot timing line.
   */
  const bootStartedAt = performance.now();
  /**
   The running emulator, stopped and closed when this function leaves.
   */
  await using emulator = await startEmulator({
    checkout,
    androidHome,
    avdHome,
    runnerTemp,
  },);
  await waitForBoot({
    child: emulator.child,
    adb: emulator.adb,
    logPath: emulator.logPath,
    startedAt: bootStartedAt,
  },);
  await verifyDisposableAvd({ adb: emulator.adb, },);
  /**
   Each task's verdict, in the order the tasks ran.
   */
  const verdicts = await runInstrumentedTasks({
    tasks,
    checkout,
  },);
  /**
   The task lines that did not pass.
   */
  const failed = verdicts.filter(function isFailed(entry,): boolean {
    return !entry.verdict
      .passed;
  },);
  /**
   The summary lines of the step.
   */
  const summary = summaryLinesOf({
    verdicts,
    totalMilliseconds: performance.now() - startedAt,
  },);
  for (const line of summary) say(line,);
  if (process.env
    .GITHUB_STEP_SUMMARY
    !== undefined) {
    await appendToRunnerFile({
      variable: 'GITHUB_STEP_SUMMARY',
      text: `### Android music player device tests\n\n\`\`\`text\n${summary.join('\n',)}\n\`\`\`\n`,
    },);
  }
  if (failed.length > 0) {
    if (process.env
      .GITHUB_OUTPUT
      !== undefined) {
      await appendToRunnerFile({
        variable: 'GITHUB_OUTPUT',
        text: `repeat=${JSON.stringify(failed.map(function commandOf(entry,): string {
          /**
           The task line's words.
           */
          const words = tasks.find(function wordsOf(candidate,): boolean {
            return (candidate[0] ?? '') === entry.task;
          },) ?? [entry.task,];
          return commandLineOfTask({ words, },);
        },),)}\n`,
      },);
    }
    /**
     The failed tasks' addresses, for the error annotation.
     */
    const names = failed.map(function nameOf(entry,): string {
      return entry.task;
    },);
    sayOnStandardError(`::error::${String(failed.length,)} of the Android app's ${String(verdicts.length,)} device test task(s) did not pass: ${names.join(', ',)}`,);
    throw new StepExitError(1,);
  }
},);
