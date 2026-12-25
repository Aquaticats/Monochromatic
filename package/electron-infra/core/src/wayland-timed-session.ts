/**
 One headless nested Wayland compositor hosting nothing but a sleeping Node process, and the display and session bus it
 gives to the apps started into it in timed turns.

 The hosted Node process writes the display and the session bus the compositor gave it into the file it is given, which
 appears whole, and ends with status 0 once a file of that name with `.stop` after it is there, so that the compositor
 ends with status 0 too and kills nothing. It also ends, with status 1, when the session file, the test process whose
 number it was given or its compositor is gone. A process left behind holds the test's output open, and the push checks
 then wait for it to the end of their limit and say nothing of what failed.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  headlessCompositorSwitches,
  nestedScreenSize,
  socketReadyDeadlineMs,
  type WaylandBoundaryFixture,
} from './wayland-constants.js';
import { waitForPath, } from './wayland-control.js';
import { waitForSuccessfulExit, } from './wayland-process.js';

//region Constants

/**
 What the hosted Node process runs: it writes the display and the session bus the compositor gave it into the file it
 is given, which appears whole, and ends with status 0 once a file of that name with `.stop` after it is there, so that
 the compositor ends with status 0 too and kills nothing. It also ends, with status 1, when the session file, the test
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

//region The session

/**
 What every program started into the compositor's session gets.
 */
export type TimedWaylandSession = {
  /**
   The compositor process.
   */
  readonly host: ChildProcess;
  /**
   Variables every program in the session gets.
   */
  readonly sessionEnv: Readonly<Record<string, string>>;
  /**
   The Wayland display the compositor gave the session.
   */
  readonly display: string;
  /**
   The session bus address the compositor gave the session.
   */
  readonly bus: string;
  /**
   Ends the hosted process and waits for the compositor to end with it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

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
 Starts one headless nested Wayland compositor hosting nothing but a sleeping Node process, and answers the session it
 gives to the programs timed into it.

 @param nestedWaylandBinary - the nested compositor binary

 @param fixture - folders and control socket of this run

 @returns the running session and its display and bus

 @throws Error when the compositor ends or the session file stays absent

 @example
 ```ts
 await using session = await startTimedWaylandSession({ nestedWaylandBinary, fixture });
 ```
 */
export async function startTimedWaylandSession(
  {
    fixture,
    nestedWaylandBinary,
  }: {
    readonly fixture: WaylandBoundaryFixture;
    readonly nestedWaylandBinary: string;
  },
): Promise<TimedWaylandSession> {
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
   Ends the compositor when the session scope ends, passed or not: the hosted process is told to stop, and the
   compositor ends with it.
   */
  async function endTheSession(): Promise<void> {
    await writeFile(
      `${sessionPath}.stop`,
      '',
    );
    await waitForSuccessfulExit({ child: host, },);
  }
  try {
    await waitForPath({
      path: sessionPath,
      deadlineMs: socketReadyDeadlineMs,
    },);
    /**
     What the hosted process wrote.
     */
    const saidByTheHost: unknown = JSON.parse(await readFile(
      sessionPath,
      'utf8',
    ),);
    /**
     The display and the session bus the compositor gave.
     */
    const [display, bus,] = sessionOf(saidByTheHost,);
    return {
      host,
      sessionEnv,
      display,
      bus,
      [Symbol.asyncDispose]: endTheSession,
    };
  }
  catch (error: unknown) {
    try {
      await endTheSession();
    }
    catch (endError: unknown) {
      throw new Error(
        `The compositor's session failed to start (${String(error,)}) and could not be ended: ${String(endError,)}`,
        { cause: endError, },
      );
    }
    throw error;
  }
}

//endregion The session
