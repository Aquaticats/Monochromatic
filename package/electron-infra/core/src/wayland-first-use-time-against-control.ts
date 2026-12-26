/**
 How soon an Electron app's window has drawn and answered its first use, against an empty Electron window.

 The app and an empty Electron window are started into one headless nested Wayland compositor in turns. A turn's count
 is processor time of the app's processes, summed over every live thread of every process in its process group from
 Linux's scheduler counts, from the main process start until its window is listed and its first input answer is observed.
 Processor time holds no time waiting for a processor, so a loaded machine stretches it far less than the clock; the
 empty window pays the same Electron and compositor cost, and the bound is on their ratio. The app gets none of the
 desktop's variables, its own home, and a proxy that answers nothing, so no window appears on anybody's screen and no
 request leaves the machine.

 @example
 ```ts
 await expectFirstUseWithinTimesOfAnEmptyWindow({
   what: 'the counter app',
   packageRoot: process.cwd(),
   mostTimes: 2,
   statePathEnvironmentVariable: 'APP_STATE',
   firstUse: { commands: ['key tab', 'key space'], expected: { count: 1 } },
 });
 ```

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { expectWithinTimesOfControl, } from '@monochromatic-dev/test-harness-core/ts/time-against-control-with-report.ts';

import {
  defaultAppDir,
  defaultNestedWaylandBinary,
  defaultRepoRoot,
  type WaylandBoundaryFixture,
  type WaylandPlaced,
  valueOrMadeFromPlace,
} from './wayland-constants.js';
import { assertPathAccessible, } from './wayland-control.js';
import { emptyElectronWindowSource, } from './wayland-empty-electron-window.js';
import {
  processorMsUntilEmptyWindowDrawn,
  processorMsUntilFirstUseAnswered,
} from './wayland-first-use-turn.js';
import {
  createWaylandFixture,
  electronBinaryPath,
} from './wayland-process.js';
import type { ExpectedObservedState, } from './wayland-state.js';
import { startTimedWaylandSession, } from './wayland-timed-session.js';

//region Options

/**
 How a person's first use of the app is performed and what state proves it was answered.

 @example
 ```ts
 const firstUse: WaylandFirstUse = { commands: ['key tab', 'key space'], expected: { count: 1 } };
 ```
 */
export type WaylandFirstUse = {
  /**
   Compositor commands, in order, that perform the first use after the window is drawn.
   */
  readonly commands?: readonly string[];
  /**
   State file entries, when given, that the app shows once its window is ready for input, before the commands are sent.
   */
  readonly shownBefore?: ForeignBorrowed<ExpectedObservedState>;
  /**
   State file entries the app must show once that first use is answered.
   */
  readonly expected: ForeignBorrowed<ExpectedObservedState>;
};

/**
 What the first-use speed comparison is told.

 @example
 ```ts
 const options: FirstUseWithinTimesOfAnEmptyWindowOptions = {
   what: 'the counter app',
   packageRoot: process.cwd(),
   mostTimes: 2,
   statePathEnvironmentVariable: 'APP_STATE',
   firstUse: { commands: ['key space'], expected: { count: 1 } },
 };
 ```
 */
export type FirstUseWithinTimesOfAnEmptyWindowOptions = {
  /**
   What is timed, in words that begin the report.
   */
  readonly what: string;
  /**
   Package directory used as the task's working directory.
   */
  readonly packageRoot: string;
  /**
   Most the app's fastest turn may take, as a multiple of the empty Electron window's.
   */
  readonly mostTimes: number;
  /**
   Environment variable that tells the app where its observed state file is.
   */
  readonly statePathEnvironmentVariable: string;
  /**
   How the first use is performed and what state proves it was answered, or a function of the run's throwaway fixture
   place that makes it after the app's folder there is ready.
   */
  readonly firstUse: WaylandPlaced<WaylandFirstUse>;
  /**
   Counted turns of each side before the first verdict.
   */
  readonly rounds?: number;
  /**
   Variables the app under test reads, or a function of the run's throwaway fixture place that makes them.
   */
  readonly appEnvironment?: WaylandPlaced<Readonly<Record<string, string>>>;
  /**
   Repository root, defaulting from the package root.
   */
  readonly repoRoot?: string;
  /**
   Staged app directory, defaulting to `dist/app`.
   */
  readonly appDir?: string;
  /**
   Nested compositor, defaulting to the one this checkout builds.
   */
  readonly nestedWaylandBinary?: string;
  /**
   Electron's program, defaulting to the installed one.
   */
  readonly electron?: string;
};

//endregion Options

//region The comparison

/**
 Times an Electron app until its window has drawn and its first use is answered, in turns with an empty Electron
 window in the same compositor, and fails when the app's fastest turn took more of the processor than `mostTimes` the
 empty window's. The first subject turn prints the state it saw when the first use was answered.

 @param what - which app, in words that begin the report

 @param packageRoot - package directory used as the task's working directory

 @param mostTimes - most the app may take, as a multiple of the empty window

 @param statePathEnvironmentVariable - variable that tells the app where its observed state file is

 @param firstUse - compositor commands and expected state of the app's first answered use

 @param rounds - counted turns of each side before the first verdict

 @param appEnvironment - variables the app under test reads

 @param repoRoot - repository root, defaulting from the package root

 @param appDir - staged app directory, defaulting to `dist/app`

 @param nestedWaylandBinary - compositor, defaulting to the one this checkout builds

 @param electron - Electron's program, defaulting to the installed one

 @throws Error on a system that is not Linux, or when an app never answers its first use

 @throws TimeAgainstControlError when the app stays over the bound

 @example
 ```ts
 await expectFirstUseWithinTimesOfAnEmptyWindow({
   what: 'the counter app',
   packageRoot: process.cwd(),
   mostTimes: 2,
   statePathEnvironmentVariable: 'APP_STATE',
   firstUse: { commands: ['key tab', 'key space'], expected: { count: 1 } },
 });
 ```
 */
