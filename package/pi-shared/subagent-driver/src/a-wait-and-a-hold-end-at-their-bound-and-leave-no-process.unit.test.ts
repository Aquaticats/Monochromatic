/**
 A wait and a hold end at their own bound even while a git call is still running, and leave no process behind: the command they
 started and the child it started in turn are both ended at that bound.

 A stand-in `git` on a `PATH` of the test's own writes the process numbers of itself and of a child it waits for, then sleeps longer
 than the bound. Nothing here reads a repository or starts a run.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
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
 Seconds the wait and the hold are given as their bound, long enough for a slow machine to start the stand-in and its git call.
 */
const BOUND_SECONDS = 5;

/**
 Seconds the stand-in `git` sleeps.

 It is the control the bounded command is compared with: the bound is one second, so a command that ends at its bound ends far
 before this sleep, and one that waits for the sleep does not.
 */
const STAND_IN_SLEEP_SECONDS = 60;

/**
 Milliseconds the test lets one bounded command run before it gives up on a command that never ends.
 */
const COMMAND_HANG_BOUND_MILLISECONDS = 30_000;

/**
 Milliseconds the test waits for the stand-in's process numbers to leave the process table, which only ends a hang.
 */
const PROCESS_GONE_MILLISECONDS = 60_000;

/**
 How long to wait between two looks at one process number.
 */
const LOOK_AGAIN_MILLISECONDS = 50;

/**
 A folder the test throws away, holding the runs folder, a home of its own, the stand-in `git` and where it writes its process
 numbers.
 */
