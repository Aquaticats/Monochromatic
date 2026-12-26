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

import {
  PART_LIMIT_MILLISECONDS,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { cratesAtOnceOf, } from './ci-push-checks-rust-lint-crates-at-once.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';
import {
  findingsOfOutput,
  problemOfRun,
} from './ci-push-checks-rust-lint-job-findings.ts';
import {
  otherSystemLintsOfCrate,
  type CrateOtherSystemReader,
} from './ci-push-checks-rust-lint-job-other-systems.ts';
import {
  crateBuildText,
  crateLintTargetsOf,
} from './ci-push-checks-rust-lint-job-targets.ts';
import {
  runCrateCargo,
  runOtherSystemLints,
  type CrateCargoRunner,
} from './ci-push-checks-rust-lint-job-other-system-runs.ts';
import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
import {
  RUST_JOB_PREREQUISITES,
  type RustJobPrerequisite,
} from './ci-push-checks-rust-job-prerequisites.data.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import * as rustTimes from './ci-push-checks-rust-lint-times.data.ts';

//region Constants

/**
 How many of one crate's findings the run's last lines repeat.
 */
const REPEATED_FINDING_LIMIT = 3;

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

//region What a run answers

/**
 What became of one crate of a shard.
 */
export type CrateLintOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   Whether its targets passed, one of them failed, or none was run.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   Why it is red, one line a problem, or none for a pass.
   */
  readonly problems: readonly string[];
  /**
   The tasks that did not pass, which a person runs again to see them.
   */
  readonly failedTasks: readonly string[];
  /**
   The command lines of the runs for another system that did not pass.
   */
  readonly failedCommands: readonly string[];
  /**
   How many findings its targets printed.
   */
  readonly findingCount: number;
  /**
   The first findings, each as its message and where it is.
   */
  readonly findings: readonly string[];
  /**
   How long it took, in milliseconds.
   */
  readonly milliseconds: number;
};

/**
 Fetches one crate's locked dependencies and answers Cargo's exit status.
 */
export type CrateFetcher = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly write?: (text: string,) => void;
},) => Promise<number>;

/**
 Runs one task through Pants.
 */
export type CrateTaskRunner = (request: {
  readonly task: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},) => Promise<PackageTestRun>;

/**
 Reads one crate's `BUILD` file, or an empty string when it has none.
 */
export type CrateBuildReader = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<string>;

//endregion What a run answers


//region Linting the crates of one shard

/**
 Fetches one crate's locked dependencies, so its targets, some of which run offline, find them.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param write - where Cargo's output goes

 @returns Cargo's exit status

 @example
 ```ts
 await fetchCrate({ folder: 'package/a/b', cwd: process.cwd() });
 ```
 */
async function fetchCrate({
  folder,
  cwd,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly write?: (text: string,) => void;
},): Promise<number> {
  /**
   What Cargo left, kept for this crate's group rather than printed among another crate's lines.
   */
  const { status, } = await fetchLockedPackage({
    folder,
    cwd,
    run: async function runFetch(request,): Promise<{
      readonly status: number;
      readonly stdout: string;
      readonly stderr: string;
    }> {
      /**
       What Cargo printed, captured so it goes where every line of this crate goes.
       */
      const result = await runProgram({
        ...request,
        captureStdout: true,
        captureStderr: true,
      },);
      if (write === undefined) {
        process.stdout
          .write(result.stdout,);
        process.stderr
          .write(result.stderr,);
      }
      else {
        write(result.stdout,);
        write(result.stderr,);
      }
      return {
        status: result.status,
        stdout: result.stdout,
        stderr: result.stderr,
      };
    },
  },);
  return status;
}

/**
 What every crate of one shard is linted with.
 */
type ShardTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads a crate's `BUILD` file.
   */
  readonly buildTextOf: CrateBuildReader;
  /**
   Fetches a crate's dependencies.
   */
  readonly fetch: CrateFetcher;
  /**
   Runs one task.
   */
  readonly runTask: CrateTaskRunner;
  /**
   Reads what a crate needs for its code that Linux does not compile.
   */
  readonly otherSystemLints: CrateOtherSystemReader;
  /**
   Runs cargo in a crate.
   */
  readonly runCargo: CrateCargoRunner;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
  /**
   What a crate needs before its targets, by folder.
   */
  readonly prerequisites: Readonly<Record<string, RustJobPrerequisite>>;
};

/**
 Fetches, checks the formatting of and lints one crate.

 @param folder - the crate

 @param tools - what the shard lints with

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOf({ folder: 'package/a/b', tools });
 ```
 */
