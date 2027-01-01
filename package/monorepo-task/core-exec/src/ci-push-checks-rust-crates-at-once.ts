/**
 How many crates of a Rust check run at once on this machine, and the pool that runs them with each crate's output printed
 as one group when it is done.

 The share comes from the machine's processors and memory, read at run time, never from a typed number for one kind of
 runner. Measured for the Rust lint check on 2026-12-26 over all 91 crates: six at once on a Namespace machine of 16
 processors and 32 GB took 623 seconds with nothing built before and 264 with everything built, and memory held although
 Cargo starts a compiler for each processor in every crate (runs 51946926452 and 51948528397). The Rust tests check with
 nothing built before took 1,537 seconds for 83 crates with six at once on that machine, and 2,179 for 78 crates one after
 another (runs 51985617526 and 51965926356). Two at once on a GitHub
 machine of 4 processors and 16 GB saved nothing, 115 machine-minutes against 117 for one after another (run 51952473669),
 because one crate's compilers keep all four busy. So a crate reserves two and a half processors and 4 GiB, beside 2 GiB
 for the runner, Node and Pants.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import { PART_LIMIT_MILLISECONDS, } from './ci-push-checks-package-tests-task.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

//region Constants

/**
 Processors one crate reserves.
 */
export const RUST_CRATE_PROCESSORS_PER_CRATE: number = 2.5;

/**
 Memory one crate reserves for Pants, Cargo and its compiler processes.
 */
export const RUST_CRATE_MEMORY_PER_CRATE_BYTES: number = 4_294_967_296;

/**
 Memory kept for the runner, Node, Pants and the step itself beside the crates.
 */
export const RUST_CRATE_RUNNER_MEMORY_BYTES: number = 2_147_483_648;

/**
 How many lines name the crates still running within one task's limit, as the unit test runner names its files.
 */
const STILL_RUNNING_LINES_PER_LIMIT = 10;

/**
 How often a line names the crates still running: ten lines within one task's 1,200 s limit, so a crate that hangs is
 named long before its task is stopped.
 */
export const CRATE_PROGRESS_INTERVAL_MILLISECONDS: number = PART_LIMIT_MILLISECONDS / STILL_RUNNING_LINES_PER_LIMIT;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Why a crate the leg had no time left to start is red.
 */
export const CRATE_TIME_RAN_OUT_REASON = 'the shard\'s time ran out before it started';

//endregion Constants

//region The machine's share

/**
 The most crates that run at once, however large the machine is. Each of them starts as many compilers and tests as there
 are processors, so more crates on more processors would raise the load on each processor. On 2027-01-01 twelve at once on
 32 processors turned 22 tests red, most of them at a time limit, and six on 16 turned 11 red.
 */
export const RUST_CRATES_AT_MOST = 6;

/**
 How many crates may run at once on a machine with the given processors and memory.

 @param processors - whole processors the machine has

 @param totalMemoryBytes - the machine's memory in bytes

 @returns at least one crate, and no more than the processors and memory shares allow

 @example
 ```ts
 cratesAtOnceOf({ processors: 16, totalMemoryBytes: 32 * 1024 ** 3 }); // 6
 ```
 */
export function cratesAtOnceOf({
  processors,
  totalMemoryBytes,
}: {
  readonly processors: number;
  readonly totalMemoryBytes: number;
},): number {
  /**
   Crates the processors can feed.
   */
  const byProcessors = Math.floor(
    processors / RUST_CRATE_PROCESSORS_PER_CRATE,
  );
  /**
   Memory left for crates after the runner's own share.
   */
  const memoryForCrates = Math.max(
    0,
    totalMemoryBytes - RUST_CRATE_RUNNER_MEMORY_BYTES,
  );
  /**
   Crates the memory can hold, one per 4 GiB.
   */
  const byMemory = Math.floor(
    memoryForCrates / RUST_CRATE_MEMORY_PER_CRATE_BYTES,
  );
  return Math.max(
    1,
    Math.min(
      byProcessors,
      byMemory,
      RUST_CRATES_AT_MOST,
    ),
  );
}

//endregion The machine's share

//region The pool

/**
 What each crate of a Rust check leaves, before its time is added.
 */
export type CratePoolOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   Whether its targets passed, one failed, or none was started.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   The task limit that stopped the crate, absent when its task ended by itself.
   */
  readonly stoppedAfterMilliseconds?: number;
};

/**
 The complete lines a crate's buffered output holds, without a trailing empty line.

 @param text - the crate's buffered output

 @returns the lines to print in its group

 @example
 ```ts
 linesOfOutput({ text: 'a\nb\n' }); // ['a', 'b']
 ```
 */
