/**
 The emulator side of the `music-player-android-device-tests` job: letting the runner user reach KVM, starting the
 emulator headless with the disposable AVD, waiting for the guest to boot, and stopping it whatever happened.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  open,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as waitMilliseconds, } from 'node:timers/promises';

import {
  ANDROID_AVD_NAME,
  DEVICE_SERIAL,
  EMULATOR_PACKAGE,
  emulatorArgumentsOf,
} from './ci-push-checks-android-app-device-tests-logic.ts';
import { errorTextOf, } from './ci-push-checks-bounded-program.ts';
import { exists, } from './ci-push-checks-android-app-device-tests-sdk.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Bounds and timings

/**
 How many milliseconds one second holds.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many seconds one minute holds.
 */
const SECONDS_PER_MINUTE = 60;

/**
 How many milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = MILLISECONDS_PER_SECOND * SECONDS_PER_MINUTE;

/**
 How many minutes the emulator may take to report that the guest booted, leaving the rest of the job's hour for the
 build and the suite.
 */
const BOOT_TIMEOUT_MINUTES = 8;

/**
 How long the emulator may take to report that the guest booted: the bound beside the job's 50-minute step limit and
 its 60-minute limit.
 */
const BOOT_TIMEOUT_MILLISECONDS = BOOT_TIMEOUT_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 How many seconds the emulator may take to stop after `adb emu kill`.
 */
const STOP_TIMEOUT_SECONDS = 30;

/**
 How long the emulator may take to stop after `adb emu kill`.
 */
const STOP_TIMEOUT_MILLISECONDS = STOP_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND;

/**
 How many seconds the emulator may take to leave after a polite signal before it is killed.
 */
const POLITE_STOP_SECONDS = 5;

/**
 How long the emulator may take to leave after a polite signal before it is killed.
 */
const POLITE_STOP_MILLISECONDS = POLITE_STOP_SECONDS * MILLISECONDS_PER_SECOND;

/**
 How long to wait between boot-state reads.
 */
const BOOT_POLL_MILLISECONDS = 2 * MILLISECONDS_PER_SECOND;

/**
 How many trailing lines of the emulator log a failure quotes.
 */
const LOG_TAIL_LINES = 40;

/**
 How many trailing lines of the emulator log a late stop quotes.
 */
const STOP_LOG_TAIL_LINES = 20;

/**
 The `/dev/kvm` device every Linux runner of this workflow offers.
 */
const KVM_DEVICE = '/dev/kvm';

//endregion Bounds and timings

//region The emulator's handle

/**
 The running emulator and what stops it.
 */
export type EmulatorHandle = AsyncDisposable & {
  /**
   The emulator process.
   */
  readonly child: ReturnType<typeof spawn>;
  /**
   The adb program of the locked SDK.
   */
  readonly adb: string;
  /**
   The emulator's log file.
   */
  readonly logPath: string;
};

//endregion The emulator's handle

//region Small readings

/**
 Runs one adb command against the emulator and returns its output.

 @param adb - the adb program

 @param args - its arguments after the serial selection

 @returns the status and the captured streams of the command

 @example
 ```ts
 await adbCapture({ adb: '/sdk/platform-tools/adb', args: ['get-state'] });
 ```
 */
