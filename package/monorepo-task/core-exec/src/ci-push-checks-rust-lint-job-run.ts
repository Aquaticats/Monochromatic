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

import { join, } from 'node:path';

import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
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
  DEFAULT_RUST_LINT_MILLISECONDS,
  RUST_LINT_MILLISECONDS,
} from './ci-push-checks-rust-lint-times.data.ts';
import { farLongerThanListedWarning, } from './ci-push-checks-measured-time-warning.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 How many of one crate's findings the run's last lines repeat.
 */
const REPEATED_FINDING_LIMIT = 3;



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
},) => Promise<number>;

/**
 Runs one task through Pants.
 */
export type CrateTaskRunner = (request: {
  readonly task: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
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

 @returns Cargo's exit status

 @example
 ```ts
 await fetchCrate({ folder: 'package/a/b', cwd: process.cwd() });
 ```
 */
async function fetchCrate({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<number> {
  /**
   What Cargo left, printed as it arrived.
   */
  const { status, } = await fetchLockedPackage({
    folder,
    cwd,
    run: runProgram,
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
}: {
  readonly task: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
  },);
}

/**
 Lints each crate of one shard, one after another.

 @param folders - the shard's crate folders, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further crate starts, in milliseconds since the epoch

 @param now - reads the moment

 @param buildTextOf - reads a crate's `BUILD` file

 @param fetch - fetches a crate's dependencies

 @param runTask - runs one task through Pants

 @param otherSystemLints - reads what a crate needs for its code that Linux does not compile

 @param runCargo - runs cargo in a crate

 @param prerequisites - what a crate needs before its targets

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate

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
   What became of each crate.
   */
  const outcomes: CrateLintOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the crates share the runner's Cargo home and Pants, so they are linted one after another. */
  for (const [at, folder,] of folders.entries()) {
    if (now() >= deadline) {
      /**
       Why a crate the leg had no time left for is red.
       */
      const reason = 'was not looked at: the shard\'s time ran out before it started';
      printError(`::error::${folder} ${reason}`,);
      outcomes.push({
        folder,
        verdict: 'not-looked-at',
        problems: [reason,],
        failedTasks: [],
        failedCommands: [],
        findingCount: 0,
        findings: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this crate started.
     */
    const startedAt = now();
    print(`::group::${folder}: Clippy and rustfmt (${String(at + 1,)} of ${String(folders.length,)})`,);
    /**
     What became of the crate.
     */
    const outcome = await outcomeOf({
      folder,
      tools,
    },);
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     The warning when the crate took far longer than its list said.
     */
    const warning = farLongerThanListedWarning({
      item: folder,
      listedMilliseconds: RUST_LINT_MILLISECONDS[folder] ?? DEFAULT_RUST_LINT_MILLISECONDS,
      measuredMilliseconds: milliseconds,
    },);
    if (warning !== '') printError(warning,);
    outcomes.push({
      ...outcome,
      milliseconds,
    },);
    if (outcome.verdict !== 'passed') {
      printError(`::error::${folder} failed the Rust lint: ${outcome.problems
        .join('; ',)}${outcome.findingCount === 0 ? '' : ` (${String(outcome.findingCount,)} finding(s))`}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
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
