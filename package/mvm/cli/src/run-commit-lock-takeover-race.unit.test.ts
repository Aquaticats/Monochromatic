/**
 Two callers start at the same moment on one name, and takers are killed at
 each step of taking the name. The lock is a kernel flock on `<name>.held`, so
 two living takers never both hold it, a killed taker leaves nothing to clean,
 and nothing stands at `<name>.lock`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  open,
  readdir,
  symlink,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RunCommitMachineBusyError,
  acquireRunCommitLock,
  isRunCommitLockHeld,
  type RunCommitLockStep,
  type RunCommitMachineLock,
} from '../dist/final/node/index.mjs';
import { createSandbox, runCli, } from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 How long a test waits for a child to reach its pause step.
 */
const GATE_WAIT_MS = 10_000;

/**
 Steps a taker can be stopped and killed at, in the order they run.
 */
const LOCK_STEPS = ['beforeLock', 'afterLock',] as const satisfies readonly RunCommitLockStep[];

/**
 Process number no live process holds.
 */
const DEAD_PID = 2_147_483_647;

/**
 Stale lock sweep exported by the built artifact.
 */
type SweepStaleLocks = (request: {
  readonly lockDirectory: string;
  readonly nowMs?: number;
},) => Promise<void>;

//endregion Constants

//region Helpers

/**
 Reads the stale lock sweep from the built artifact, failing when it is absent.

 @returns the sweep function
 */
async function staleLockSweep(): Promise<SweepStaleLocks> {
  /**
   Built artifact whose export is read.
   */
  const mod: { readonly sweepStaleRunCommitLocks?: SweepStaleLocks } =
    await import('../dist/final/node/index.mjs');
  if (mod.sweepStaleRunCommitLocks === undefined)
    throw new Error('sweepStaleRunCommitLocks is not exported',);
  return mod.sweepStaleRunCommitLocks;
}

/**
 One open gate whose release a test waits for.

 @returns gate resolved by its `release` function
 */
function openGate(): {
  readonly opened: Promise<void>;
  readonly release: () => void;
} {
  /**
   Promise resolver captured when the gate's promise is made.
   */
  const captured: { resolve?: () => void } = {};
  /**
   Promise that settles when the gate opens.
   */
  const opened = new Promise<void>(function capture(resolve,): void {
    captured.resolve = resolve;
  },);
  return {
    opened,
    release: function release(): void {
      const resolve = captured.resolve;
      if (resolve !== undefined)
        resolve();
    },
  };
}

/**
 Tries to hold one name, naming a busy refusal as text.

 @param lockDirectory - folder holding lock files

 @param name - machine name without mvm's prefix

 @returns the held lock, or 'refused'
 */
async function tryHold({
  lockDirectory,
  name,
}: {
  readonly lockDirectory: string;
  readonly name: string;
},): Promise<RunCommitMachineLock | 'refused'> {
  try {
    return await acquireRunCommitLock({ lockDirectory, name, },);
  }
  catch (error: unknown) {
    if (error instanceof RunCommitMachineBusyError)
      return 'refused';
    throw error;
  }
}

/**
 Starts one taker in a child process, stops it at a step, and kills it there.

 @param input - lock folder, machine name and step

 @returns after the child was killed
 */
