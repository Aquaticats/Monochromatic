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
  CRATE_PROGRESS_INTERVAL_MILLISECONDS,
  CRATE_TIME_RAN_OUT_REASON,
  runCratesInBoundedPool,
} from './ci-push-checks-rust-crates-at-once.ts';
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
import { readReleasedMacReachOfCheckout, } from './rust-released-mac-checkout.ts';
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
import * as measuredTime from './ci-push-checks-measured-time.ts';
import * as rustTimes from './ci-push-checks-rust-lint-times.data.ts';
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';

export type {
  CrateBuildReader,
  CrateFetcher,
  CrateLintOutcome,
  CrateTaskRunner,
} from './ci-push-checks-rust-lint-one-crate.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region The pool's seams

/**
 The title of one crate's buffered output group.

 @param folder - the crate folder

 @param at - its place among the shard's crates, from zero

 @param count - how many crates the shard has

 @returns the group title

 @example
 ```ts
 lintCrateGroupTitleOf({ folder: 'package/a/core', at: 0, count: 1 });
 // 'package/a/core: Clippy and rustfmt (1 of 1)'
 ```
 */
function lintCrateGroupTitleOf({
  folder,
  at,
  count,
}: {
  readonly folder: string;
  readonly at: number;
  readonly count: number;
},): string {
  return `${folder}: Clippy and rustfmt (${String(at + 1,)} of ${String(count,)})`;
}

/**
 What a crate the shard had no time left to start leaves.

 @param folder - the crate folder

 @returns its outcome without a time

 @example
 ```ts
 lintCrateNotLookedAtOf({ folder: 'package/a/core' });
 ```
 */
function lintCrateNotLookedAtOf({ folder, }: { readonly folder: string; },): Omit<CrateLintOutcome, 'milliseconds'> {
  return {
    folder,
    verdict: 'not-looked-at',
    problems: [`was not looked at: ${CRATE_TIME_RAN_OUT_REASON}`,],
    failedTasks: [],
    failedCommands: [],
    findingCount: 0,
    findings: [],
  };
}

/**
 The GitHub measured time of one crate, or the default for a crate no run measured.

 @param folder - the crate folder

 @returns the time in milliseconds

 @example
 ```ts
 lintListedMillisecondsOf('package/a/core');
 ```
 */
function lintListedMillisecondsOf(folder: string,): number {
  return rustTimes.RUST_LINT_MILLISECONDS[folder] ?? rustTimes.DEFAULT_RUST_LINT_MILLISECONDS;
}

//endregion The pool's seams

//region Linting the crates of one shard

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

 @param runnerName - the runner the crates run on, from the environment when left out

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
  runnerName = process.env
    .RUNNER_NAME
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
  readonly runnerName?: string;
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
    macReach: await readReleasedMacReachOfCheckout({ cwd, },),
    runCargo,
    prerequisites,
    job,
    namespaceMachine: runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,),
    print,
  };
  return await runCratesInBoundedPool<Omit<CrateLintOutcome, 'milliseconds'>>({
    folders,
    deadline,
    now,
    processors,
    totalMemoryBytes,
    progressIntervalMilliseconds,
    groupTitleOf: lintCrateGroupTitleOf,
    notLookedAtOf: lintCrateNotLookedAtOf,
    runCrate: async function lintOneCrate({
      folder,
      write,
      print: bufferLine,
    },) {
      /**
       This crate's tools: the shard's, with every line and stream going into this crate's buffer.
       */
      const crateTools: ShardTools = {
        ...tools,
        print: bufferLine,
        fetch: async function fetched(request,) {
          return await tools.fetch({
            ...request,
            write,
          },);
        },
        runTask: async function ranTask(request,) {
          return await tools.runTask({
            ...request,
            write,
          },);
        },
        runCargo: async function ranCargo(request,) {
          return await tools.runCargo({
            ...request,
            write,
          },);
        },
      };
      return await outcomeOf({
        folder,
        tools: crateTools,
      },);
    },
    measuredTimeOf: {
      list: measuredTime.MEASURED_TIME_LISTS
        .rustLint,
      listedMillisecondsOf: lintListedMillisecondsOf,
    },
    afterOutcomeOf: function announce({
      folder,
      outcome,
    },) {
      if (outcome.verdict !== 'passed') {
        printError(`::error::${folder} failed the Rust lint: ${outcome.problems
          .join('; ',)}${outcome.findingCount === 0 ? '' : ` (${String(outcome.findingCount,)} finding(s))`}`,);
      }
    },
    print,
    printError,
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
