/**
 The Rust lint check of `.github/workflows/push-checks.yml`: each crate of a shard has its locked dependencies fetched,
 then its rustfmt check and its Clippy targets run once, each through Pants. A crate with code that Linux does not
 compile then has its own Clippy commands run once more for each such system (`ci-push-checks-rust-lint-job-other-systems.ts`).

 A crate with a finding, a target that does not run or no Clippy target at all is red: it is named in an error
 annotation and in the run's last lines, and carried in the state token the record step takes, so the next push lints it
 again even when it changed nothing. A crate the run had no time left to start is carried the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import { PART_LIMIT_MILLISECONDS, } from './ci-push-checks-package-tests-task.ts';
import { cratesAtOnceOf, } from './ci-push-checks-rust-lint-crates-at-once.ts';
import {
  type CrateBuildReader,
  type CrateFetcher,
  type CrateLintOutcome,
  type CrateTaskRunner,
  fetchCrate,
  outcomeOf,
  runPantsTask,
  type ShardTools,
} from './ci-push-checks-rust-lint-one-crate.ts';
import {
  otherSystemLintsOfCrate,
  type CrateOtherSystemReader,
} from './ci-push-checks-rust-lint-job-other-systems.ts';
import {
  runCrateCargo,
  type CrateCargoRunner,
} from './ci-push-checks-rust-lint-job-other-system-runs.ts';
import { crateBuildText, } from './ci-push-checks-rust-lint-job-targets.ts';
import {
  RUST_JOB_PREREQUISITES,
  type RustJobPrerequisite,
} from './ci-push-checks-rust-job-prerequisites.data.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import * as rustTimes from './ci-push-checks-rust-lint-times.data.ts';

export type {
  CrateBuildReader,
  CrateFetcher,
  CrateLintOutcome,
  CrateTaskRunner,
} from './ci-push-checks-rust-lint-one-crate.ts';

//region Constants

/**
 How many lines name the crates still running within one task's limit, as the unit test runner names its files.
 */
const STILL_RUNNING_LINES_PER_LIMIT = 10;

/**
 How often a line names the crates still running: ten lines within one task's 1,200 s limit, so a crate that hangs
 is named long before its task is stopped.
 */
const CRATE_PROGRESS_INTERVAL_MILLISECONDS = PART_LIMIT_MILLISECONDS / STILL_RUNNING_LINES_PER_LIMIT;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Linting the crates of one shard

/**
 The complete lines a crate's buffered output holds, without a trailing empty line.

 @param text - the crate's buffered output

 @returns the lines to print in its group

 @example
 ```ts
 linesOfOutput({ text: 'a\nb\n' }); // ['a', 'b']
 ```
 */