export async function expectFirstUseWithinTimesOfAnEmptyWindow(
  {
    what,
    packageRoot,
    mostTimes,
    statePathEnvironmentVariable,
    firstUse,
    rounds,
    appEnvironment = {},
    repoRoot = defaultRepoRoot({ packageRoot, },),
    appDir = defaultAppDir({ packageRoot, },),
    nestedWaylandBinary = defaultNestedWaylandBinary({ repoRoot, },),
    electron = electronBinaryPath(),
  }: FirstUseWithinTimesOfAnEmptyWindowOptions,
): Promise<void> {
  if (process.platform !== 'linux')
    throw new Error('The first-use speed test only runs on Linux.',);
  await assertPathAccessible({
    path: appDir,
    label: 'staged Electron app',
  },);
  await assertPathAccessible({
    path: nestedWaylandBinary,
    label: 'nested Wayland compositor binary',
  },);
  /**
   Folders of the run.
   */
  await using fixture: WaylandBoundaryFixture = await createWaylandFixture();
  /**
   Throwaway folder pair the caller may fill before the app starts.
   */
  const place = {
    homePath: fixture.homePath,
    root: fixture.root,
  };
  /**
   Variables the app gets, made from the fixture when the caller gave a function.
   */
  const resolvedAppEnvironment = await valueOrMadeFromPlace({
    place,
    value: appEnvironment,
  },);
  /**
   First use after the caller made it from the fixture.
   */
  const resolvedFirstUse = await valueOrMadeFromPlace({
    place,
    value: firstUse,
  },);
  /**
   The compositor, hosting nothing but its sleeping Node process, with the session it gives to the apps timed into it.
   */
  await using session = await startTimedWaylandSession({
    fixture,
    nestedWaylandBinary,
  },);
  /**
   What every timed app gets.
   */
  const appSessionEnv = {
    ...resolvedAppEnvironment,
    ...session.sessionEnv,
    WAYLAND_DISPLAY: session.display,
    DBUS_SESSION_BUS_ADDRESS: session.bus,
  };
  /**
   What the empty Electron window gets: the session without the app's own variables.
   */
  const emptyWindowEnv = {
    ...session.sessionEnv,
    WAYLAND_DISPLAY: session.display,
    DBUS_SESSION_BUS_ADDRESS: session.bus,
  };
  /**
   The empty window's main process.
   */
  const emptyWindowPath = join(
    fixture.root,
    'empty-window.cjs',
  );
  await writeFile(
    emptyWindowPath,
    emptyElectronWindowSource(),
  );
  /**
   Where the timed apps' output goes.
   */
  const logPath = join(
    fixture.root,
    'timed-apps.log',
  );
  /**
   Every turn of each side, in the order taken.
   */
  const turns = {
    app: [] as number[],
    emptyWindow: [] as number[],
  };
  /**
   How many subject turns have started, so each turn gets a state file of its own.
   */
  const subjectTurns = { started: 0, };
  /**
   Whether the state the first answered use showed has been printed.
   */
  const seen = { printed: false, };
  /**
   Takes one subject turn and records its processor time.

   @returns processor milliseconds until the first use was answered

   @example
   ```ts
   await appTurn();
   ```
   */
  async function appTurn(): Promise<number> {
    /**
     State file of this turn, so no earlier turn's answer can be read as this one's.
     */
    const statePath = join(
      fixture.root,
      `state-${String(subjectTurns.started,)}.json`,
    );
    subjectTurns.started += 1;
    /**
     The app's answer and processor time at it.
     */
    const answer = await processorMsUntilFirstUseAnswered({
      appDir,
      appSessionEnv,
      commands: resolvedFirstUse.commands ?? [],
      electron,
      expected: resolvedFirstUse.expected,
      ...(resolvedFirstUse.shownBefore === undefined ? {} : { shownBefore: resolvedFirstUse.shownBefore, }),
      logPath,
      socketPath: fixture.socketPath,
      statePath,
      statePathEnvironmentVariable,
    },);
    if (!seen.printed) {
      seen.printed = true;
      process.stdout
        .write(`FIRST USE | ${what} | answered showing ${JSON.stringify(answer.observedState,)}\n`,);
    }
    turns.app
      .push(Math.round(answer.processorMs,),);
    return answer.processorMs;
  }
  /**
   Takes one control turn of the empty Electron window and records its processor time.

   @returns processor milliseconds until the compositor listed its window

   @example
   ```ts
   await emptyWindowTurn();
   ```
   */
  async function emptyWindowTurn(): Promise<number> {
    /**
     Processor time of the empty window's processes at its drawn window.
     */
    const processorMs = await processorMsUntilEmptyWindowDrawn({
      electron,
      emptyWindowEnv,
      emptyWindowPath,
      logPath,
      socketPath: fixture.socketPath,
    },);
    turns.emptyWindow
      .push(Math.round(processorMs,),);
    return processorMs;
  }
  /**
   Writes every turn when the comparison is over, passed or not.
   */
  using _turnsWritten = {
    [Symbol.dispose](): void {
      process.stdout
        .write(`FIRST USE TURNS | ${what} | processor ms ${JSON.stringify(turns.app,)} against ${JSON.stringify(turns.emptyWindow,)} (the first of each is a warm-up and is not counted)\n`,);
    },
  };
  await expectWithinTimesOfControl({
    what: `the first use of ${what}`,
    subject: appTurn,
    control: emptyWindowTurn,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
  },);
}

//endregion The comparison