export function linesOfOutput({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The lines between the output's line breaks.
   */
  const lines = text.split('\n',);
  if (lines.at(-1,) === '') lines.pop();
  return lines;
}

/**
 Whether a crate never needs to run while no other crate runs.

 @returns false, because a crate without that need shares the pool

 @example
 ```ts
 neverRunsAlone(); // false
 ```
 */
function neverRunsAlone(): boolean {
  return false;
}

/**
 How one crate's check names the list its measured time belongs to.

 Imports nothing, because the jobs run it with the runner's own Node.
 */
export type CrateMeasuredTime = {
  /**
   The list name measured-time lines carry.
   */
  readonly list: string;
  /**
   The time the list holds for a crate.

   @param folder - the crate folder

   @returns the listed milliseconds
   */
  readonly listedMillisecondsOf: (folder: string,) => number;
};

/**
 What a crate's run is given while it is buffered.

 Imports nothing, because the jobs run it with the runner's own Node.
 */
export type BufferedCrateRun = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   The crate's position in the shard, from zero.
   */
  readonly at: number;
  /**
   Appends raw output to the crate's buffer.

   @param text - the output text
   */
  readonly write: (text: string,) => void;
  /**
   Appends one line and its break to the crate's buffer.

   @param line - the line's text
   */
  readonly print: (line: string,) => void;
};

/**
 Runs each crate of a shard in the bounded pool of at most the machine's share, buffering each crate's output and
 printing it as one group when that crate is done.

 A crate that starts only after the deadline is red as not looked at. The measured-time line is printed only when the
 pool ran one crate at a time, so a time measured beside others never enters a list of GitHub's one-after-another times.

 @param folders - the shard's crate folders, in the order they start

 @param deadline - the moment after which no further crate starts, in milliseconds since the epoch

 @param now - reads the moment

 @param processors - whole processors the machine has, read from the machine at run time

 @param totalMemoryBytes - the machine's memory in bytes, read from the machine at run time

 @param progressIntervalMilliseconds - how often a line names the crates still running

 @param groupTitleOf - names one crate's group when it is printed

 @param notLookedAtOf - builds the red outcome of a crate the deadline left unstarted

 @param runCrate - checks one crate with its buffered output writers

 @param measuredTimeOf - the list a measured time belongs to, and its listed time

 @param afterOutcomeOf - prints a crate's pass or failure line after its time is reported

 @param aloneOf - whether a crate runs while no other crate runs

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate, in the order of `folders`

 @example
 ```ts
 await runCratesInBoundedPool({
   folders: ['package/a/core'],
   groupTitleOf: ({ folder, at, count }) => `${folder}: test (${at + 1} of ${count})`,
   notLookedAtOf: ({ folder, reason }) => ({ folder, verdict: 'not-looked-at', reason, failingLines: [] }),
   runCrate: async () => ({ folder: 'package/a/core', verdict: 'passed', reason: '', failingLines: [] }),
   measuredTimeOf: { list: 'example', listedMillisecondsOf: () => 1 },
 });
 ```
 */