type TestFolder = {
  readonly path: string;
  readonly runs: string;
  readonly waiting: string;
  readonly home: string;
  readonly bins: string;
  readonly pidsFile: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reads whether a process number still names a running process, or nothing or a zombie when it does not.

 @param pid - the process number

 @returns whether the process runs now
 */
async function isRunning({ pid, }: { readonly pid: number },): Promise<boolean> {
  try {
    /**
     The kernel's record of that process.
     */
    const record = await readFile(`/proc/${String(pid,)}/stat`, 'utf8',);
    /**
     The fields of the record after the program's name in parentheses, whose first is the process's state.
     */
    const fields = record.slice(record.lastIndexOf(')',) + 2,)
      .split(' ',);
    return fields[0] !== 'Z';
  }
  catch (_error: unknown) {
    // A process number the kernel has no record of is one that is not running.
    return false;
  }
}

/**
 Waits a bounded while until none of the given process numbers runs.

 @param pids - the process numbers

 @returns whether none of them ran when the bound passed
 */
async function noneRunWithinTheWait({ pids, }: { readonly pids: readonly number[] },): Promise<boolean> {
  /**
   When the look gives up.
   */
  const deadline = Date.now() + PROCESS_GONE_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- one look after another, because the processes end on the kernel's schedule and not
     the test's. */
  while (Date.now() < deadline) {
    /**
     Whether any of the processes still runs.
     */
    const anyRuns = (await Promise.all(pids.map(function ofPid(pid,) {
      return isRunning({ pid, },);
    },))).some(Boolean,);
    if (!anyRuns) {
      return true;
    }
    await new Promise(function pause(resolve,) {
      setTimeout(resolve, LOOK_AGAIN_MILLISECONDS,);
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return false;
}

/**
 Makes one folder for a test, with a prompt for one round and a stand-in `git` that leaves its own and its child's process
 numbers in a file and then sleeps.

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-wait-bound-',),);
  /**
   The runs folder, holding one round's prompt.
   */
  const runs = join(path, 'runs',);
  /**
   The waiting folder of the hold.
   */
  const waiting = join(path, 'waiting',);
  /**
   The home of the test's own.
   */
  const home = join(path, 'home',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  /**
   Where the stand-in `git` writes the process numbers it started.
   */
  const pidsFile = join(path, 'git-pids',);
  await Promise.all([runs, waiting, home, bins, join(path, '.git',),].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await writeFile(join(runs, 'a-round-prompt.md',), '# a-round\n\nWorktree `/w`, branch `feat/a-round`, made from `main`;\n',);
  /**
   The stand-in `git`: it records itself and the child it waits for, then sleeps past the command's bound.
   */
  const git = join(bins, 'git',);
  await writeFile(git, [
    '#!/usr/bin/env bash',
    `printf '%s\\n' "$$" >> '${pidsFile}'`,
    `sleep ${String(STAND_IN_SLEEP_SECONDS,)} &`,
    `printf '%s\\n' "$!" >> '${pidsFile}'`,
    'wait',
  ].join('\n',),);
  await chmod(git, 0o700,);
  return {
    path,
    runs,
    waiting,
    home,
    bins,
    pidsFile,
    async [Symbol.asyncDispose]() {
      // A failed arm may leave the stand-in's own child running until its sleep ends, so the test's own folder ends by ending the
      // process numbers its own stand-in wrote.
      try {
        /**
         The process numbers the stand-in wrote.
         */
        const written = (await readFile(pidsFile, 'utf8',)).split('\n',)
          .filter(function saysSomething(line,) {
            return line.trim() !== '';
          },)
          .map(Number,);
        for (const pid of written) {
          try {
            process.kill(pid, 'SIGKILL',);
          }
          catch (_error: unknown) {
            // A process that already ended is the state this cleanup wants, and no process is left to signal.
          }
        }
      }
      catch (_error: unknown) {
        // A stand-in that started nothing wrote no file, and there is nothing to end.
      }
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs one command of the package as a program, bounded by the test's own timeout.

 @param request - the folder it reads and the words it is given

 @returns the status, both streams, and how long it took

 @example
 ```ts
 const ran = await runBoundedCommand({ folder, command: 'wait-for-the-rounds-a-session-acts-on.ts', words: ['--bound-seconds=1'], });
 ```
 */
async function runBoundedCommand({
  folder,
  command,
  words,
}: {
  readonly folder: TestFolder;
  readonly command: string;
  readonly words: readonly string[];
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly elapsedMilliseconds: number;
}> {
  /**
   When the command was started.
   */
  const began = Date.now();
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL(command, import.meta.url,).pathname,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.home,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: COMMAND_HANG_BOUND_MILLISECONDS,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
      elapsedMilliseconds: Date.now() - began,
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
      elapsedMilliseconds: Date.now() - began,
    };
  }
}

/**
 Reads the process numbers the stand-in wrote, which are its own and its child's.

 @param folder - the test's folder

 @returns the process numbers
 */
async function pidsOf({ folder, }: { readonly folder: TestFolder },): Promise<readonly number[]> {
  return (await readFile(folder.pidsFile, 'utf8',)).split('\n',)
    .filter(function saysSomething(line,) {
      return line.trim() !== '';
    },)
    .map(Number,);
}

await describe({
  name: 'a wait and a hold end at their own bound',
  children: [
    it({
      name: 'a wait ends at its own bound while a git call runs, and leaves neither the command nor its child',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         What the wait printed and how long it took.
         */
        const ran = await runBoundedCommand({
          folder,
          command: 'wait-for-the-rounds-a-session-acts-on.ts',
          words: [
            `--bound-seconds=${String(BOUND_SECONDS,)}`,
            '--item=merged:a-round',
            `--runs-folder=${folder.runs}`,
            '--period-seconds=1',
          ],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout.trim(),).toBe(`none of 1 items came true before the bound of ${String(BOUND_SECONDS,)} seconds`,);
        expect(ran.elapsedMilliseconds,).toBeLessThan(STAND_IN_SLEEP_SECONDS * 1_000,);
        /**
         The process numbers the stand-in wrote.
         */
        const pids = await pidsOf({ folder, },);
        expect(pids.length,).toBeGreaterThanOrEqual(2,);
        expect(await noneRunWithinTheWait({ pids, },),).toBe(true,);
      },
    },),
    it({
      name: 'a hold ends at its own bound while a git call runs, and leaves neither the command nor its child',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         What the hold printed and how long it took.
         */
        const ran = await runBoundedCommand({
          folder,
          command: 'hold-a-batch-until-every-named-round-has-merged.ts',
          words: [
            '--order=98',
            '--batch=a-batch',
            '--round=a-round',
            `--waiting-folder=${folder.waiting}`,
            `--runs-folder=${folder.runs}`,
            `--bound-seconds=${String(BOUND_SECONDS,)}`,
            '--period-seconds=1',
          ],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('the batch a-batch waits for the merges of 1 rounds',);
        expect(ran.stderr,).toContain(`did not merge before the bound of ${String(BOUND_SECONDS,)} seconds`,);
        expect(ran.elapsedMilliseconds,).toBeLessThan(STAND_IN_SLEEP_SECONDS * 1_000,);
        /**
         The process numbers the stand-in wrote.
         */
        const pids = await pidsOf({ folder, },);
        expect(pids.length,).toBeGreaterThanOrEqual(2,);
        expect(await noneRunWithinTheWait({ pids, },),).toBe(true,);
      },
    },),
  ],
},);
