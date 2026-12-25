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

import { spawn, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import type {
  app,
  BrowserWindow,
} from 'electron';

import { expectWithinTimesOfControl, } from '@monochromatic-dev/test-harness-core/ts/time-against-control-with-report.ts';

import {
  defaultAppDir,
  defaultNestedWaylandBinary,
  defaultRepoRoot,
  headlessCompositorSwitches,
  nestedScreenSize,
  offlineProxySwitch,
  socketReadyDeadlineMs,
  type WaylandBoundaryFixture,
} from './wayland-constants.js';
import {
  assertPathAccessible,
  waitForPath,
} from './wayland-control.js';
import {
  millisecondsToFirstWindow,
  textOf,
} from './wayland-first-window-of-one-start.js';
import {
  createWaylandFixture,
  electronBinaryPath,
  waitForSuccessfulExit,
} from './wayland-process.js';

//region Constants

/**
 What the hosted Node process runs: it writes the display and the session bus the compositor gave it into the file it is
 given, which appears whole, and ends with status 0 once a file of that name with `.stop` after it is there, so that the
 compositor ends with status 0 too and kills nothing. It also ends, with status 1, when the session file, the test
 process whose number it was given or its compositor is gone. A process left behind holds the test's output open, and
 the push checks then wait for it to the end of their limit and say nothing of what failed.
 */
const TELL_THE_SESSION = [
  "const { existsSync, renameSync, writeFileSync } = require('node:fs');",
  'const [sessionPath, testPid] = process.argv.slice(1);',
  'const compositorPid = process.ppid;',
  "writeFileSync(sessionPath + '.new', JSON.stringify([process.env.WAYLAND_DISPLAY, process.env.DBUS_SESSION_BUS_ADDRESS]));",
  "renameSync(sessionPath + '.new', sessionPath);",
  'function testRuns() { try { process.kill(Number(testPid), 0); return true; } catch { return false; } }',
  'setInterval(() => {',
  "  if (existsSync(sessionPath + '.stop')) process.exit(0);",
  '  if (!existsSync(sessionPath) || !testRuns() || process.ppid !== compositorPid) process.exit(1);',
  '}, 100);',
].join('\n',);

//endregion Constants

//region The smallest Electron window

/**
 What the smallest Electron app runs: one sandboxed window on Wayland with one line in it. Its source is written into the
 test's folder, so it names nothing outside its parameter.

 @param electron - the `electron` module of the app's main process

 @example
 ```ts
 await openTheSmallestWindow(require('electron'));
 ```
 */
async function openTheSmallestWindow(electron: {
  readonly app: typeof app;
  readonly BrowserWindow: typeof BrowserWindow;
},): Promise<void> {
  /**
   Electron's app object.
   */
  const { app: electronApp, } = electron;
  /**
   Its command line switches.
   */
  const { commandLine, } = electronApp;
  commandLine.appendSwitch(
    'ozone-platform',
    'wayland',
  );
  electronApp.enableSandbox();
  await electronApp.whenReady();
  /**
   The window, sandboxed as the apps' windows are.
   */
  const shown = new electron.BrowserWindow({
    width: 800,
    height: 600,
    webPreferences: { sandbox: true, },
  },);
  await shown.loadURL('data:text/html,<p>smallest window</p>',);
}

//endregion The smallest Electron window

//region The session

/**
 Reads what the hosted process wrote about its session.

 @param said - the value its file holds

 @returns the Wayland display and the session bus address

 @throws Error when the file does not hold both

 @example
 ```ts
 sessionOf(['wayland-1', 'unix:path=/run/bus',]);
 ```
 */
function sessionOf(said: unknown,): readonly [
  string,
  string,
] {
  if (Array.isArray(said,)) {
    /**
     What the file holds.
     */
    const values: readonly unknown[] = said;
    /**
     The display and the bus, when the file holds both.
     */
    const [display, bus,] = values;
    if (((typeof display) === 'string') && ((typeof bus) === 'string')) return [
      display,
      bus,
    ];
  }
  throw new Error(`The compositor's session was not told: ${JSON.stringify(said,)}`,);
}

//endregion The session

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
   What every program in the session gets.
   */
  const sessionEnv = {
    PATH: process.env
      .PATH
      ?? '',
    HOME: fixture.homePath,
    XDG_RUNTIME_DIR: fixture.runtimePath,
    XDG_SESSION_TYPE: 'wayland',
    LANG: 'C.UTF-8',
    NO_COLOR: '1',
  };
  /**
   Where the hosted process says what the session is.
   */
  const sessionPath = join(
    fixture.root,
    'session.json',
  );
  /**
   The compositor, hosting the sleeping Node process.
   */
  const host = spawn(
    nestedWaylandBinary,
    [
      ...headlessCompositorSwitches,
      '--socket',
      fixture.socketPath,
      '--size',
      nestedScreenSize,
      '--',
      process.execPath,
      '--eval',
      TELL_THE_SESSION,
      sessionPath,
      String(process.pid,),
    ],
    {
      env: sessionEnv,
      stdio: 'inherit',
    },
  );
  /**
   Ends the compositor when the test is over, passed or not: the hosted process is told to stop, and the compositor ends
   with it.
   */
  await using _hostEnd = {
    async [Symbol.asyncDispose](): Promise<void> {
      await writeFile(
        `${sessionPath}.stop`,
        '',
      );
      await waitForSuccessfulExit({ child: host, },);
    },
  };
  await waitForPath({
    path: sessionPath,
    deadlineMs: socketReadyDeadlineMs,
  },);
  /**
   What the hosted process wrote.
   */
  const saidByTheHost: unknown = JSON.parse(await textOf(sessionPath,),);
  /**
   The display and the session bus the compositor gave.
   */
  const [display, bus,] = sessionOf(saidByTheHost,);
  /**
   What every timed app gets.
   */
  const appSessionEnv = {
    ...appEnvironment,
    ...sessionEnv,
    WAYLAND_DISPLAY: display,
    DBUS_SESSION_BUS_ADDRESS: bus,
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
    `(${openTheSmallestWindow.toString()})(require('electron'));\n`,
  );
  /**
   What the smallest window gets: the session without the app's own variables.
   */
  const smallestEnv = {
    ...sessionEnv,
    WAYLAND_DISPLAY: display,
    DBUS_SESSION_BUS_ADDRESS: bus,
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
