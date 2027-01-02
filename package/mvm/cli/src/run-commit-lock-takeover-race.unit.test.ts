/**
 Two callers start at the same moment beside the link of a dead owner.
 The first takes the link over and holds the name.
 The second has already read the dead owner's text and decided to take
 over when the first makes its own link.
 The second must not remove the first's link: it asks again and is refused.

 The gate is the pause `acquireRunCommitLock` waits at between deciding
 and taking over, so the first caller's link lands in that pause on
 purpose instead of by timing.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  readlink,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RunCommitMachineBusyError,
  acquireRunCommitLock,
  type RunCommitLockPauseStep,
  type RunCommitMachineLock,
} from '../dist/final/node/index.mjs';
import { createSandbox, } from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 Process number no caller can hold, as the kill cases of
 `a-killed-run-commit-leaves-no-machine-of-any-worktree` use it.
 */
const DEAD_PID = 2_147_483_647;

/**
 How long a test waits for the pause before deciding no pause is offered.
 */
const GATE_WAIT_MS = 5_000;

/**
 Text of the dead owner's link every takeover below starts from.
 */
const DEAD_TEXT = `mvm-run-commit-lock pid=${String(DEAD_PID,)} start= token=deadtoken`;


//endregion Constants

//region Helpers

/**
 One pause gate: reached when the caller stops at the named step, released by the test.

 @param step - takeover step the gate holds the caller at

 @returns the pause hook, the reached word and the release
 */
function gateAtPause(step: RunCommitLockPauseStep,): {
  readonly hook: (at: RunCommitLockPauseStep,) => Promise<void>;
  readonly reached: Promise<void>;
  readonly release: () => void;
  readonly wasReached: () => boolean;
} {
  /**
   Gate state the two promises below fill in as they are made.
   */
  const state: {
    reachedFlag: boolean;
    markReached: () => void;
    release: () => void;
  } = {
    markReached: function noop(): void {
      // Replaced by the reached promise below.
    },
    reachedFlag: false,
    release: function noop(): void {
      // Replaced by the held promise below.
    },
  };
  /**
   The word the named step was reached.
   */
  const reached = new Promise<void>(function waiting(resolve,): void {
    state.markReached = function markReached(): void {
      state.reachedFlag = true;
      resolve();
    };
  },);
  /**
   The pause, released by `release`.
   */
  const held = new Promise<void>(function pausing(resolve,): void {
    state.release = resolve;
  },);
  return {
    hook: async function pause(at,): Promise<void> {
      if (at !== step)
        return;
      state.markReached();
      await held;
    },
    reached,
    release: function release(): void {
      state.release();
    },
    wasReached: function wasReached(): boolean {
      return state.reachedFlag;
    },
  };
}

/**
 Outcome of one acquisition: its lock, or the busy refusal.

 @param acquisition - acquisition in flight

 @returns the held lock, or 'refused' for a busy refusal
 */
async function outcomeOf(
  acquisition: Promise<RunCommitMachineLock>,
): Promise<RunCommitMachineLock | 'refused'> {
  try {
    return await acquisition;
  }
  catch (error: unknown) {
    if (error instanceof RunCommitMachineBusyError)
      return 'refused';
    throw error;
  }
}

/**
 Text at a path, or 'missing' when no link stands there.

 @param path - link to read

 @returns link text, or 'missing'
 */
async function textOrMissing(path: string,): Promise<string> {
  try {
    return await readlink(path,);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return 'missing';
    throw error;
  }
}

/**
 Plants the dead owner's link in a fresh lock folder.

 @param sandboxHome - disposable home holding the lock folder

 @param name - machine name without mvm's prefix

 @returns the lock folder and the link path
 */
async function deadLockFolder({
  name,
  sandboxHome,
}: {
  readonly name: string;
  readonly sandboxHome: string;
},): Promise<{ readonly lockDirectory: string; readonly path: string; }> {
  /**
   Folder holding the one lock link.
   */
  const lockDirectory = join(
    sandboxHome,
    'locks',
    name,
  );
  await mkdir(
    lockDirectory,
    { recursive: true, },
  );
  /**
   Path of the lock link.
   */
  const path = join(
    lockDirectory,
    `${name}.lock`,
  );
  await symlink(
    DEAD_TEXT,
    path,
  );
  return { lockDirectory, path, };
}

/**
 Tries to hold the lock once, naming the outcome without losing a held lock.

 @param lockDirectory - folder holding lock links

 @param name - machine name without mvm's prefix

 @returns the held lock, or the busy refusal as text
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
 Stops one taker at a step, lets two more takers try while it is stopped, then lets it finish.

 @param input - sandbox home, machine name and step

 @returns what the rivals saw during the pause, what the link said then and at the end, and who won
 */
