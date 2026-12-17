import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type {
  CommandError,
  CommandSpawnError,
  CommandTimeoutError,
} from '../dist/final/node/errors.mjs';
import {
  COMMAND_DEADLINE_MILLISECONDS,
  run,
  runAllowingFailure,
} from '../dist/final/node/runner.mjs';

/**
 Name of a program no test host provides.
 */
const MISSING_PROGRAM = 'wg-quicker-no-such-program-for-the-test';

/**
 Deadline a test gives a command it means to outlive, in milliseconds.
 Short enough for a test, and the runner takes any bound the caller gives.
 */
const TEST_DEADLINE_MILLISECONDS = 200;

/**
 Runs a call that must refuse and hands back what it threw.

 @param call - Call expected to reject.

 @returns What the call threw.
 */
async function refusalOf(call: () => Promise<unknown>,): Promise<unknown> {
  try {
    await call();
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('Expected the call to refuse, but it returned',);
}

/**
 Waits, bounded, for a file to appear.

 @param path - File to look for.

 @returns Whether it appeared within the bound.
 */
async function fileAppears({ path, }: { readonly path: string; },): Promise<boolean> {
  /**
   When the wait gives up.
   */
  const deadline = performance.now() + 3_000;
  while (performance.now() < deadline) {
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- The file is looked for again within one bound.
      await readFile(path,);
      return true;
    }
    catch (error: unknown) {
      // Not written yet; the bound above decides when to stop looking.
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT')
        throw error;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- The pause is part of the same bounded wait.
    await wait(50,);
  }
  return false;
}

/**
 Waits, bounded, for a process to end.

 A signal ends a process a moment after it is sent, so the end is awaited rather than assumed.

 @param pid - Program number of the process.

 @param milliseconds - Longest time to wait.

 @returns Whether the process ended within that time.
 */
async function endsWithin(
  {
    pid,
    milliseconds,
  }: {
    readonly pid: number;
    readonly milliseconds: number;
  },
): Promise<boolean> {
  /**
   When the wait gives up.
   */
  const deadline = performance.now() + milliseconds;
  while (performance.now() < deadline) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- The end is polled within one bound.
    if (!(await canStillRun({ pid, },)))
      return true;
    // oxlint-disable-next-line eslint/no-await-in-loop -- The pause is part of the same bounded wait.
    await wait(10,);
  }
  return !(await canStillRun({ pid, },));
}

/**
 Ends a process the test started, tolerating one that has already ended.

 @param pid - Program number of the process.
 */
async function endProcess({ pid, }: { readonly pid: number; },): Promise<void> {
  try {
    process.kill(pid, 'SIGKILL',);
  }
  catch (error: unknown) {
    // A process that has already ended needs no signal.
    if ((error as NodeJS.ErrnoException).code !== 'ESRCH')
      throw error;
  }
}

/**
 Reports whether a program number names a process that can still run.

 A process the kernel holds only as a zombie cannot run anything, which is what a
 killed grandchild is until its new parent reaps it.

 @param pid - Program number to look for.

 @returns Whether a process that can still run has that number.

 @example
 ```ts
 await canStillRun({ pid: 4242 });
 ```
 */
async function canStillRun({ pid, }: { readonly pid: number; },): Promise<boolean> {
  try {
    /**
     Stat line of the process, whose state letter follows the parenthesised name.
     */
    const stat = await readFile(`/proc/${String(pid,)}/stat`, 'utf8',);
    /**
     State letter of the process.
     */
    const [state,] = stat.slice(stat.lastIndexOf(')',) + 2,)
      .split(' ',);
    return state !== 'Z';
  }
  catch (error: unknown) {
    // The kernel reports a program number it has no process for as either code, depending on the lookup.
    if (['ENOENT', 'ESRCH',].includes((error as NodeJS.ErrnoException).code ?? '',))
      return false;
    throw error;
  }
}

/**
 Process group of one process, as procfs holds it.

 @param pid - Program number to read.

 @returns The group number.
 */
async function processGroupOf({ pid, }: { readonly pid: number; },): Promise<number> {
  /**
   Stat line of the process, whose group number follows the state letter.
   */
  const stat = await readFile(`/proc/${String(pid,)}/stat`, 'utf8',);
  const fields = stat.slice(stat.lastIndexOf(')',) + 2,)
    .split(' ',);
  return Number(fields[2],);
}

/**
 Makes a scratch directory and binds its removal to the caller's scope.

 @returns The directory path.

 @example
 ```ts
 await using directory = await scratchDirectory();
 ```
 */