async function killTakerAtStep({
  lockDirectory,
  name,
  step,
}: {
  readonly lockDirectory: string;
  readonly name: string;
  readonly step: RunCommitLockStep;
},): Promise<void> {
  /**
   Built artifact the child imports, as a file URL.
   */
  const moduleUrl = new URL('../dist/final/node/index.mjs', `file://${import.meta.filename}`,).href;
  /**
   Child script: pauses at the named step and prints that it got there.
   */
  const script = `
const mod = await import(process.env.LOCK_MODULE_URL);
await mod.acquireRunCommitLock({
  lockDirectory: process.env.LOCK_DIRECTORY,
  name: process.env.LOCK_NAME,
  beforeTakingTheLock: async (step) => {
    if (step !== process.env.PAUSE_STEP) return;
    process.stdout.write('at-step\\n');
    await new Promise(() => {});
  },
});
`;
  /**
   Child taker killed at the step.
   */
  const child = spawn(
    process.execPath,
    ['--input-type=module', '--eval', script,],
    {
      env: {
        LOCK_DIRECTORY: lockDirectory,
        LOCK_MODULE_URL: moduleUrl,
        LOCK_NAME: name,
        PAUSE_STEP: step,
      },
      stdio: ['ignore', 'pipe', 'inherit',],
    },
  );
  /**
   The child's report that it reached the step.
   */
  await new Promise<void>(function reached(resolve, reject,): void {
    /**
     Timer ending the wait for a child that never reaches its step.
     */
    const timer = setTimeout(function timedOut(): void {
      child.kill('SIGKILL',);
      reject(new Error(`child taker did not reach ${step}`,),);
    }, GATE_WAIT_MS,);
    child.stdout.on('data', function heard(chunk: Buffer,): void {
      if (!chunk.toString().includes('at-step',))
        return;
      clearTimeout(timer,);
      resolve();
    },);
    child.once('error', function failed(error,): void {
      clearTimeout(timer,);
      reject(error,);
    },);
  },);
  child.kill('SIGKILL',);
  await once(child, 'exit',);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    ...LOCK_STEPS.map(function killedInTurn(step,): ReturnType<typeof it> {
      return it({
        name: `four takers killed one after another at ${step} leave the name free for the next taker`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           Lock folder holding this case's lock file.
           */
          const lockDirectory = join(
            sandbox.home,
            'locks',
            step,
          );
          await mkdir(
            lockDirectory,
            { recursive: true, },
          );
          /**
           Name whose takers are killed in turn.
           */
          const name = 'killed-in-turn';
          for (let killed = 0; killed < 4; killed += 1) {
            // oxlint-disable-next-line no-await-in-loop -- each killed taker must die before the next one starts
            await killTakerAtStep({ lockDirectory, name, step, },);
          }
          /**
           Next taker that must get the name at once.
           */
          const next = await acquireRunCommitLock({ lockDirectory, name, },);
          expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(true,);
          await next[Symbol.asyncDispose]();
          expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(false,);
        },
      },);
    },),
    it({
      name: 'holds the name at <name>.held with nothing at <name>.lock while held and after release',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding this case's lock file.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'ending',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Name whose lock is taken and let go.
         */
        const name = 'one-ending';
        /**
         Held lock of the name.
         */
        const lock = await acquireRunCommitLock({ lockDirectory, name, },);
        expect(lock.path,).toBe(join(lockDirectory, `${name}.held`,),);
        expect(await readdir(lockDirectory,),).toEqual([`${name}.held`,],);
        await lock[Symbol.asyncDispose]();
        expect(await readdir(lockDirectory,),).toEqual([`${name}.held`,],);
      },
    },),
    it({
      name: 'two living takers never both hold one name and the next takes it after release',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding this case's lock file.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'living',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Name the rivals try together.
         */
        const name = 'one-name';
        /**
         Outcomes of three takers starting together.
         */
        const outcomes = await Promise.all([
          tryHold({ lockDirectory, name, },),
          tryHold({ lockDirectory, name, },),
          tryHold({ lockDirectory, name, },),
        ],);
        /**
         The one taker that won.
         */
        const held = outcomes.filter(function kept(outcome,): outcome is RunCommitMachineLock {
          return outcome !== 'refused';
        },);
        expect(held,).toHaveLength(1,);
        expect(await readdir(lockDirectory,),).toEqual([`${name}.held`,],);
        const [winner,] = held;
        if (winner === undefined)
          throw new Error('no taker held the lock',);
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(true,);
        await winner[Symbol.asyncDispose]();
        /**
         Next taker after the winner released.
         */
        const next = await tryHold({ lockDirectory, name, },);
        expect(next,).not.toBe('refused',);
        if (next !== 'refused')
          await next[Symbol.asyncDispose]();
      },
    },),
    it({
      name: 'a plain lock file left at <name>.lock holds nobody up and the next taker holds <name>.held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding this case's lock file.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'stale',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        const name = 'plain-left';
        /**
         Plain lock file an older program left at the old ending.
         */
        await using plain = await open(
          join(lockDirectory, `${name}.lock`,),
          'w',
        );
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(false,);
        /**
         Next taker that must get the name at once.
         */
        const next = await acquireRunCommitLock({ lockDirectory, name, },);
        expect(next.path,).toBe(join(lockDirectory, `${name}.held`,),);
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(true,);
        await next[Symbol.asyncDispose]();
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(false,);
      },
    },),
    it({
      name: 'an old symbolic lock of a living owner refuses the next taker and counts as held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'old-live',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        const name = 'old-live';
        await symlink(
          `mvm-run-commit-lock pid=${String(process.pid)} start= token=live`,
          join(lockDirectory, `${name}.lock`,),
        );
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(true,);
        expect(await tryHold({ lockDirectory, name, },),).toBe('refused',);
        expect(await readdir(lockDirectory,),).toEqual([`${name}.lock`,],);
      },
    },),
    it({
      name: 'an old symbolic lock of a dead owner holds nobody up and the next taker holds <name>.held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'old-dead',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        const name = 'old-dead';
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=dead`,
          join(lockDirectory, `${name}.lock`,),
        );
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(false,);
        const next = await acquireRunCommitLock({ lockDirectory, name, },);
        expect(next.path,).toBe(join(lockDirectory, `${name}.held`,),);
        expect(await isRunCommitLockHeld({ lockDirectory, name, },),).toBe(true,);
        await next[Symbol.asyncDispose]();
        expect((await readdir(lockDirectory,)).toSorted(),).toEqual([
          `${name}.held`,
          `${name}.lock`,
        ],);
      },
    },),
    it({
      name: 'the sweep frees held lock files older than a day and keeps fresh and held ones',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding the stale, fresh and held lock files.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'sweep-stale',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Time the stale and held lock files were last changed.
         */
        const nowMs = Date.now();
        /**
         A time older than one day.
         */
        const old = new Date(nowMs - MS_PER_DAY - MS_PER_MINUTE,);
        /**
         Lock file no caller holds and whose time is older than a day.
         */
        const stalePath = join(lockDirectory, 'stale-name.held',);
        await writeFile(stalePath, '',);
        await utimes(stalePath, old, old,);
        /**
         Lock file no caller holds and whose time is now.
         */
        const freshPath = join(lockDirectory, 'fresh-name.held',);
        await writeFile(freshPath, '',);
        /**
         Held lock whose file time is older than a day.
         */
        const held = await acquireRunCommitLock({
          lockDirectory,
          name: 'held-old',
        },);
        await utimes(held.path, old, old,);
        /**
         Sweep under test.
         */
        const sweep = await staleLockSweep();
        await sweep({ lockDirectory, nowMs, },);
        expect((await readdir(lockDirectory,)).toSorted(),).toEqual([
          'fresh-name.held',
          'held-old.held',
        ],);
        await held[Symbol.asyncDispose]();
        await sweep({ lockDirectory, nowMs, },);
        expect((await readdir(lockDirectory,)).toSorted(),).toEqual(['fresh-name.held',],);
      },
    },),
    it({
      name: 'a taker that opened a stale lock file notices the sweep unlinked it and holds the new file',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding the lock file a taker opens before the sweep.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
          'sweep-race',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Name whose stale lock file is opened by the taker and swept away.
         */
        const name = 'opened-old';
        /**
         Stale lock file the taker opens before it takes its lock.
         */
        const path = join(lockDirectory, `${name}.held`,);
        await writeFile(path, '',);
        /**
         A time older than one day.
         */
        const old = new Date(Date.now() - MS_PER_DAY - MS_PER_MINUTE,);
        await utimes(path, old, old,);
        /**
         Gate the taker pauses at before locking the file it opened.
         */
        const resume = openGate();
        /**
         Gate the test waits at until the taker reached its pause.
         */
        const reached = openGate();
        /**
         Pending taker paused after opening the stale lock file.
         */
        const taker = acquireRunCommitLock({
          beforeTakingTheLock: async function pause(step,): Promise<void> {
            if (step !== 'beforeLock')
              return;
            reached.release();
            await resume.opened;
          },
          lockDirectory,
          name,
        },);
        await reached.opened;
        /**
         Sweep under test.
         */
        const sweep = await staleLockSweep();
        await sweep({ lockDirectory, nowMs: Date.now(), },);
        expect(await readdir(lockDirectory,),).toEqual([],);
        resume.release();
        /**
         Lock the taker holds after opening the fresh lock file.
         */
        const held = await taker;
        expect(held.path,).toBe(path,);
        expect(await tryHold({ lockDirectory, name, },),).toBe('refused',);
        await held[Symbol.asyncDispose]();
      },
    },),
    it({
      name: 'a command sweeps stale held lock files older than a day and keeps fresh ones',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder holding one stale and one fresh lock file.
         */
        const lockDirectory = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'run-commit-locks',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Lock file older than a day that the command's sweep removes.
         */
        const stalePath = join(lockDirectory, 'stale-command.held',);
        await writeFile(stalePath, '',);
        /**
         A time older than one day.
         */
        const old = new Date(Date.now() - MS_PER_DAY - MS_PER_MINUTE,);
        await utimes(stalePath, old, old,);
        /**
         Fresh lock file that stays.
         */
        const freshPath = join(lockDirectory, 'fresh-command.held',);
        await writeFile(freshPath, '',);
        await runCli({
          args: ['list',],
          backendWords: ['--backend', 'libvirt',],
          sandbox,
        },);
        expect((await readdir(lockDirectory,)).toSorted(),).toEqual(['fresh-command.held',],);
      },
    },),
  ],
},);