async function takersAtStep({
  name,
  sandboxHome,
  step,
  takerCount,
}: {
  readonly name: string;
  readonly sandboxHome: string;
  readonly step: RunCommitLockPauseStep;
  readonly takerCount: 2 | 3;
},): Promise<{
  readonly during: readonly string[];
  readonly duringText: string;
  readonly finalText: string;
  readonly leftovers: readonly string[];
  readonly outcomes: readonly string[];
  readonly winner: string;
}> {
  /**
   Lock folder, link path, and the dead text planted at it.
   */
  const { lockDirectory, path, } = await deadLockFolder({
    name,
    sandboxHome,
  },);
  /**
   Gate holding the paused taker at the named step.
   */
  const gate = gateAtPause(step,);
  /**
   The paused taker's outcome: its lock, or the busy refusal.
   */
  const pausedOutcome = outcomeOf(acquireRunCommitLock({
    beforeTakingOverALink: gate.hook,
    lockDirectory,
    name,
  },),);
  await Promise.race([
    gate.reached,
    delay(GATE_WAIT_MS,),
  ],);
  expect(gate.wasReached(),).toBe(true,);
  /**
   First rival while the paused taker is stopped, and any lock it takes.
   */
  const second = await tryHold({ lockDirectory, name, },);
  /**
   Third taker while the paused taker is stopped, and any lock it takes.
   */
  const third = (takerCount === 3) ? await tryHold({ lockDirectory, name, },) : 'refused';
  /**
   Text of the link while the paused taker is stopped.
   */
  const duringText = await textOrMissing(path,);
  gate.release();
  /**
   Paused taker's outcome after it is released.
   */
  const paused = await pausedOutcome;
  /**
   Text of the link after every taker answered.
   */
  const finalText = await textOrMissing(path,);
  /**
   The one taker left holding the name, if any.
   */
  const winner = (second !== 'refused')
    ? 'second'
    : ((third !== 'refused') ? 'third' : ((paused !== 'refused') ? 'paused' : 'none'));
  if (second !== 'refused')
    await second[Symbol.asyncDispose]();
  if (third !== 'refused')
    await third[Symbol.asyncDispose]();
  if (paused !== 'refused')
    await paused[Symbol.asyncDispose]();
  return {
    during: [
      second === 'refused' ? 'refused' : 'held',
      ...((takerCount === 3) ? [third === 'refused' ? 'refused' : 'held',] : []),
    ],
    duringText,
    finalText,
    leftovers: (await readdir(lockDirectory,)).filter(function besideLink(entry,): boolean {
      return entry !== `${name}.lock`;
    },),
    outcomes: [
      second === 'refused' ? 'refused' : 'held',
      ...((takerCount === 3) ? [third === 'refused' ? 'refused' : 'held',] : []),
      paused === 'refused' ? 'refused' : 'held',
    ],
    winner,
  };
}

/**
 Starts one taker in a child process, stops it at a step, and kills it there.

 @param input - lock folder, machine name, step and disposable home

 @returns text of the primary link the killed taker left
 */