async function scratchDirectory(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   New directory under the harness scratch root.
   */
  const path = await mkdtemp(join(scratchRoot(), 'wg-runner-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

await describe({
  name: 'runner',
  // One at a time: one case clears the search path to prove a missing program is reported.
  concurrency: 1,
  children: [
    it({
      name: 'names a program that cannot be started as a spawn failure, with the command it tried and the reason the system gave',
      fn: async () => {
        const refusal = await refusalOf(() => run({ command: MISSING_PROGRAM, args: [], },),);
        expect((refusal as Error).name,).toBe('CommandSpawnError',);
        expect((refusal as Error).message,).toContain(MISSING_PROGRAM,);
        expect((refusal as Error).message,).toContain('ENOENT',);
        expect((refusal as CommandSpawnError).command,).toBe(MISSING_PROGRAM,);
      },
    },),
    it({
      name: 'says what wg is for when wg is missing, so a person knows which program to install',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Search path this case had before it started.
         */
        const previousPath = process.env.PATH;
        process.env.PATH = directory.path;
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (previousPath === undefined)
              delete process.env.PATH;
            else
              process.env.PATH = previousPath;
          },
        };
        const refusal = await refusalOf(() => run({ command: 'wg', args: ['show', 'wg0', 'fwmark',], },),);
        expect((refusal as Error).name,).toBe('CommandSpawnError',);
        expect((refusal as Error).message,).toContain('wg');
        expect((refusal as Error).message,).toContain('WireGuard');
      },
    },),
    it({
      name: 'refuses to report a program that cannot be started as an allowed failure, because a program that never ran is not an exit code',
      fn: async () => {
        const refusal = await refusalOf(() => runAllowingFailure({ command: MISSING_PROGRAM, args: [], },),);
        expect((refusal as Error).name,).toBe('CommandSpawnError',);
        expect((refusal as Error).message,).toContain(MISSING_PROGRAM,);
      },
    },),
    it({
      name: 'returns the exit code and both streams of a command that ran and failed, so an allowed failure stays an answer and not a refusal',
      fn: async () => {
        const result = await runAllowingFailure({
          command: process.execPath,
          args: ['-e', String.raw`process.stdout.write('out\n'); process.stderr.write('err\n'); process.exitCode = 3;`,],
        },);
        expect(result.exitCode,).toBe(3,);
        expect(result.stdout,).toBe('out\n',);
        expect(result.stderr,).toBe('err\n',);
      },
    },),
    it({
      name: 'still reports a command that failed as a typed command failure, so the exit code and stderr reach the person',
      fn: async () => {
        const refusal = await refusalOf(() => run({
          command: process.execPath,
          args: ['-e', String.raw`process.stderr.write('reason\n'); process.exitCode = 4;`,],
        },),);
        expect((refusal as Error).name,).toBe('CommandError',);
        expect((refusal as CommandError).exitCode,).toBe(4,);
        expect((refusal as CommandError).stderr,).toBe('reason\n',);
      },
    },),
    it({
      name: 'ends a command that outlives its deadline, and names the command and the limit it passed',
      fn: async () => {
        const started = performance.now();
        const refusal = await refusalOf(() => run({
          command: process.execPath,
          args: ['-e', 'setInterval(() => {}, 1000);',],
          deadlineMilliseconds: TEST_DEADLINE_MILLISECONDS,
        },),);
        const elapsed = performance.now() - started;
        expect((refusal as Error).name,).toBe('CommandTimeoutError',);
        expect((refusal as CommandTimeoutError).command,).toBe(process.execPath,);
        expect((refusal as CommandTimeoutError).deadlineMilliseconds,).toBe(TEST_DEADLINE_MILLISECONDS,);
        expect((refusal as Error).message,).toContain(String(TEST_DEADLINE_MILLISECONDS,),);
        expect(elapsed,).toBeLessThan(10_000,);
      },
    },),
    it({
      name: 'ends a command that outlives its deadline on the allowed-failure path too, so a wedged tool cannot hold a teardown',
      fn: async () => {
        const refusal = await refusalOf(() => runAllowingFailure({
          command: process.execPath,
          args: ['-e', 'setInterval(() => {}, 1000);',],
          deadlineMilliseconds: TEST_DEADLINE_MILLISECONDS,
        },),);
        expect((refusal as Error).name,).toBe('CommandTimeoutError',);
      },
    },),
    it({
      name: 'ends the call at its deadline when the command exited but a process it left behind holds the output open, and keeps what the command wrote',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         File the command writes the background process number into, which this test ends afterwards.
         */
        const pidFile = join(directory.path, 'background.pid',);
        /**
         Stand-in command: it starts a child that keeps the output open for two seconds and exits at once.
         */
        const script = join(directory.path, 'holder.cjs',);
        await writeFile(
          script,
          `const { spawn } = require('node:child_process');\nconst { writeFileSync, writeSync } = require('node:fs');\nconst child = spawn(process.execPath, ['--eval', 'setTimeout(() => {}, 2000)'], { stdio: 'inherit' });\nwriteFileSync(${JSON.stringify(pidFile,)}, String(child.pid));\nwriteSync(1, 'kept\\n');\nprocess.exit(0);\n`,
        );
        const started = performance.now();
        const result = await runAllowingFailure({
          command: process.execPath,
          args: [script,],
          deadlineMilliseconds: TEST_DEADLINE_MILLISECONDS,
        },);
        const elapsed = performance.now() - started;
        /**
         Program number of the process the command left behind.
         */
        const survivor = Number((await readFile(pidFile, 'utf8',)).trim(),);
        await endProcess({ pid: survivor, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('kept\n',);
        expect(elapsed,).toBeLessThan(1_000,);
      },
    },),
    it({
      name: 'returns when a hook shell exits although a process it left behind holds its output open, instead of waiting the whole deadline for the pipes',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         File the hook writes the background process number into, which this test ends afterwards.
         */
        const pidFile = join(directory.path, 'background.pid',);
        /**
         Stand-in command: it starts a child that keeps the output open for five seconds and exits at once.
         */
        const script = join(directory.path, 'holder.cjs',);
        await writeFile(
          script,
          `const { spawn } = require('node:child_process');\nconst { writeFileSync, writeSync } = require('node:fs');\nconst child = spawn(process.execPath, ['--eval', 'setTimeout(() => {}, 5000)'], { stdio: 'inherit' });\nwriteFileSync(${JSON.stringify(pidFile,)}, String(child.pid));\nwriteSync(1, 'kept\\n');\nprocess.exit(0);\n`,
        );
        /**
         When the call started, for the wait it is expected not to take.
         */
        const started = performance.now();
        /**
         What the call answered.
         */
        const result = await runAllowingFailure({
          command: process.execPath,
          args: [script,],
          deadlineMilliseconds: 3_000,
        },);
        /**
         How long the call took.
         */
        const elapsed = performance.now() - started;
        /**
         Program number of the process the hook left behind.
         */
        const survivor = Number((await readFile(pidFile, 'utf8',)).trim(),);
        await endProcess({ pid: survivor, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('kept\n',);
        expect(elapsed,).toBeLessThan(1_000,);
      },
    },),
    it({
      name: 'leaves a program a hook started with a standard output it can still write to when the hook itself passes its deadline, because the deadline ends the command and not what it left behind',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         File the background program writes only if its write after the deadline worked.
         */
        const marker = join(directory.path, 'wrote-after-deadline',);
        /**
         Stand-in command: it waits on a child that writes after the deadline, so the deadline ends a command that is still running.
         */
        const script = join(directory.path, 'waiting.cjs',);
        await writeFile(
          script,
          `const { spawn } = require('node:child_process');\nconst child = spawn(process.execPath, ['--eval', ${JSON.stringify(`setTimeout(() => { require('node:fs').writeFileSync(${JSON.stringify(marker,)}, ''); console.log('after-deadline'); }, 500);`,)}], { stdio: 'inherit' });\nchild.on('exit', () => process.exit(0));\n`,
        );
        /**
         What the call threw.
         */
        const refusal = await refusalOf(() => run({
          command: process.execPath,
          args: [script,],
          deadlineMilliseconds: TEST_DEADLINE_MILLISECONDS,
        },),);
        expect((refusal as Error).name,).toBe('CommandTimeoutError',);
        // The write comes half a second after the deadline ended the shell,
        // and a reader that closed the pipe would end the program here instead.
        expect(await fileAppears({ path: marker, },),).toBe(true,);
      },
    },),
    it({
      name: 'leaves a command that finishes inside its deadline alone, with both streams and its exit code',
      fn: async () => {
        const result = await run({
          command: process.execPath,
          args: ['-e', String.raw`process.stdout.write('out\n'); process.stderr.write('err\n');`,],
          deadlineMilliseconds: 30_000,
        },);
        expect(result.stdout,).toBe('out\n',);
        expect(result.stderr,).toBe('err\n',);
      },
    },),
    it({
      name: 'arms the named default deadline without interrupting a command that finishes inside it',
      fn: async ctx => {
        /** Observe timer requests, leaving the real timer and command in place. */
        const timers = ctx.sinon.spy(globalThis, 'setTimeout',);
        const result = await run({
          command: process.execPath,
          args: ['-e', String.raw`process.stdout.write('out\n'); process.stderr.write('err\n');`,],
        },);
        expect(timers.calledWith(ctx.sinon.match.func, COMMAND_DEADLINE_MILLISECONDS,),).toBe(true,);
        expect(result.stdout,).toBe('out\n',);
        expect(result.stderr,).toBe('err\n',);
      },
    },),
    it({
      name: 'runs a command in the caller process group, so a terminal interrupt reaches it as it reaches the command',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         File the command writes its process group into.
         */
        const groupFile = join(directory.path, 'group.txt',);
        /**
         Stand-in command that writes the process group procfs reports for it.
         */
        const script = join(directory.path, 'group.cjs',);
        await writeFile(
          script,
          `const fs = require('node:fs');\nconst stat = fs.readFileSync('/proc/self/stat', 'utf8');\nconst fields = stat.slice(stat.lastIndexOf(')') + 2).split(' ');\nfs.writeFileSync(${JSON.stringify(groupFile,)}, fields[2]);\n`,
        );
        await run({ command: process.execPath, args: [script,], },);
        /**
         Group the child reported for itself.
         */
        const childGroup = Number(await readFile(groupFile, 'utf8',),);
        expect(childGroup,).toBe(await processGroupOf({ pid: process.pid, },),);
      },
    },),
  ],
},);
