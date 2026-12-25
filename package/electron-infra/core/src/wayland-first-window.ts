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

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  open,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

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
  windowReadyDeadlineMs,
  type WaylandBoundaryFixture,
} from './wayland-constants.js';
import {
  assertPathAccessible,
  listsAWindow,
  sendControlCommand,
  waitForPath,
} from './wayland-control.js';
import {
  createWaylandFixture,
  electronBinaryPath,
  waitForSuccessfulExit,
} from './wayland-process.js';

//region Constants

/**
 How long the hosted process waits to be told to stop before it ends on its own, in milliseconds: longer than the push
 checks let one package's task run (`TASK_LIMIT_MILLISECONDS`, twenty minutes, in `monorepo-task/core-exec`), so that a
 test that was killed leaves no process for good.
 */
const HOSTED_PROCESS_LIMIT_MS = 1_800_000;

/**
 How long the compositor's list is left alone between two looks while an app is timed, in milliseconds.
 */
const LOOK_EVERY_WHILE_TIMING_MS = 2;

/**
 What the hosted Node process runs: it writes the display and the session bus the compositor gave it into the file it is
 given, which appears whole, and ends with status 0 once a file of that name with `.stop` after it is there, so that the
 compositor ends with status 0 too and kills nothing.
 */
const TELL_THE_SESSION = [
  "const { existsSync, renameSync, writeFileSync } = require('node:fs');",
  "writeFileSync(process.argv[1] + '.new', JSON.stringify([process.env.WAYLAND_DISPLAY, process.env.DBUS_SESSION_BUS_ADDRESS]));",
  "renameSync(process.argv[1] + '.new', process.argv[1]);",
  "setInterval(() => { if (existsSync(process.argv[1] + '.stop')) process.exit(0); }, 100);",
  `setTimeout(() => process.exit(1), ${String(HOSTED_PROCESS_LIMIT_MS,)});`,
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

//region One turn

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

/**
 Asks the compositor which windows it lists.

 @param socketPath - compositor control socket

 @returns its answer

 @example
 ```ts
 await windowsReply('/tmp/nws.sock');
 ```
 */
async function windowsReply(socketPath: string,): Promise<string> {
  return await sendControlCommand({
    command: 'windows',
    socketPath,
  },);
}

/**
 Waits until the compositor lists no window.

 @param socketPath - compositor control socket

 @throws Error when a window is still listed at the deadline

 @example
 ```ts
 await waitForNoWindow('/tmp/nws.sock');
 ```
 */
async function waitForNoWindow(socketPath: string,): Promise<void> {
  /**
   When waiting must fail.
   */
  const deadline = performance.now() + windowReadyDeadlineMs;
  /* oxlint-disable eslint/no-await-in-loop -- each look waits for the compositor's answer and pauses before the next. */
  while (listsAWindow({ reply: await windowsReply(socketPath,), },)) {
    if (performance.now() > deadline)
      throw new Error('A window of an earlier turn was still listed.',);
    await wait(LOOK_EVERY_WHILE_TIMING_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Ends an app and everything it started, and waits for its end.

 @param child - the app's main process, the leader of its process group

 @example
 ```ts
 await endProcessGroup(child);
 ```
 */
async function endProcessGroup(child: ChildProcess,): Promise<void> {
  if (child.pid === undefined) return;
  /**
   The main process's end, awaited even when the group is already gone.
   */
  const ended = (child.exitCode === null) && (child.signalCode === null)
    ? once(
      child,
      'exit',
    )
    : Promise.resolve([],);
  try {
    process.kill(
      -child.pid,
      'SIGKILL',
    );
  }
  catch (error) {
    /**
     Whether every process of the group has already ended, which `ESRCH` says.
     */
    const gone = Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ESRCH');
    if (!gone) throw error;
  }
  await ended;
}

/**
 Starts an app as the leader of a process group of its own, which is ended with the scope that holds it.

 @param electron - Electron's program

 @param args - Electron's arguments

 @param env - its whole environment

 @param output - open file its output is added to

 @returns the app's main process

 @example
 ```ts
 await using running = startedApp({ electron, args, env, output: log.fd, });
 ```
 */
function startedApp(
  {
    electron,
    args,
    env,
    output,
  }: {
    readonly electron: string;
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
    readonly output: number;
  },
): AsyncDisposable & { readonly child: ChildProcess; } {
  /**
   The app's main process.
   */
  const child = spawn(
    electron,
    [...args,],
    {
      env,
      detached: true,
      stdio: [
        'ignore',
        output,
        output,
      ],
    },
  );
  return {
    child,
    [Symbol.asyncDispose]: async function end(): Promise<void> {
      await endProcessGroup(child,);
    },
  };
}

/**
 Reads a file as text.

 @param path - the file

 @returns its text

 @example
 ```ts
 await textOf('/tmp/timed-apps.log');
 ```
 */
async function textOf(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Starts Electron with the arguments, answers how long the compositor took to list a window of it, and ends it.

 @param electron - Electron's program

 @param args - Electron's arguments

 @param env - its whole environment

 @param socketPath - compositor control socket

 @param logPath - file its output is added to

 @returns milliseconds from the start to the listed window

 @throws Error when the app ends or the deadline passes before a window is listed

 @example
 ```ts
 await millisecondsToFirstWindow({ args, env, socketPath, logPath, });
 ```
 */
async function millisecondsToFirstWindow(
  {
    electron,
    args,
    env,
    socketPath,
    logPath,
  }: {
    readonly electron: string;
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
    readonly socketPath: string;
    readonly logPath: string;
  },
): Promise<number> {
  await waitForNoWindow(socketPath,);
  /**
   The file every turn's output is added to.
   */
  await using log = await open(
    logPath,
    'a',
  );
  /**
   When the app was started.
   */
  const started = performance.now();
  /**
   The app, ended when this turn is over.
   */
  await using running = startedApp({
    electron,
    args,
    env,
    output: log.fd,
  },);
  /**
   Its main process.
   */
  const { child, } = running;
  /* oxlint-disable eslint/no-await-in-loop -- each look waits for the compositor's answer and pauses before the next. */
  while (!listsAWindow({ reply: await windowsReply(socketPath,), },)) {
    if ((child.exitCode !== null) || (child.signalCode !== null))
      throw new Error(`The app ended before it opened a window:\n${await textOf(logPath,)}`,);
    if ((performance.now() - started) > windowReadyDeadlineMs)
      throw new Error(`No window within ${String(windowReadyDeadlineMs,)}ms:\n${await textOf(logPath,)}`,);
    await wait(LOOK_EVERY_WHILE_TIMING_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return performance.now() - started;
}

//endregion One turn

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
