/**
 One timed turn of an Electron app until its window has answered its first use, or of an empty Electron window until
 its window is drawn, in the nested Wayland compositor.

 Both turns count the processor time of every live thread of every process in the app's process group from Linux's
 scheduler counts, from the main process start until the turn's answer. The app is ended when the turn returns.

 @module
 */

import type { ChildProcess, } from 'node:child_process';
import {
  open,
  readFile,
} from 'node:fs/promises';
import { setTimeout as wait, } from 'node:timers/promises';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import {
  offlineProxySwitch,
  windowReadyDeadlineMs,
} from './wayland-constants.js';
import {
  expectOkControlCommand,
  listsAWindow,
  sendControlCommand,
} from './wayland-control.js';
import {
  startedElectronProcess,
  textOf,
  waitForNoWindow,
} from './wayland-first-window-of-one-start.js';
import { processorMsOfProcessGroup, } from './wayland-processor-time.js';
import {
  waitForObservedState,
  type ExpectedObservedState,
} from './wayland-state.js';

//region Constants

/**
 How long the compositor's window list and the app's state file are left alone between two looks while a window is
 timed, in milliseconds: short beside a window start so the reading lands close to its answer, long enough that the
 test process does not spend its own time polling.
 */
const LOOK_EVERY_WHILE_TIMING_MS = 2;

//endregion Constants

//region Shapes

/**
 What one answered first-use turn showed and cost.

 @example
 ```ts
 const answer: FirstUseAnswer = { observedState: { count: 1 }, processorMs: 12.5 };
 ```
 */
export type FirstUseAnswer = {
  /**
   State the app wrote once its first use was answered.
   */
  readonly observedState: unknown;
  /**
   Processor milliseconds the app's processes used until that answer.
   */
  readonly processorMs: number;
};

//endregion Shapes

//region Waiting for the window

/**
 Waits until the compositor lists a window of the app, or fails when the app ends or the deadline passes.

 @param child - the app's main process, whose end ends the wait

 @param socketPath - compositor control socket

 @param logPath - file the app's output was added to

 @throws Error when the app ends or the deadline passes before the compositor lists a window

 @example
 ```ts
 await waitForListedWindowOfTheApp({ child, socketPath, logPath });
 ```
 */
