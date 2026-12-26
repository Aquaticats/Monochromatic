/**
 How soon a hosted Electron app shows its first window: from its start until the nested compositor lists a window.

 One headless compositor hosts nothing but a sleeping Node process, and the app under test and the smallest Electron
 window are started into it in turns as further clients. An absolute time says nothing on a shared runner, so the app is
 judged by how many times the smallest window's time it takes, which is what its own code adds to Electron.

 @example
 ```ts
 await expectFirstWindowWithinTimesOfSmallest({ what: 'the counter app', packageRoot: process.cwd(), mostTimes: 2, });
 ```

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { expectWithinTimesOfControl, } from '@monochromatic-dev/test-harness-core/ts/time-against-control-with-report.ts';

import {
  defaultAppDir,
  defaultNestedWaylandBinary,
  defaultRepoRoot,
  offlineProxySwitch,
  type WaylandBoundaryFixture,
} from './wayland-constants.js';
import { assertPathAccessible, } from './wayland-control.js';
import { emptyElectronWindowSource, } from './wayland-empty-electron-window.js';
import { millisecondsToFirstWindow, } from './wayland-first-window-of-one-start.js';
import {
  createWaylandFixture,
  electronBinaryPath,
} from './wayland-process.js';
import { startTimedWaylandSession, } from './wayland-timed-session.js';

//region The comparison

/**
 Times an Electron app until its first window, in turns with the smallest Electron window in the same compositor, and
 fails when the app's fastest turn took more than `mostTimes` the smallest window's.

 @param what - which app, in words that begin the report

 @param packageRoot - package directory used as the task's working directory

 @param mostTimes - most the app may take, as a multiple of the smallest window

 @param rounds - counted turns of each side before the first verdict

 @param appEnvironment - variables the app under test reads

 @param repoRoot - repository root, defaulting from the package root

 @param appDir - staged app directory, defaulting to `dist/app`

 @param nestedWaylandBinary - compositor, defaulting to the one this checkout builds

 @param electron - Electron's program, defaulting to the installed one

 @example
 ```ts
 await expectFirstWindowWithinTimesOfSmallest({ what: 'the counter app', packageRoot: process.cwd(), mostTimes: 2, });
 ```
 */
export async function expectFirstWindowWithinTimesOfSmallest(
  {
    what,
    packageRoot,
    mostTimes,
    rounds = 5,
    appEnvironment = {},
    repoRoot = defaultRepoRoot({ packageRoot, },),
    appDir = defaultAppDir({ packageRoot, },),
    nestedWaylandBinary = defaultNestedWaylandBinary({ repoRoot, },),
    electron = electronBinaryPath(),
  }: {
    readonly what: string;
    readonly packageRoot: string;
    readonly mostTimes: number;
    readonly rounds?: number;
    readonly appEnvironment?: Readonly<Record<string, string>>;
    readonly repoRoot?: string;
    readonly appDir?: string;
    readonly nestedWaylandBinary?: string;
    readonly electron?: string;
  },
): Promise<void> {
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
    ...appEnvironment,
    ...session.sessionEnv,
    WAYLAND_DISPLAY: session.display,
    DBUS_SESSION_BUS_ADDRESS: session.bus,
  };
  /**
   The smallest window's main process.
   */
  const smallestPath = join(
    fixture.root,
    'smallest-window.cjs',
  );
  await writeFile(
    smallestPath,
    emptyElectronWindowSource(),
  );
  /**
   What the smallest window gets: the session without the app's own variables.
   */
  const smallestEnv = {
    ...session.sessionEnv,
    WAYLAND_DISPLAY: session.display,
    DBUS_SESSION_BUS_ADDRESS: session.bus,
  };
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
    smallest: [] as number[],
  };
  /**
   Takes one turn of one side and records it.

   @param side - whose turn it is

   @returns the milliseconds until the compositor listed a window

   @example
   ```ts
   await turn('smallest',);
   ```
   */
  async function turn(side: 'app' | 'smallest',): Promise<number> {
    /**
     What the turn took.
     */
    const ms = await millisecondsToFirstWindow({
      electron,
      args: [
        offlineProxySwitch,
        side === 'app' ? appDir : smallestPath,
      ],
      env: side === 'app' ? appSessionEnv : smallestEnv,
      socketPath: fixture.socketPath,
      logPath,
    },);
    turns[side]
      .push(Math.round(ms,),);
    return ms;
  }
  // The first start of each fills caches that later starts read, so it is not counted.
  await turn('app',);
  await turn('smallest',);
  /**
   Writes every turn when the comparison is over, passed or not.
   */
  using _turnsWritten = {
    [Symbol.dispose](): void {
      process.stdout
        .write(`FIRST WINDOW | ${what} | ms ${JSON.stringify(turns.app,)} against ${JSON.stringify(turns.smallest,)} (the first of each not counted)\n`,);
    },
  };
  await expectWithinTimesOfControl({
    what: `the first window of ${what}`,
    subject: async function appTurn(): Promise<number> {
      return await turn('app',);
    },
    control: async function smallestTurn(): Promise<number> {
      return await turn('smallest',);
    },
    mostTimes,
    rounds,
  },);
}

//endregion The comparison
