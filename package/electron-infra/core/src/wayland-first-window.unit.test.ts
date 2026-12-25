/**
 Cases for how soon a hosted app shows its first window: a stand-in compositor that lists a window while the stand-in
 app runs, so what is timed is the start of a Node process and the delay the app is told to take.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { expectFirstWindowWithinTimesOfSmallest, } from '../dist/final/node/index.mjs';

/**
 How long the stand-in app takes before its window is listed, in milliseconds, unless it is told to take longer.
 */
const STAND_IN_DELAY_MS = 50;

/**
 How much longer the slow stand-in app is told to take, in milliseconds: several times what starting it takes, so that
 a comparison with the smallest window cannot miss it.
 */
const SLOW_EXTRA_MS = 600;

/**
 Most a stand-in app may take of the smallest window in the cases here; both are the same program, so the ratio of their
 fastest turns is near one unless one is told to wait.
 */
const MOST_TIMES = 3;

/**
 Longest one case may run: the slow app takes every turn it is allowed.
 */
const CASE_LIMIT_MS = 60_000;

/**
 How long after a comparison its hosted process may still be there, in milliseconds: it looks every tenth of a second
 whether anyone is left to stop it.
 */
const LEFT_BEHIND_AFTER_MS = 5_000;

/**
 How long is left between two looks for a process that should be gone, in milliseconds.
 */
const LOOK_AGAIN_MS = 50;

/**
 Writes an executable Node script.

 @param path - where

 @param lines - its lines

 @example
 ```ts
 await writeStandIn('/tmp/stand-in', ['process.exit(0);',]);
 ```
 */
async function writeStandIn(path: string, lines: readonly string[],): Promise<void> {
  await writeFile(path, `#!${process.execPath}\n${lines.join('\n',)}\n`,);
  await chmod(path, 0o755,);
}

/**
 A stand-in compositor and app in a folder of their own.

 @returns the folder, which is removed when the scope ends, the compositor, the app's program and the staged app folder

 @example
 ```ts
 await using standIns = await makeStandIns();
 ```
 */
