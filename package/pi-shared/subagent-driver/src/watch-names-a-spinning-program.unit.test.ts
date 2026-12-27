/**
 A small program spinning on one thread under a stand-in Pi unit: the watch names it in one masked line, and `check-in-on-pi-runs`
 prints the processors it used on average. The bars are the test's own, low enough for a moment of one spinning thread, and the
 spinning program is ended as soon as both commands have read it.

 @module
 */

import { execFile, spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The secret value the spin process's command line carries, which a marker must stand in for.
 */
const SECRET = 'super-secret-value-123';

/**
 The processor time after which the spin program ends by itself, so a failed cleanup cannot leave load behind. The test
 ends it as soon as both commands have read it. Processor time and not the clock: a busy machine gives the program little
 of it, and by the clock it would be over before the commands had started.
 */
const SPIN_PROCESSOR_MICROSECONDS = 20_000_000;

/**
 The processor time after which the spin program says that it has spun, twice what the watch is told to look for.
 */
const SPUN_PROCESSOR_MICROSECONDS = 1_000_000;

/**
 The processor time the watch is told to look for, in seconds.
 */
const LOW_SECONDS = '0.5';

/**
 The average the watch is told to look for, in processors: nearly nothing, because a busy machine decides how much of a
 processor one thread gets. No other program of this run comes near {@link LOW_SECONDS}.
 */
const LOW_AVERAGE = '0.01';

/**
 A folder a test throws away.

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-watch-spin-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the stand-in `systemctl` that reports the unit going now with the spin program's parent as its main process.

 @param folder - the folder holding the stand-in

 @example
 ```ts
 await writeStandInSystemctl({ folder, });
 ```
 */
async function writeStandInSystemctl({
  folder,
}: {
  readonly folder: string;
}): Promise<void> {
  /**
   The stand-in program.
   */
  const path = join(folder, 'systemctl',);
  await writeFile(path, String.raw`#!/usr/bin/env bash
printf 'Id=pi-alpha.service\nActiveState=active\nActiveEnterTimestampMonotonic=0\nMainPID=%s\n' "$STAND_IN_MAIN_PID"
`,);
  await chmod(path, 0o700,);
}

/**
 Runs one of this package's commands as a program, with the stand-in programs ahead of node.

 @param request - the command's name, words, the folder, cwd and environment

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ name: 'watch-overdue-pi-runs', words: ['--once'], folder, cwd, environment: {}, });
 ```
 */
async function runTheCommand({
  name,
  words,
  folder,
  cwd,
  environment,
}: {
  readonly name: string;
  readonly words: readonly string[];
  readonly folder: {
    readonly path: string;
    readonly bins: string;
  };
  readonly cwd: string;
  readonly environment: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the command may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL(`${name}.ts`, import.meta.url,).pathname,
      ...words,
    ], {
      cwd,
      env: {
        PATH: path,
        HOME: folder.path,
        ...environment,
      },
      encoding: 'utf8',
      timeout: 30_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: 'a spinning program under a Pi unit',
  children: [
    it({
      name: 'is named by the watch in one masked line and shown with its average by the check-in',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-in programs live.
         */
        const bins = join(folder.path, 'bin',);
        await mkdir(bins,);
        await writeStandInSystemctl({ folder: bins, },);
        /**
         The runs folder, holding no finished run and no attempt folder.
         */
        const runs = join(folder.path, 'runs',);
        await mkdir(runs,);
        /**
         The folder the spinning program works in, which is one of its run's own folders.
         */
        const own = join(folder.path, 'work', 'own',);
        await mkdir(own, { recursive: true, },);
        /**
         A folder the commands run from, outside the run's own folders.
         */
        const runner = join(folder.path, 'runner',);
        await mkdir(runner,);
        /**
         The program that spins one thread, says once that it has, and exits when its processor time is used up.
         */
        const spinScript = `let told = false; for (let used = 0; used < ${String(SPIN_PROCESSOR_MICROSECONDS,)}; used = process.cpuUsage().user) {`
          + ` if ((!told) && (used > ${String(SPUN_PROCESSOR_MICROSECONDS,)})) { told = true; require('node:fs').writeSync(1, 'spun'); } }`;
        /**
         The shell that leads the run and waits for the spinning program.
         */
        const leader = spawn('/bin/bash', [
          '-c',
          '"$1" -e "$2" "$3"',
          '--',
          process.execPath,
          spinScript,
          SECRET,
        ], {
          cwd: own,
          env: {
            PATH: '/usr/bin:/bin',
            HOME: folder.path,
          },
          detached: true,
          stdio: [
            'ignore',
            'pipe',
            'ignore',
          ],
        },);
        /**
         The stand-in leader's process number.
         */
        const leaderPid = leader.pid;
        if (leaderPid === undefined) {
          throw new Error('the stand-in leader did not start with a process number',);
        }
        await using runningLeader = {
          async [Symbol.asyncDispose](): Promise<void> {
            try {
              process.kill(-leaderPid, 'SIGKILL',);
            }
            catch (error) {
              if ((!Error.isError(error,)) || (!('code' in error)) || (error.code !== 'ESRCH')) {
                throw error;
              }
            }
            if (leader.exitCode === null) {
              await Promise.race([
                once(leader, 'exit',),
                wait(1_000,),
              ],);
            }
          },
        };
        await once(leader.stdout, 'data',);
        /**
         What both commands read.
         */
        const [watched, checked,] = await Promise.all([
          runTheCommand({
            name: 'watch-overdue-pi-runs',
            words: [
              `--runs-folder=${runs}`,
              '--deadline-seconds=10',
              '--interval-seconds=1',
              `--state-file=${join(folder.path, 'checked.json',)}`,
              '--once',
            ],
            folder: {
              path: folder.path,
              bins,
            },
            cwd: runner,
            environment: {
              PI_RUNS_BUSY_PROCESSORS: LOW_AVERAGE,
              PI_RUNS_BUSY_SECONDS: LOW_SECONDS,
              PI_TEST_TOKEN: SECRET,
              STAND_IN_MAIN_PID: String(leaderPid,),
            },
          },),
          runTheCommand({
            name: 'check-in-on-pi-runs',
            words: [
              `--runs-folder=${runs}`,
              '--unit=alpha',
            ],
            folder: {
              path: folder.path,
              bins,
            },
            cwd: runner,
            environment: {
              STAND_IN_MAIN_PID: String(leaderPid,),
            },
          },),
        ],);
        expect(watched.status,).toBe(0,);
        expect(watched.stderr,).not.toContain('Error',);
        expect(watched.stdout,).toContain('SPINNING pi-alpha.service:',);
        expect(watched.stdout,).toContain('processors on average',);
        expect(watched.stdout,).toContain('node up ',);
        expect(watched.stdout,).toContain('[masked secret value of PI_TEST_TOKEN]',);
        expect(watched.stdout,).not.toContain(SECRET,);
        expect(checked.status,).toBe(0,);
        expect(checked.stderr,).not.toContain('Error',);
        /**
         The check-in lines about the spinning program.
         */
        const spinLines = checked.stdout.split('\n',)
          .filter(function isSpinLine(line,) {
            return line.includes('node -e') && line.includes('processors on average');
          },);
        expect(spinLines.length,).toBeGreaterThan(0,);
        expect(spinLines.some(function hasAverage(line,) {
          return !line.includes(' 0 processors on average');
        },),).toBe(true,);
      },
    },),
  ],
},);