export async function adbCapture({
  adb,
  args,
}: {
  readonly adb: string;
  readonly args: readonly string[];
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   What the command ended with.
   */
  const answer = await runProgram({
    file: adb,
    args: [
      '-s',
      DEVICE_SERIAL,
      ...args,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    status: answer.status,
    stdout: answer.stdout,
    stderr: answer.stderr,
  };
}

/**
 The last lines of a text file, for a failure note.

 @param path - the file to read

 @param count - how many trailing lines to keep

 @returns the trailing lines, or a sentence saying the file could not be read

 @example
 ```ts
 await tailOf({ path: '/tmp/emulator.log', count: 20 });
 ```
 */
async function tailOf({
  path,
  count,
}: {
  readonly path: string;
  readonly count: number;
},): Promise<string> {
  try {
    /**
     The file's lines.
     */
    const lines = (await readFile(
      path,
      'utf8',
    )).split('\n',);
    return lines.slice(-count,)
      .join('\n',);
  }
  catch (error) {
    return `the emulator log at ${path} could not be read: ${errorTextOf(error,)}`;
  }
}

/**
 Resolves when a child process reports that it exited.

 @param child - the process to wait for

 @returns true once the process exited
 */
async function exitEventOf({ child, }: { readonly child: ReturnType<typeof spawn>; },): Promise<boolean> {
  await once(
    child,
    'exit',
  );
  return true;
}

/**
 Waits, bounded, for a child process to leave.

 @param child - the process to wait for

 @param milliseconds - how long to wait

 @returns whether the process left within the bound
 */
async function waitForExit({
  child,
  milliseconds,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly milliseconds: number;
},): Promise<boolean> {
  if (child.exitCode !== null) return true;
  return await Promise.race([
    exitEventOf({ child, },),
    waitMilliseconds(
      milliseconds,
      false,
      { ref: false, },
    ),
  ],);
}

//endregion Small readings

//region Preparing the machine

/**
 Makes `/dev/kvm` usable by the runner user.

 @param checkout - the checkout root the command runs in

 @returns the milliseconds the chmod took

 @throws {@link Error} When `/dev/kvm` is missing or cannot be made usable

 @example
 ```ts
 await ensureKvmUsable({ checkout: process.cwd() });
 ```
 */
export async function ensureKvmUsable({ checkout, }: { readonly checkout: string; },): Promise<number> {
  if (!(await exists(KVM_DEVICE,))) {
    throw new Error(`${KVM_DEVICE} is missing, so the emulator cannot run with hardware acceleration on this runner`,);
  }
  /**
   When making KVM usable started.
   */
  const startedAt = performance.now();
  /**
   What letting the runner user use `/dev/kvm` ended with.
   */
  const granted = await runProgram({
    file: 'sudo',
    args: [
      'chmod',
      '0666',
      KVM_DEVICE,
    ],
    cwd: checkout,
  },);
  if (granted.status !== 0) {
    throw new Error(`making ${KVM_DEVICE} usable by the runner user ended with status ${String(granted.status,)}`,);
  }
  /**
   How long the chmod took.
   */
  const elapsed = performance.now() - startedAt;
  say(`TIMING: making ${KVM_DEVICE} usable took ${String(Math.round(elapsed,),)} ms`,);
  return elapsed;
}

//endregion Preparing the machine

//region Booting and stopping the emulator

/**
 Waits until the emulator reports the guest booted, failing when it exits first.

 @param child - the emulator process

 @param adb - the adb program

 @param logPath - the emulator's log file

 @param startedAt - when the emulator started, as a performance clock reading

 @throws {@link Error} When the emulator exits or the bound passes without boot

 @example
 ```ts
 await waitForBoot({ child, adb, logPath, startedAt });
 ```
 */
export async function waitForBoot({
  child,
  adb,
  logPath,
  startedAt,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly adb: string;
  readonly logPath: string;
  readonly startedAt: number;
},): Promise<void> {
  /**
   The performance clock reading after which the boot wait gives up.
   */
  const deadline = startedAt + BOOT_TIMEOUT_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- the boot state is polled, and the wait between reads is the point. */
  while (performance.now() < deadline) {
    if (child.exitCode !== null) {
      throw new Error(`the emulator exited with status ${String(child.exitCode,)} before boot completed. Its log ended:\n${await tailOf({
        path: logPath,
        count: LOG_TAIL_LINES,
      },)}`,);
    }
    /**
     The guest's boot-completed property.
     */
    const state = await adbCapture({
      adb,
      args: [
        'shell',
        'getprop',
        'sys.boot_completed',
      ],
    },);
    /**
     The property's value without surrounding whitespace.
     */
    const bootCompleted = state.stdout
      .trim();
    if ((state.status === 0) && (bootCompleted === '1')) {
      say(`TIMING: emulator boot took ${String(Math.round(performance.now() - startedAt,),)} ms`,);
      return;
    }
    await waitMilliseconds(BOOT_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (child.exitCode !== null) {
    throw new Error(`the emulator exited with status ${String(child.exitCode,)} before boot completed. Its log ended:\n${await tailOf({
      path: logPath,
      count: LOG_TAIL_LINES,
    },)}`,);
  }
  throw new Error(`the emulator did not report sys.boot_completed=1 within ${String(BOOT_TIMEOUT_MILLISECONDS,)} ms. Its log ended:\n${await tailOf({
    path: logPath,
    count: LOG_TAIL_LINES,
  },)}`,);
}

/**
 Stops the emulator and waits, bounded, for its process to leave.

 @param child - the emulator process

 @param adb - the adb program

 @param logPath - the emulator's log file

 @returns how many milliseconds stopping took
 */
async function stopEmulator({
  child,
  adb,
  logPath,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly adb: string;
  readonly logPath: string;
},): Promise<number> {
  /**
   When stopping started.
   */
  const startedAt = performance.now();
  if (child.exitCode === null) {
    try {
      await adbCapture({
        adb,
        args: [
          'emu',
          'kill',
        ],
      },);
    }
    catch (error) {
      sayOnStandardError(`adb emu kill failed: ${errorTextOf(error,)}`,);
    }
  }
  /**
   Whether the emulator process left within its bound.
   */
  const left = await waitForExit({
    child,
    milliseconds: STOP_TIMEOUT_MILLISECONDS,
  },);
  if (!left) {
    sayOnStandardError(`The emulator was still running after ${String(STOP_TIMEOUT_MILLISECONDS,)} ms; ending it. Its log ended:\n${await tailOf({
      path: logPath,
      count: STOP_LOG_TAIL_LINES,
    },)}`,);
    child.kill('SIGTERM',);
    /**
     Whether the process left after the polite signal.
     */
    const polite = await waitForExit({
      child,
      milliseconds: POLITE_STOP_MILLISECONDS,
    },);
    if (!polite) child.kill('SIGKILL',);
  }
  /**
   How long stopping took.
   */
  const elapsed = performance.now() - startedAt;
  say(`TIMING: emulator stop took ${String(Math.round(elapsed,),)} ms`,);
  return elapsed;
}

/**
 Starts the emulator headless on the disposable AVD and returns the handle that stops it and closes its log.

 @param checkout - the checkout root the emulator runs in

 @param androidHome - the locked SDK root

 @param avdHome - the disposable AVD home

 @param runnerTemp - the runner's temporary folder

 @returns the running emulator's handle

 @example
 ```ts
 await using emulator = await startEmulator({ checkout, androidHome, avdHome, runnerTemp });
 ```
 */
export async function startEmulator({
  checkout,
  androidHome,
  avdHome,
  runnerTemp,
}: {
  readonly checkout: string;
  readonly androidHome: string;
  readonly avdHome: string;
  readonly runnerTemp: string;
},): Promise<EmulatorHandle> {
  /**
   The emulator's log file.
   */
  const logPath = join(
    runnerTemp,
    'emulator.log',
  );
  /**
   The emulator's log, opened for the child to write.
   */
  const logHandle = await open(
    logPath,
    'a',
  );
  /**
   The emulator process.
   */
  const child = spawn(
    join(
      androidHome,
      EMULATOR_PACKAGE,
      'emulator',
    ),
    [...emulatorArgumentsOf({ avdName: ANDROID_AVD_NAME, },),],
    {
      cwd: checkout,
      env: {
        ...process.env,
        ANDROID_HOME: androidHome,
        ANDROID_SDK_ROOT: androidHome,
        ANDROID_AVD_HOME: avdHome,
        ANDROID_EMU_CRASH_REPORTING_DATABASE: join(
          runnerTemp,
          'emulator-crash-reports',
        ),
        ANDROID_EMULATOR_WAIT_TIME_BEFORE_KILL: '90',
      },
      stdio: [
        'ignore',
        logHandle.fd,
        logHandle.fd,
      ],
    },
  );
  return {
    child,
    adb: join(
      androidHome,
      'platform-tools',
      'adb',
    ),
    logPath,
    async [Symbol.asyncDispose](): Promise<void> {
      await stopEmulator({
        child,
        adb: join(
          androidHome,
          'platform-tools',
          'adb',
        ),
        logPath,
      },);
      await logHandle.close();
    },
  };
}

//endregion Boot and stop