function linesOfOutput({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The lines between the output's line breaks.
   */
  const lines = text.split('\n',);
  if (lines.at(-1,) === '') lines.pop();
  return lines;
}

/**
 Lints each crate of one shard, up to the machine's share of crates at once. Each crate's own targets still run in
 order, and its output is buffered until it is done so each group holds one crate's lines and no other's.

 @param folders - the shard's crate folders, in the order they start

 @param cwd - the checkout root

 @param deadline - the moment after which no further crate starts, in milliseconds since the epoch

 @param now - reads the moment

 @param processors - whole processors the machine has, read from the machine at run time

 @param totalMemoryBytes - the machine's memory in bytes, read from the machine at run time

 @param progressIntervalMilliseconds - how often a line names the crates still running

 @param buildTextOf - reads a crate's `BUILD` file

 @param fetch - fetches a crate's dependencies

 @param runTask - runs one task through Pants

 @param otherSystemLints - reads what a crate needs for its code that Linux does not compile

 @param runCargo - runs cargo in a crate

 @param prerequisites - what a crate needs before its targets

 @param job - the job this runs in, empty outside GitHub

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate, in the order of `folders`

 @example
 ```ts
 await lintCrates({ folders: ['package/or-throw/core'], cwd: process.cwd() });
 ```
 */
export async function lintCrates({
  folders,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
  progressIntervalMilliseconds = CRATE_PROGRESS_INTERVAL_MILLISECONDS,
  buildTextOf = crateBuildText,
  fetch = fetchCrate,
  runTask = runPantsTask,
  otherSystemLints = otherSystemLintsOfCrate,
  runCargo = runCrateCargo,
  prerequisites = RUST_JOB_PREREQUISITES,
  job = process.env
    .GITHUB_JOB
    ?? '',
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
  readonly progressIntervalMilliseconds?: number;
  readonly buildTextOf?: CrateBuildReader;
  readonly fetch?: CrateFetcher;
  readonly runTask?: CrateTaskRunner;
  readonly otherSystemLints?: CrateOtherSystemReader;
  readonly runCargo?: CrateCargoRunner;
  readonly prerequisites?: Readonly<Record<string, RustJobPrerequisite>>;
  readonly job?: string;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateLintOutcome[]> {
  /**
   What this shard lints with.
   */
  const tools: ShardTools = {
    cwd,
    buildTextOf,
    fetch,
    runTask,
    otherSystemLints,
    runCargo,
    prerequisites,
    job,
    print,
  };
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
   The outcome of one crate that has not started because the deadline passed.

   @param folder - the crate folder

   @returns its red outcome

   @example
   ```ts
   notLookedAt({ folder: 'package/a/b' });
   ```
   */
  function notLookedAt({ folder, }: { readonly folder: string; },): CrateLintOutcome {
    /**
     Why a crate the leg had no time left for is red.
     */
    const reason = 'was not looked at: the shard\'s time ran out before it started';
    printError(`::error::${folder} ${reason}`,);
    return {
      folder,
      verdict: 'not-looked-at',
      problems: [reason,],
      failedTasks: [],
      failedCommands: [],
      findingCount: 0,
      findings: [],
      milliseconds: 0,
    };
  }
  return await runInBoundedPool({
    items: folders,
    atOnce,
    run: async function lintOneCrate(
      folder: string,
      at: number,
    ): Promise<CrateLintOutcome> {
      if (now() >= deadline) return notLookedAt({ folder, },);
      /**
       When this crate started.
       */
      const startedAt = now();
      /**
       This crate's buffered output, kept apart from every other crate's.
       */
      const buffered: string[] = [];
      /**
       Appends to this crate's output.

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
       This crate's tools: the shard's, with every line and stream going into this crate's buffer.
       */
      const crateTools: ShardTools = {
        ...tools,
        print: function bufferLine(line: string,): void {
          append(`${line}\n`,);
        },
        fetch: async function fetched(request,) {
          return await tools.fetch({
            ...request,
            write: append,
          },);
        },
        runTask: async function ranTask(request,) {
          return await tools.runTask({
            ...request,
            write: append,
          },);
        },
        runCargo: async function ranCargo(request,) {
          return await tools.runCargo({
            ...request,
            write: append,
          },);
        },
      };
      /**
       Prints this crate's one group, after its run ended whether it passed or failed.
       */
      function flushGroup(): void {
        print(`::group::${folder}: Clippy and rustfmt (${String(at + 1,)} of ${String(folders.length,)})`,);
        for (const line of linesOfOutput({ text: buffered.join('',), },)) print(line,);
        print('::endgroup::',);
      }
      running.set(
        folder,
        { startedAt, },
      );
      /**
       What became of the crate, with its output flushed and it no longer named as running.

       @returns what became of it, without the time it took

       @example
       ```ts
       await runBuffered();
       ```
       */
      async function runBuffered(): Promise<Omit<CrateLintOutcome, 'milliseconds'>> {
        /**
         Removes this crate from the running set and prints its group when its run ends.
         */
        using _finished = {
          [Symbol.dispose](): void {
            running.delete(folder,);
            flushGroup();
          },
        };
        return await outcomeOf({
          folder,
          tools: crateTools,
        },);
      }
      /**
       What became of the crate.
       */
      const outcome = await runBuffered();
      /**
       How long it took, while the crates beside it ran too.
       */
      const milliseconds = now() - startedAt;
      measuredTime.reportMeasuredTime({
        list: measuredTime.MEASURED_TIME_LISTS
          .rustLint,
        item: folder,
        milliseconds,
        listedMilliseconds: rustTimes.RUST_LINT_MILLISECONDS[folder] ?? rustTimes.DEFAULT_RUST_LINT_MILLISECONDS,
        passed: outcome.verdict === 'passed',
      },);
      if (outcome.verdict !== 'passed') {
        printError(`::error::${folder} failed the Rust lint: ${outcome.problems
          .join('; ',)}${outcome.findingCount === 0 ? '' : ` (${String(outcome.findingCount,)} finding(s))`}`,);
      }
      return {
        ...outcome,
        milliseconds,
      };
    },
  },);
}

//endregion Linting the crates of one shard

//region The run's last lines

/**
 The run's last lines: how long each crate took, then each red crate with its problems and first findings.

 @param outcomes - what became of each crate

 @returns the lines

 @example
 ```ts
 summaryLinesOfLint({ outcomes });
 ```
 */
export function summaryLinesOfLint({ outcomes, }: {
  readonly outcomes: readonly CrateLintOutcome[];
},): readonly string[] {
  /**
   The red crates.
   */
  const red = outcomes.filter(function isRed(outcome: CrateLintOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    'Seconds each crate took:',
    ...outcomes.map(function timeLine(outcome: CrateLintOutcome,): string {
      return `  ${outcome.folder} ${String(Math.round(outcome.milliseconds / MILLISECONDS_PER_SECOND,),)}`;
    },),
    red.length === 0
      ? `All ${String(outcomes.length,)} crate(s) passed Clippy and rustfmt`
      : `${String(red.length,)} of ${String(outcomes.length,)} crate(s) are red:`,
    ...red.flatMap(function linesOfCrate(outcome: CrateLintOutcome,): readonly string[] {
      return [
        `  ${outcome.folder}: ${outcome.problems
          .join('; ',)}; ${String(outcome.findingCount,)} finding(s)`,
        ...outcome.findings
          .map(function indented(finding: string,): string {
            return `    ${finding}`;
          },),
      ];
    },),
  ];
}

//endregion The run's last lines