async function makeStandIns(): Promise<AsyncDisposable & {
  readonly root: string;
  readonly compositor: string;
  readonly app: string;
  readonly appDir: string;
}> {
  /**
   The case's folder.
   */
  const directory = await usingTempDirectory({ prefix: 'electron-first-window-', },);
  /**
   Where the running app says its process id.
   */
  const pidPath = join(directory.path, 'app.pid',);
  /**
   The stand-in compositor: it runs the hosted command with a display of its own, says that command's process id, lists
   a window while the app's process lives, and ends with the hosted command's status. When a file named `die` lies in
   its folder, it ends at its first listed window instead, leaving the hosted command behind, as a compositor that
   crashed would.
   */
  const compositor = join(directory.path, 'compositor',);
  await writeStandIn(compositor, [
    "const { createServer } = require('node:net');",
    "const { spawn } = require('node:child_process');",
    "const { existsSync, readFileSync, writeFileSync } = require('node:fs');",
    'const argv = process.argv.slice(2);',
    "const socketPath = argv[argv.indexOf('--socket') + 1];",
    "const hosted = argv.slice(argv.indexOf('--') + 1);",
    `function appRuns() { try { const pid = Number(readFileSync(${JSON.stringify(pidPath,)}, 'utf8')); if (!(pid > 0)) return false; process.kill(pid, 0); return true; } catch { return false; } }`,
    'const server = createServer((connection) => {',
    "  connection.setEncoding('utf8');",
    "  connection.on('error', () => {});",
    "  connection.once('data', (chunk) => {",
    `    if (appRuns() && existsSync(${JSON.stringify(join(directory.path, 'die',),)})) process.exit(3);`,
    String.raw`    if (String(chunk).trim() === 'windows') connection.end(appRuns() ? 'ok 1 stand-in window\n' : 'ok 0\n');`,
    String.raw`    else connection.end('ok\n');`,
    '  });',
    '});',
    'server.listen(socketPath, () => {',
    "  const host = spawn(hosted[0], hosted.slice(1), { env: { ...process.env, WAYLAND_DISPLAY: 'wayland-stand-in', DBUS_SESSION_BUS_ADDRESS: 'unix:path=/stand-in' }, stdio: 'inherit' });",
    `  writeFileSync(${JSON.stringify(join(directory.path, 'hosted.pid',),)}, String(host.pid));`,
    "  host.on('exit', (code) => { server.close(); process.exit(code ?? 1); });",
    '});',
  ],);
  /**
   The stand-in for Electron: it says its process id once its window would show, and stays until it is killed.
   */
  const app = join(directory.path, 'electron',);
  await writeStandIn(app, [
    "const { renameSync, writeFileSync } = require('node:fs');",
    "if (process.env.STAND_IN_ENDS === '1') process.exit(0);",
    // The file appears whole, so that no look finds it half written after its writer was ended.
    `function show() { writeFileSync(${JSON.stringify(`${pidPath}.new`,)}, String(process.pid)); renameSync(${JSON.stringify(`${pidPath}.new`,)}, ${JSON.stringify(pidPath,)}); }`,
    `setTimeout(show, Number(process.env.STAND_IN_EXTRA_MS ?? 0) + ${String(STAND_IN_DELAY_MS,)});`,
    'setInterval(() => {}, 1000);',
  ],);
  /**
   The staged app folder, which the harness only checks for.
   */
  const appDir = join(directory.path, 'app',);
  await mkdir(appDir,);
  return {
    root: directory.path,
    compositor,
    app,
    appDir,
    [Symbol.asyncDispose]: async function remove(): Promise<void> {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 Times the stand-in app.

 @param standIns - the stand-in compositor and app

 @param appEnvironment - variables the app under test reads

 @returns what was thrown, or an empty string when the comparison passed

 @example
 ```ts
 await comparisonSaid({ standIns, appEnvironment: {}, });
 ```
 */
async function comparisonSaid(
  {
    standIns,
    appEnvironment,
  }: {
    readonly standIns: Awaited<ReturnType<typeof makeStandIns>>;
    readonly appEnvironment: Readonly<Record<string, string>>;
  },
): Promise<string> {
  try {
    await expectFirstWindowWithinTimesOfSmallest({
      what: 'the stand-in app',
      packageRoot: standIns.root,
      repoRoot: standIns.root,
      appDir: standIns.appDir,
      nestedWaylandBinary: standIns.compositor,
      electron: standIns.app,
      appEnvironment,
      mostTimes: MOST_TIMES,
      rounds: 2,
    },);
    return '';
  }
  catch (error) {
    return Error.isError(error,) ? `${error.name}: ${error.message}` : String(error,);
  }
}

/**
 Times the stand-in app given these variables, in stand-ins of its own.

 @param appEnvironment - variables the app under test reads

 @returns what was thrown, or an empty string when the comparison passed

 @example
 ```ts
 await timedStandIn({});
 ```
 */
async function timedStandIn(appEnvironment: Readonly<Record<string, string>>,): Promise<string> {
  await using standIns = await makeStandIns();
  return await comparisonSaid({
    standIns,
    appEnvironment,
  },);
}

/**
 Says whether a process ends within the time given to it.

 @param pid - its process number

 @returns whether it is gone before the deadline

 @example
 ```ts
 await endsSoon(process.pid,); // false
 ```
 */
async function endsSoon(pid: number,): Promise<boolean> {
  /**
   When a process still there counts as left behind.
   */
  const deadline = performance.now() + LEFT_BEHIND_AFTER_MS;
  while (performance.now() < deadline) {
    try {
      process.kill(
        pid,
        0,
      );
    }
    catch (error) {
      // ESRCH: there is no process of that number any more.
      if (Error.isError(error,) && ('code' in error) && (error.code === 'ESRCH')) return true;
      throw error;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two looks.
    await wait(LOOK_AGAIN_MS,);
  }
  return false;
}

await describe({
  name: expectFirstWindowWithinTimesOfSmallest.name,
  // One comparison at a time, so that no case slows another's turns.
  concurrency: 1,
  children: [
    it({
      name: 'passes an app whose window takes the time of the smallest window',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        expect(await timedStandIn({},),).toBe('',);
      },
    },),
    it({
      name: 'fails an app whose window takes longer than its bound, naming it',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        expect(await timedStandIn({ STAND_IN_EXTRA_MS: String(SLOW_EXTRA_MS,), },),)
          .toContain('the first window of the stand-in app',);
      },
    },),
    it({
      name: 'fails an app that ends before it opens a window',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        expect(await timedStandIn({ STAND_IN_ENDS: '1', },),).toContain('ended before it opened a window',);
      },
    },),
    it({
      name: 'leaves no hosted process behind when the compositor dies under it',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        await using standIns = await makeStandIns();
        await writeFile(
          join(
            standIns.root,
            'die',
          ),
          '',
        );
        expect(await comparisonSaid({
          standIns,
          appEnvironment: {},
        },),).not.toBe('',);
        /**
         The process id the stand-in compositor wrote for the hosted command.
         */
        const hosted = await readFile(
          join(
            standIns.root,
            'hosted.pid',
          ),
          'utf8',
        );
        /**
         Whether the hosted command was gone soon after.
         */
        const gone = await endsSoon(Number(hosted,),);
        expect(gone,).toBe(true,);
      },
    },),
  ],
},);
