/**
 The Rust lint check of `.github/workflows/push-checks.yml`: each crate of a shard has its locked dependencies fetched,
 then its rustfmt check and its Clippy targets run once, each through Pants.

 A crate with a finding, a target that does not run or no Clippy target at all is red: it is named in an error
 annotation and in the run's last lines, and carried in the state token the record step takes, so the next push lints it
 again even when it changed nothing. A crate the run had no time left to start is carried the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  PANTS_RAN_NOTHING,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { crateLintTargetsOf, } from './ci-push-checks-rust-lint-job-targets.ts';
import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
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
 How many characters of one finding's line the run's last lines repeat.
 */
const FINDING_LINE_LENGTH = 300;

/**
 How many lines after a diagnostic's own line may hold its location.
 */
const LOCATION_DISTANCE = 3;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The starts of the lines that only sum up the diagnostics before them.
 */
const SUMMARY_LINE_STARTS: readonly string[] = [
  'error: could not compile',
  'error: aborting',
  'warning: build failed',
];

/**
 The starts of the lines that open a diagnostic.
 */
const DIAGNOSTIC_LINE_STARTS: readonly string[] = [
  'error: ',
  'error[',
  'warning: ',
  'warning[',
];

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
},) => Promise<PackageTestRun>;

/**
 Reads one crate's `BUILD` file, or an empty string when it has none.
 */
export type CrateBuildReader = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<string>;

//endregion What a run answers

//region Reading what a task printed

/**
 Whether one line opens a diagnostic of rustc or Clippy.

 @param line - one line

 @returns whether it is a diagnostic's first line and not a summary of others

 @example
 ```ts
 isDiagnosticLine('error: unused variable: `x`'); // true
 ```
 */
function isDiagnosticLine(line: string,): boolean {
  /**
   Whether the line starts with one text.

   @param start - the text

   @returns whether the line starts so

   @example
   ```ts
   isStartOfLine('error: ');
   ```
   */
  function isStartOfLine(start: string,): boolean {
    return line.startsWith(start,);
  }
  if (SUMMARY_LINE_STARTS.some(isStartOfLine,)) return false;
  return DIAGNOSTIC_LINE_STARTS.some(isStartOfLine,);
}

/**
 Whether one line names where a diagnostic is.

 @param line - one line

 @returns whether it is a location line

 @example
 ```ts
 namesLocation('  --> src/lib.rs:3:5'); // true
 ```
 */
function namesLocation(line: string,): boolean {
  /**
   The line without its indent.
   */
  const text = line.trimStart();
  return text.startsWith('--> ',);
}

/**
 The findings one task printed: each rustfmt difference, and each rustc or Clippy diagnostic that names its place, each
 once. A failing Pants task prints its program's output twice, and Clippy repeats a finding for a test build.

 @param output - everything the task printed

 @returns each finding as its message and where it is

 @example
 ```ts
 findingsOfOutput({ output: 'Diff in /a/src/lib.rs:3:\n' }); // ['Diff in /a/src/lib.rs:3:']
 ```
 */
export function findingsOfOutput({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The output's lines.
   */
  const lines = output.split('\n',);
  /**
   The findings found so far, each once, in the order they first appear.
   */
  const findings = new Set<string>();
  for (const [at, line,] of lines.entries()) {
    if (line.startsWith('Diff in ',)) {
      findings.add(line.slice(
        0,
        FINDING_LINE_LENGTH,
      ),);
      continue;
    }
    if (!isDiagnosticLine(line,)) continue;
    /**
     The lines right after the diagnostic's own.
     */
    const following = lines.slice(
      at + 1,
      at + 1
        + LOCATION_DISTANCE,
    );
    /**
     The one naming the place.
     */
    const location = following.find(namesLocation,);
    if (location === undefined) continue;
    findings.add(`${line.slice(
      0,
      FINDING_LINE_LENGTH,
    )} ${location.trim()}`,);
  }
  return [...findings,];
}

/**
 Why one task run is red, or an empty string when it passed: it ended with a status of its own, or Pants ran no target.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 problemOfRun({ run: { status: 1, output: '' } }); // 'ended with exit status 1'
 ```
 */
export function problemOfRun({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `was stopped after ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} seconds`;
  }
  if (run.status !== 0) return `ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'ran no target';
  return '';
}

//endregion Reading what a task printed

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
 Whether a failed read found no file.

 @param error - what the read threw

 @returns whether the file is absent

 @example
 ```ts
 isMissingFile({ code: 'ENOENT' }); // true
 ```
 */
function isMissingFile(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 One crate's `BUILD` file, or an empty string when the folder holds none.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the file's text

 @example
 ```ts
 await crateBuildText({ folder: 'package/a/b', cwd: process.cwd() });
 ```
 */
export async function crateBuildText({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<string> {
  try {
    return await readFile(
      join(
        cwd,
        folder,
        'BUILD',
      ),
      'utf8',
    );
  }
  catch (error) {
    // A crate with no BUILD file declares no target, which the run reports as its problem.
    if (isMissingFile(error,)) return '';
    throw error;
  }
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
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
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
      findingCount: 0,
      findings: [],
    };
  }
  /**
   The tasks to run, the quick format check first.
   */
  const tasks = [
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
    },);
    /**
     Why the task is red, or nothing.
     */
    const problem = problemOfRun({ run, },);
    if (problem === '') continue;
    problems.push(`${task} ${problem}`,);
    findings.push(...findingsOfOutput({ output: run.output, },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    folder,
    verdict: problems.length === 0 ? 'passed' : 'failed',
    problems,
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
}: {
  readonly task: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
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