export async function runCratesInBoundedPool<Outcome extends CratePoolOutcome>({
  folders,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
  progressIntervalMilliseconds = CRATE_PROGRESS_INTERVAL_MILLISECONDS,
  groupTitleOf,
  notLookedAtOf,
  runCrate,
  measuredTimeOf,
  afterOutcomeOf,
  aloneOf,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly deadline?: number;
  readonly now?: () => number;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
  readonly progressIntervalMilliseconds?: number;
  readonly groupTitleOf: (request: {
    readonly folder: string;
    readonly at: number;
    readonly count: number;
  },) => string;
  readonly notLookedAtOf: (request: {
    readonly folder: string;
    readonly reason: string;
  },) => Outcome;
  readonly runCrate: (request: BufferedCrateRun,) => Promise<Outcome>;
  readonly measuredTimeOf: CrateMeasuredTime;
  readonly afterOutcomeOf?: (request: {
    readonly folder: string;
    readonly outcome: Outcome;
    readonly milliseconds: number;
  },) => void;
  readonly aloneOf?: (folder: string,) => boolean;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly (Outcome & { readonly milliseconds: number })[]> {
  /**
   How many crates run at once on this machine.
   */
  const atOnce = cratesAtOnceOf({
    processors,
    totalMemoryBytes,
  },);
  /**
   The crates running now, with when each started, so a progress line can name them.
   */
  const running = new Map<string, { readonly startedAt: number; }>();
  /**
   What names the running crates while the pool works.
   */
  const progress = setInterval(
    function nameRunningCrates(): void {
      if (running.size === 0) return;
      /**
       Each running crate with the seconds it has run.
       */
      const names = [...running,].map(function named(
        entry: readonly [
          string,
          { readonly startedAt: number; },
        ],
      ): string {
        /**
         The crate folder and when it started.
         */
        const [folder, state,] = entry;
        return `${folder} (${String(Math.round((now() - state.startedAt) / MILLISECONDS_PER_SECOND,),)} s)`;
      },);
      print(`crates still running: ${names.join(', ',)}`,);
    },
    progressIntervalMilliseconds,
  );
  /**
   Stops the progress timer when this run ends.
   */
  using _progressCleanup = {
    [Symbol.dispose](): void {
      clearInterval(progress,);
    },
  };
  /**
   Whether a crate runs while no other crate runs.
   */
  const runsAlone = aloneOf ?? neverRunsAlone;
  /**
   How many crates hold a slot now, how many wait for a turn alone, and whether one runs alone now.
   */
  const state = {
    activeCount: 0,
    waitingAloneCount: 0,
    aloneRunning: false,
  };
  /**
   Resolves the crates waiting for their turn to start.
   */
  const turnWaiters: (() => void)[] = [];
  /**
   Wakes every crate waiting for a turn to start.
   */
  function wakeTurnWaiters(): void {
    for (const resolve of turnWaiters.splice(
      0,
    )) resolve();
  }
  /**
   Whether the deadline has passed.

   @returns whether no further crate may start

   @example
   ```ts
   if (deadlinePassed()) return notLookedAt({ folder });
   ```
   */
  function deadlinePassed(): boolean {
    return now() >= deadline;
  }
  /**
   The outcome of a crate the deadline left unstarted.

   @param folder - the crate folder

   @returns its red outcome

   @example
   ```ts
   notLookedAt({ folder: 'package/a/core' });
   ```
   */
  function notLookedAt({ folder, }: { readonly folder: string; },): Outcome & { readonly milliseconds: number } {
    printError(`::error::${folder} was not looked at: ${CRATE_TIME_RAN_OUT_REASON}`,);
    return {
      ...notLookedAtOf({
        folder,
        reason: CRATE_TIME_RAN_OUT_REASON,
      },),
      milliseconds: 0,
    };
  }
  return await runInBoundedPool({
    items: folders,
    atOnce,
    run: async function runOneCrate(
      folder: string,
      at: number,
    ): Promise<Outcome & { readonly milliseconds: number }> {
      if (deadlinePassed()) return notLookedAt({ folder, },);
      /**
       Whether this crate must run while no other crate runs.
       */
      const isAlone = runsAlone(folder,);
      if (isAlone) state.waitingAloneCount += 1;
      /**
       Whether this crate may start now.
       */
      const turnAllowed = isAlone
        ? function aloneTurn(): boolean {
          return (state.activeCount === 0) && (!state.aloneRunning);
        }
        : function sharedTurn(): boolean {
          return (!state.aloneRunning) && (state.waitingAloneCount === 0);
        };
      /* oxlint-disable eslint/no-await-in-loop -- it waits for every running crate to finish before it may start. */
      while (!turnAllowed()) {
        /**
         The promise that wakes this crate when a running crate ends.
         */
        const turn = Promise.withResolvers<void>();
        turnWaiters.push(turn.resolve,);
        await turn.promise;
      }
      /* oxlint-enable eslint/no-await-in-loop */
      if (isAlone) {
        state.waitingAloneCount -= 1;
        if (deadlinePassed()) {
          wakeTurnWaiters();
          return notLookedAt({ folder, },);
        }
        state.aloneRunning = true;
      }
      else if (deadlinePassed()) {
        wakeTurnWaiters();
        return notLookedAt({ folder, },);
      }
      state.activeCount += 1;
      /**
       When this crate started.
       */
      const startedAt = now();
      /**
       This crate's buffered output, kept apart from every other crate's.
       */
      const buffered: string[] = [];
      /**
       Appends raw text to this crate's output.

       @param text - the output text

       @example
       ```ts
       append('a line\n');
       ```
       */
      function append(text: string,): void {
        buffered.push(text,);
      }
      /**
       Appends one line and its break to this crate's output.

       @param line - the line's text

       @example
       ```ts
       appendLine('a line');
       ```
       */
      function appendLine(line: string,): void {
        append(`${line}\n`,);
      }
      running.set(
        folder,
        { startedAt, },
      );
      /**
       Whether this crate's group has been printed and its slot released.
       */
      const released = { done: false, };
      /**
       Prints this crate's group, releases its slot and wakes waiting crates.

       @example
       ```ts
       release();
       ```
       */
      function release(): void {
        if (released.done) return;
        released.done = true;
        if (isAlone) state.aloneRunning = false;
        state.activeCount -= 1;
        running.delete(folder,);
        print(`::group::${groupTitleOf({
          folder,
          at,
          count: folders.length,
        },)}`,);
        for (const line of linesOfOutput({ text: buffered.join('',), },)) print(line,);
        print('::endgroup::',);
        wakeTurnWaiters();
      }
      /**
       Releases the crate's slot and prints its group however its run ends.
       */
      using _crateCleanup = {
        [Symbol.dispose](): void {
          release();
        },
      };
      /**
       What became of the crate, without the time it took.
       */
      const outcome = await runCrate({
        folder,
        at,
        write: append,
        print: appendLine,
      },);
      release();
      /**
       How long it took, while the crates beside it ran too.
       */
      const milliseconds = now() - startedAt;
      if (atOnce === 1) {
        measuredTime.reportMeasuredTime({
          list: measuredTimeOf.list,
          item: folder,
          milliseconds,
          listedMilliseconds: measuredTimeOf.listedMillisecondsOf(folder,),
          passed: outcome.verdict === 'passed',
          ...(outcome.stoppedAfterMilliseconds === undefined ? {} : { stoppedAtMilliseconds: outcome.stoppedAfterMilliseconds, }),
        },);
      }
      afterOutcomeOf?.({
        folder,
        outcome,
        milliseconds,
      },);
      return {
        ...outcome,
        milliseconds,
      };
    },
  },);
}

//endregion The pool