async function killTakerAtStep({
  lockDirectory,
  name,
  sandboxHome,
  step,
}: {
  readonly lockDirectory: string;
  readonly name: string;
  readonly sandboxHome: string;
  readonly step: RunCommitLockPauseStep;
},): Promise<string> {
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
  beforeTakingOverALink: async (step) => {
    if (step !== process.env.PAUSE_STEP) return;
    process.stdout.write('at-step\\n');
    await new Promise(() => {});
  },
});
`;
  /**
   Child taker that is killed at the step.
   */
  const child = spawn(
    process.execPath,
    ['--input-type=module', '--eval', script,],
    {
      env: {
        HOME: sandboxHome,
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
  return await readlink(join(lockDirectory, `${name}.lock`,),);
}

/**
 The takeover steps a test can stop a taker at, in the order they run.
 */
const PAUSE_STEPS = [
  'beforeClaim',
  'afterClaim',
  'beforeCheck',
  'beforeReplace',
  'beforeReleaseClaims',
] as const;


//endregion Helpers

await describe({
  name: '',
  children: [
    ...([2, 3] as const).flatMap(function takers(takerCount,): readonly ReturnType<typeof it>[] {
      return PAUSE_STEPS.map(function atStep(step,): ReturnType<typeof it> {
        return it({
          name: `${String(takerCount,)} takers with each stopped at ${step} leave one holder and no claim link`,
          fn: async () => {
            await using sandbox = await createSandbox({},);
            for (let stopped = 0; stopped < takerCount; stopped += 1) {
              /**
               What the stopped taker and its rivals left.
               */
              // oxlint-disable-next-line no-await-in-loop -- each stopped taker runs alone, in turn
              const result = await takersAtStep({
                name: `raced-${String(takerCount,)}-${String(stopped,)}`,
                sandboxHome: sandbox.home,
                step,
                takerCount,
              },);
              expect(result.winner,).toBe(step === 'beforeClaim' ? 'second' : 'paused',);
              expect(result.outcomes.filter(function held(outcome,): boolean {
                return outcome === 'held';
              },),).toHaveLength(1,);
              const expectedDuring = (step === 'beforeClaim')
                ? ['held', ...Array.from({ length: takerCount - 2, }, () => 'refused',),]
                : Array.from({ length: takerCount - 1, }, () => 'refused',);
              expect(result.during,).toEqual(expectedDuring,);
              if ((step === 'beforeClaim') || (step === 'beforeReleaseClaims'))
                expect(result.duringText,).not.toBe(DEAD_TEXT,);
              else
                expect(result.duringText,).toBe(DEAD_TEXT,);
              expect(result.finalText,).not.toBe(DEAD_TEXT,);
              if (step === 'beforeClaim')
                expect(result.finalText,).toBe(result.duringText,);
              expect(result.leftovers,).toEqual([],);
            }
          },
        },);
      },);
    },),
    it({
      name: 'a taker killed between claiming and replacing leaves the dead link, and the next taker still gets the name',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        for (const step of ['beforeCheck', 'beforeReplace',] as const) {
          /**
           Machine name this case takes over.
           */
          const name = `killed-${step}`;
          /**
           Lock folder and dead link path.
           */
          // oxlint-disable-next-line no-await-in-loop -- each killed taker runs alone, in turn
          const { lockDirectory, path, } = await deadLockFolder({ name, sandboxHome: sandbox.home, },);
          // oxlint-disable-next-line no-await-in-loop -- the killed taker must die before the next one tries
          expect(await killTakerAtStep({ lockDirectory, name, sandboxHome: sandbox.home, step, },),).toBe(DEAD_TEXT,);
          /**
           Next taker that must get the name after the killed one.
           */
          // oxlint-disable-next-line no-await-in-loop -- the next taker runs only after the killed one died
          const next = await acquireRunCommitLock({ lockDirectory, name, },);
          // oxlint-disable-next-line no-await-in-loop -- read the link this case is about, in turn
          expect(await readlink(path,),).not.toBe(DEAD_TEXT,);
          // oxlint-disable-next-line no-await-in-loop -- let this case's link go before the next case
          await next[Symbol.asyncDispose]();
        }
      },
    },),
    ...PAUSE_STEPS.map(function sequentialKills(step,): ReturnType<typeof it> {
      return it({
        name: `four takers killed one after another at ${step} leave the name free for the next taker`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           Machine name whose takers are killed in turn.
           */
          const name = `killed-in-turn-${step}`;
          /**
           Lock folder and link path.
           */
          const { lockDirectory, } = await deadLockFolder({ name, sandboxHome: sandbox.home, },);
          for (let killed = 0; killed < 4; killed += 1) {
            // oxlint-disable-next-line no-await-in-loop -- each killed taker must die before the next one starts
            await killTakerAtStep({ lockDirectory, name, sandboxHome: sandbox.home, step, },);
          }
          /**
           Next taker that must get the name at once.
           */
          const next = await acquireRunCommitLock({ lockDirectory, name, },);
          await next[Symbol.asyncDispose]();
        },
      },);
    },),
    it({
      name: 'a living holder keeps its link while other takers try',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder and link path.
         */
        const { lockDirectory, path, } = await deadLockFolder({ name: 'living', sandboxHome: sandbox.home, },);
        /**
         Holder that takes the dead link over and keeps living.
         */
        const holder = await acquireRunCommitLock({ lockDirectory, name: 'living', },);
        /**
         Text of the living holder's link.
         */
        const heldText = await readlink(path,);
        /**
         What other takers answer while the holder lives.
         */
        const answers = await Promise.all([
          tryHold({ lockDirectory, name: 'living', },),
          tryHold({ lockDirectory, name: 'living', },),
          tryHold({ lockDirectory, name: 'living', },),
        ],);
        expect(answers.every(function refused(answer,): boolean {
          return answer === 'refused';
        },),).toBe(true,);
        expect(await readlink(path,),).toBe(heldText,);
        expect((await readdir(lockDirectory,)).filter(function beside(entry,): boolean {
          return entry !== 'living.lock';
        },),).toEqual([],);
        await holder[Symbol.asyncDispose]();
      },
    },),
  ],
},);