async function waitForListedWindowOfTheApp(
  {
    child,
    logPath,
    socketPath,
  }: {
    readonly child: ChildProcess;
    readonly logPath: string;
    readonly socketPath: string;
  },
): Promise<void> {
  /**
   When waiting must fail.
   */
  const deadline = performance.now() + windowReadyDeadlineMs;
  /* oxlint-disable eslint/no-await-in-loop -- each look waits for the compositor's answer and pauses before the next. */
  while (!listsAWindow({ reply: await sendControlCommand({
    command: 'windows',
    socketPath,
  },), })) {
    if ((child.exitCode !== null) || (child.signalCode !== null))
      throw new Error(`The app ended before it opened a window:\n${await textOf(logPath,)}`,);
    if (performance.now() > deadline)
      throw new Error(`No window within ${String(windowReadyDeadlineMs,)}ms:\n${await textOf(logPath,)}`,);
    await wait(LOOK_EVERY_WHILE_TIMING_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

//endregion Waiting for the window

//region The two turns

/**
 Starts the app, waits until its window is drawn and its first use is answered, reads its processor time, and ends it.

 @param appDir - staged app directory

 @param appSessionEnv - variables the app gets

 @param commands - compositor commands that perform the first use, in order

 @param electron - Electron's program

 @param expected - state entries proving the first use was answered

 @param shownBefore - state entries, when given, the app shows once its window is ready for input

 @param logPath - file the app's output is added to

 @param socketPath - compositor control socket

 @param statePath - state file this turn reads

 @param statePathEnvironmentVariable - variable that tells the app where its state file is

 @returns the state the app showed and its processor time at the answer

 @throws Error when the app never opens a window, never answers its first use, or has no readable processor time

 @example
 ```ts
 const answer = await processorMsUntilFirstUseAnswered({ appDir, appSessionEnv, commands, electron, expected, logPath, socketPath, statePath, statePathEnvironmentVariable });
 ```
 */
export async function processorMsUntilFirstUseAnswered(
  {
    appDir,
    appSessionEnv,
    commands,
    electron,
    expected,
    logPath,
    shownBefore,
    socketPath,
    statePath,
    statePathEnvironmentVariable,
  }: {
    readonly appDir: string;
    readonly appSessionEnv: Readonly<Record<string, string>>;
    readonly commands: readonly string[];
    readonly electron: string;
    readonly expected: ForeignBorrowed<ExpectedObservedState>;
    readonly logPath: string;
    readonly shownBefore?: ForeignBorrowed<ExpectedObservedState>;
    readonly socketPath: string;
    readonly statePath: string;
    readonly statePathEnvironmentVariable: string;
  },
): Promise<FirstUseAnswer> {
  await waitForNoWindow(socketPath,);
  /**
   The file this turn's output is added to.
   */
  await using log = await open(
    logPath,
    'a',
  );
  /**
   The app, ended when this turn is over.
   */
  await using running = startedElectronProcess({
    electron,
    args: [
      offlineProxySwitch,
      appDir,
    ],
    env: {
      ...appSessionEnv,
      [statePathEnvironmentVariable]: statePath,
    },
    output: log.fd,
  },);
  /**
   Its main process.
   */
  const { child, } = running;
  await waitForListedWindowOfTheApp({
    child,
    logPath,
    socketPath,
  },);
  if (shownBefore !== undefined) {
    await waitForObservedState({
      expected: shownBefore,
      pollEveryMs: LOOK_EVERY_WHILE_TIMING_MS,
      statePath,
    },);
  }
  for (const command of commands) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- input events are order-dependent, so each command must be answered before the next is sent.
    await expectOkControlCommand({
      command,
      socketPath,
    },);
  }
  await waitForObservedState({
    expected,
    pollEveryMs: LOOK_EVERY_WHILE_TIMING_MS,
    statePath,
  },);
  /**
   State the app wrote once its first use was answered.
   */
  const observedState: unknown = JSON.parse(await readFile(
    statePath,
    'utf8',
  ),);
  if (child.pid === undefined)
    throw new Error('The app process had no process number after it answered its first use.',);
  /**
   Processor time of the app's processes at the answer.
   */
  const processorMs = await processorMsOfProcessGroup({ pgid: child.pid, },);
  return {
    observedState,
    processorMs,
  };
}

/**
 Starts the empty Electron window, waits until the compositor lists its drawn window, reads its processor time, and
 ends it.

 @param electron - Electron's program

 @param emptyWindowEnv - variables the empty window gets

 @param emptyWindowPath - main-process source of the empty window

 @param logPath - file its output is added to

 @param socketPath - compositor control socket

 @returns processor milliseconds until the compositor listed its window

 @throws Error when the empty window never opens a window or has no readable processor time

 @example
 ```ts
 const ms = await processorMsUntilEmptyWindowDrawn({ electron, emptyWindowEnv, emptyWindowPath, logPath, socketPath });
 ```
 */
export async function processorMsUntilEmptyWindowDrawn(
  {
    electron,
    emptyWindowEnv,
    emptyWindowPath,
    logPath,
    socketPath,
  }: {
    readonly electron: string;
    readonly emptyWindowEnv: Readonly<Record<string, string>>;
    readonly emptyWindowPath: string;
    readonly logPath: string;
    readonly socketPath: string;
  },
): Promise<number> {
  await waitForNoWindow(socketPath,);
  /**
   The file this turn's output is added to.
   */
  await using log = await open(
    logPath,
    'a',
  );
  /**
   The empty window, ended when this turn is over.
   */
  await using running = startedElectronProcess({
    electron,
    args: [
      offlineProxySwitch,
      emptyWindowPath,
    ],
    env: emptyWindowEnv,
    output: log.fd,
  },);
  /**
   Its main process.
   */
  const { child, } = running;
  await waitForListedWindowOfTheApp({
    child,
    logPath,
    socketPath,
  },);
  if (child.pid === undefined)
    throw new Error('The empty window process had no process number after its window was listed.',);
  return await processorMsOfProcessGroup({ pgid: child.pid, },);
}

//endregion The two turns
