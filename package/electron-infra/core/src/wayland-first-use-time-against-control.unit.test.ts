/**
 Cases for how soon a hosted app's first use is answered: a stand-in compositor that lists a window while the stand-in
 app runs, so what is timed is the start of a Node process and the processor time the app is told to spend.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { expectFirstUseWithinTimesOfAnEmptyWindow, } from '../dist/final/node/index.mjs';

/**
 How long the stand-in app takes before its window is listed and it answers, in milliseconds.
 */
const STAND_IN_DELAY_MS = 50;

/**
 How much processor time the slow stand-in app spends before its window is listed, in milliseconds: several times
 what starting it takes, so the comparison cannot miss it.
 */
const SLOW_PROCESSOR_MS = 600;

/**
 Most a stand-in app may take of the empty window in the cases here; both are the same program, so their ratio is near
 one unless one is told to spend processor time.
 */
const MOST_TIMES = 3;

/**
 Longest one case may run: the slow app takes every turn it is allowed.
 */
const CASE_LIMIT_MS = 60_000;

/**
 Name of the variable that tells the stand-in app where its state file is.
 */
const STAND_IN_STATE_PATH_VARIABLE = 'STAND_IN_APPLICATION_STATE_PATH';

/**
 Name of the variable whose value the stand-in app echoes into its state file when it is set.
 */
const STAND_IN_ECHO_VARIABLE = 'STAND_IN_APPLICATION_ECHO';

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
 A stand-in compositor, app and staged app folder in a folder of their own.

 @returns the folder, removed when the scope ends, the compositor, the app's program and the staged app folder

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
  const directory = await usingTempDirectory({ prefix: 'electron-first-use-', },);
  /**
   Where the running stand-in says its process id once its window would show.
   */
  const pidPath = join(directory.path, 'app.pid',);
  /**
   The stand-in compositor: it runs the hosted command with a display of its own, lists a window while the stand-in
   app lives and has written its process id, and ends with the hosted command's status.
   */
  const compositor = join(directory.path, 'compositor',);
  await writeStandIn(compositor, [
    "const { createServer } = require('node:net');",
    "const { spawn } = require('node:child_process');",
    "const { readFileSync } = require('node:fs');",
    'const argv = process.argv.slice(2);',
    "const socketPath = argv[argv.indexOf('--socket') + 1];",
    "const hosted = argv.slice(argv.indexOf('--') + 1);",
    `function appRuns() { try { const pid = Number(readFileSync(${JSON.stringify(pidPath,)}, 'utf8')); if (!(pid > 0)) return false; process.kill(pid, 0); return true; } catch { return false; } }`,
    'const server = createServer((connection) => {',
    "  connection.setEncoding('utf8');",
    "  connection.on('error', () => {});",
    "  connection.once('data', (chunk) => {",
    String.raw`    if (String(chunk).trim() === 'windows') connection.end(appRuns() ? 'ok 1 stand-in window\n' : 'ok 0\n');`,
    String.raw`    else connection.end('ok\n');`,
    '  });',
    '});',
    'server.listen(socketPath, () => {',
    "  const host = spawn(hosted[0], hosted.slice(1), { env: { ...process.env, WAYLAND_DISPLAY: 'wayland-stand-in', DBUS_SESSION_BUS_ADDRESS: 'unix:path=/stand-in' }, stdio: 'inherit' });",
    "  host.on('exit', (code) => { server.close(); process.exit(code ?? 1); });",
    '});',
  ],);
  /**
   The stand-in for Electron: as the app it spends the extra processor time it is told to and then writes its
   process id and state file; as the empty control window it only writes its process id. Both stay until killed.
   */
  const app = join(directory.path, 'electron',);
  await writeStandIn(app, [
    "if (process.env.STAND_IN_ENDS === '1') process.exit(0);",
    "const { renameSync, writeFileSync } = require('node:fs');",
    "const target = process.argv[process.argv.length - 1];",
    `function showPid() { writeFileSync(${JSON.stringify(`${pidPath}.new`,)}, String(process.pid)); renameSync(${JSON.stringify(`${pidPath}.new`,)}, ${JSON.stringify(pidPath,)}); }`,
    `function answer() { const statePath = process.env[${JSON.stringify(STAND_IN_STATE_PATH_VARIABLE,)}]; if (statePath !== undefined) { const echo = process.env[${JSON.stringify(STAND_IN_ECHO_VARIABLE,)}]; writeFileSync(statePath + '.new', JSON.stringify(echo === undefined ? { ready: true } : { ready: true, echo })); renameSync(statePath + '.new', statePath); } showPid(); }`,
    "const isControl = target.endsWith('.cjs');",
    "if (!isControl) { const extra = Number(process.env.STAND_IN_EXTRA_MS ?? 0); if (extra > 0) { const until = Date.now() + extra; while (Date.now() < until) {} } }",
    `setTimeout(isControl ? showPid : answer, ${String(STAND_IN_DELAY_MS,)});`,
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
    await expectFirstUseWithinTimesOfAnEmptyWindow({
      what: 'the stand-in app',
      packageRoot: standIns.root,
      repoRoot: standIns.root,
      appDir: standIns.appDir,
      nestedWaylandBinary: standIns.compositor,
      electron: standIns.app,
      appEnvironment,
      statePathEnvironmentVariable: STAND_IN_STATE_PATH_VARIABLE,
      firstUse: { expected: { ready: true, }, },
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

await describe({
  name: expectFirstUseWithinTimesOfAnEmptyWindow.name,
  // One comparison at a time, so that no case slows another's turns.
  concurrency: 1,
  children: [
    it({
      name: 'passes an app whose first use takes the time of the empty window',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        expect(await timedStandIn({},),).toBe('',);
      },
    },),
    it({
      name: 'fails an app whose first use takes more processor time than its bound, naming it',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        expect(await timedStandIn({ STAND_IN_EXTRA_MS: String(SLOW_PROCESSOR_MS,), },),)
          .toContain('the first use of the stand-in app',);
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
      name: 'gives the first use and app variables the throwaway fixture place it made',
      timeout: CASE_LIMIT_MS,
      fn: async () => {
        await using standIns = await makeStandIns();
        /**
         The fixture place the first-use function was handed.
         */
        let seenHomePath = '';
        await expectFirstUseWithinTimesOfAnEmptyWindow({
          what: 'the stand-in app',
          packageRoot: standIns.root,
          repoRoot: standIns.root,
          appDir: standIns.appDir,
          nestedWaylandBinary: standIns.compositor,
          electron: standIns.app,
          appEnvironment: async function appEnvironmentOfPlace({ homePath, },) {
            await writeFile(join(homePath, 'marker.txt',), 'made in the throwaway home\n', 'utf8',);
            return { [STAND_IN_ECHO_VARIABLE]: homePath, };
          },
          statePathEnvironmentVariable: STAND_IN_STATE_PATH_VARIABLE,
          firstUse: async function firstUseOfPlace({ homePath, },) {
            seenHomePath = homePath;
            return { expected: { echo: homePath, ready: true, }, };
          },
          mostTimes: MOST_TIMES,
          rounds: 2,
        },);
        expect(seenHomePath,).not.toBe(process.env
          .HOME,);
        expect(existsSync(seenHomePath,),).toBe(false,);
      },
    },),
  ],
},);