async function outcomeOf({
  folder,
  tools,
}: {
  readonly folder: string;
  readonly tools: ShardTools;
},): Promise<Omit<CrateLintOutcome, 'milliseconds'>> {
  /**
   The targets the crate declares.
   */
  const targets = crateLintTargetsOf({
    folder,
    buildText: await tools.buildTextOf({
      folder,
      cwd: tools.cwd,
    },),
  },);
  /**
   Why the crate is red so far.
   */
  const problems: string[] = [];
  /**
   The findings its targets printed.
   */
  const findings: string[] = [];
  /**
   The tasks that did not pass.
   */
  const failedTasks: string[] = [];
  if (targets.clippyTasks
    .length
    === 0) {
    problems.push('declares no lint.clippy target and no lint.types target that runs Clippy, so nothing runs its Clippy',);
  }
  /**
   Cargo's status for the fetch.
   */
  const fetched = await tools.fetch({
    folder,
    cwd: tools.cwd,
  },);
  if (fetched !== 0) {
    problems.push(`cargo fetch --locked ended with exit status ${String(fetched,)}, so no target could run`,);
    return {
      folder,
      verdict: 'failed',
      problems,
      failedTasks,
      failedCommands: [],
      findingCount: 0,
      findings: [],
    };
  }
  /**
   What the crate needs before its own targets.
   */
  const needed = tools.prerequisites[folder];
  /**
   The tasks to run: what the crate needs first, then the quick format check, then Clippy.
   */
  const tasks = [
    ...(needed?.tasks ?? []),
    ...(targets.formatTask === '' ? [] : [targets.formatTask,]),
    ...targets.clippyTasks,
  ];
  /* oxlint-disable eslint/no-await-in-loop -- the targets of a crate share its build folder, so they run in order. */
  for (const task of tasks) {
    tools.print(`Running ${task}`,);
    /**
     What the task left.
     */
    const run = await tools.runTask({
      task,
      cwd: tools.cwd,
      ...(needed === undefined ? {} : { limitMilliseconds: needed.limitMilliseconds, }),
    },);
    /**
     Why the task is red, or nothing.
     */
    const problem = problemOfRun({ run, },);
    if (problem === '') continue;
    problems.push(`${task} ${problem}`,);
    failedTasks.push(task,);
    findings.push(...findingsOfOutput({ output: run.output, },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   What the runs for the crate's code that Linux does not compile left.
   */
  const other = await runOtherSystemLints({
    folder,
    cwd: tools.cwd,
    lints: await tools.otherSystemLints({
      folder,
      cwd: tools.cwd,
      targets,
    },),
    runCargo: tools.runCargo,
    print: tools.print,
    ...(needed === undefined ? {} : { limitMilliseconds: needed.limitMilliseconds, }),
  },);
  problems.push(...other.problems,);
  findings.push(...other.findings,);
  return {
    folder,
    verdict: problems.length === 0 ? 'passed' : 'failed',
    problems,
    failedTasks,
    failedCommands: other.failedCommands,
    findingCount: findings.length,
    findings: findings.slice(
      0,
      REPEATED_FINDING_LIMIT,
    ),
  };
}

/**
 Runs one task through Pants under the package tests check's bound on time and on the length of a printed line.

 @param task - the task reference

 @param cwd - the checkout root

 @param limitMilliseconds - how long the task may run

 @param write - where the task's output goes

 @returns the task's status and output

 @example
 ```ts
 await runPantsTask({ task: '//package/fs-id/cli:lint:types', cwd: process.cwd() });
 ```
 */
async function runPantsTask({
  task,
  cwd,
  limitMilliseconds,
  write,
}: {
  readonly task: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
    ...(write === undefined ? {} : { write, }),
  },);
}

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
  const progress = setInterval(function nameRunningCrates(): void {
    if (running.size === 0) return;
    print(`crates still running: ${[...running,].map(function named([folder, { startedAt, },],): string {
      return `${folder} (${String(Math.round((now() - startedAt) / MILLISECONDS_PER_SECOND,),)} s)`;
    },)
      .join(', ',)}`,);
  }, progressIntervalMilliseconds,);
  /**
   The outcome of one crate that has not started because the deadline passed.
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
  try {
    return await runInBoundedPool({
      items: folders,
      atOnce,
      run: async function lintOneCrate(folder: string, at: number,): Promise<CrateLintOutcome> {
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
         */
        async function runBuffered(): Promise<Omit<CrateLintOutcome, 'milliseconds'>> {
          try {
            return await outcomeOf({
              folder,
              tools: crateTools,
            },);
          }
          finally {
            running.delete(folder,);
            flushGroup();
          }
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
  finally {
    clearInterval(progress,);
  }
}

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

//endregion Linting the crates of one shard
