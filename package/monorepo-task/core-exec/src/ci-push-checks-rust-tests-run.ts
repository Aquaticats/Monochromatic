/**
 The Rust tests check of `.github/workflows/push-checks.yml`: each crate of a shard is fetched and tested once, up to the
 machine's share of crates beside each other with each crate's output printed as one group when it is done.

 A crate that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push tests it again even when it changed nothing. A crate the run had no time left to start is carried
 the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import {
  prerequisiteOf,
  runsAloneOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
import {
  neededStepsMetOnce,
  type NeededStepRunner,
} from './ci-push-checks-needed-steps-met-once.ts';
import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';
import { runNeededStep, } from './ci-push-checks-package-tests-task.ts';
import {
  RUST_JOB_PREREQUISITES,
  type RustJobPrerequisite,
} from './ci-push-checks-rust-job-prerequisites.data.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import { runCrateTestWithBtrfsControls, } from './ci-push-checks-rust-tests-btrfs.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import * as rustTimes from './ci-push-checks-rust-tests-times.data.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';
import {
  cratesAtOnceOf,
  runCratesInBoundedPool,
} from './ci-push-checks-rust-crates-at-once.ts';
import {
  JOB_CGROUP_DIRECTORY,
  jobMemorySnapshotOf,
  MACHINE_OOM_COUNTER_PATH,
  memoryLineOfRedCrate,
} from './ci-push-checks-job-memory.ts';
import {
  fetchCrate,
  outcomeOfCrate,
  type CrateFetcher,
  type CrateTestOutcome,
  type CrateTestRunner,
} from './ci-push-checks-rust-tests-one-crate.ts';

export {
  fetchCrate,
  type CrateFetcher,
  type CrateTestOutcome,
  type CrateTestRunner,
} from './ci-push-checks-rust-tests-one-crate.ts';

//region The pool's seams

/**
 The title of one crate's buffered output group.

 @param folder - the crate folder

 @param at - its place among the shard's crates, from zero

 @param count - how many crates the shard has

 @returns the group title

 @example
 ```ts
 testCrateGroupTitleOf({ folder: 'package/a/core-rust', at: 0, count: 1 });
 // 'package/a/core-rust: test (1 of 1)'
 ```
 */
function testCrateGroupTitleOf({
  folder,
  at,
  count,
}: {
  readonly folder: string;
  readonly at: number;
  readonly count: number;
},): string {
  return `${folder}: test (${String(at + 1,)} of ${String(count,)})`;
}

/**
 What a crate the shard had no time left to start leaves.

 @param folder - the crate folder

 @param reason - why it did not start

 @returns its outcome without a time

 @example
 ```ts
 notLookedAtCrateTestOf({ folder: 'package/a/core-rust', reason: 'the shard\'s time ran out before it started' });
 ```
 */
function notLookedAtCrateTestOf({
  folder,
  reason,
}: {
  readonly folder: string;
  readonly reason: string;
},): Omit<CrateTestOutcome, 'milliseconds'> {
  return {
    folder,
    verdict: 'not-looked-at',
    reason,
    failingLines: [],
  };
}

/**
 The GitHub measured time of one crate, or the default for a crate no run measured.

 @param folder - the crate folder

 @returns the time in milliseconds

 @example
 ```ts
 listedTestTimeOf('package/a/core-rust');
 ```
 */
function listedTestTimeOf(folder: string,): number {
  return rustTimes.CRATE_TEST_MILLISECONDS[folder] ?? rustTimes.DEFAULT_CRATE_TEST_MILLISECONDS;
}

/**
 The order the crates start in on a machine that tests several at once: the longest first, so that none of them runs on
 alone at the end, and after them those that run while no other crate runs, so that no crate waits behind one.

 @param folders - the shard's crate folders

 @param needs - the needs data

 @returns the same folders in that order; two crates of one listed time keep theirs

 @example
 ```ts
 startOrderOf({ folders: ['package/nested-wayland-session/cli', 'package/ide/app'], needs: CRATE_TEST_RUNNER_NEEDS });
 // ['package/ide/app', 'package/nested-wayland-session/cli']
 ```
 */
export function startOrderOf({
  folders,
  needs,
}: {
  readonly folders: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): readonly string[] {
  /**
   The folders that share the machine, and those that run alone.
   */
  const {
    alone = [],
    shared = [],
  } = Object.groupBy(
    folders,
    function kindOf(folder: string,): 'alone' | 'shared' {
      return runsAloneOf({
        folder,
        needs,
      },) ? 'alone' : 'shared';
    },
  );
  return [
    ...shared.toSorted(function byListedTime(
      left: string,
      right: string,
    ): number {
      return listedTestTimeOf(right,) - listedTestTimeOf(left,);
    },),
    ...alone,
  ];
}

//endregion The pool's seams

//region Testing the crates of one shard

/**
 Tests each crate of one shard, up to the machine's share beside each other.

 @param folders - the shard's crate folders, in the order they start on a machine that tests one after another

 @param cwd - the checkout root

 @param deadline - the moment after which no further crate starts, in milliseconds since the epoch

 @param now - reads the moment

 @param processors - whole processors the machine has, read from the machine at run time

 @param totalMemoryBytes - the machine's memory in bytes, read from the machine at run time

 @param controlGroupDirectory - directory holding the job's control-group memory files

 @param machineOomCounterPath - machine counters file used when the job control group is absent

 @param fetch - fetches one crate's dependencies

 @param needs - the needs data

 @param prerequisites - what some crates need before their targets, and their time limits

 @param runnerName - the runner the crates run on, from the environment when left out, which decides whether a
   GitHub-only task limit applies

 @param runNeeded - meets one step a crate's tests need

 @param runTest - runs one crate's test task

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate, in the order of `folders`

 @example
 ```ts
 await testCrates({ folders: ['package/jsonc-edit/core-rust'], cwd: process.cwd() });
 ```
 */
export async function testCrates({
  folders,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
  controlGroupDirectory = JOB_CGROUP_DIRECTORY,
  machineOomCounterPath = MACHINE_OOM_COUNTER_PATH,
  fetch = fetchCrate,
  needs = CRATE_TEST_RUNNER_NEEDS,
  prerequisites = RUST_JOB_PREREQUISITES,
  runnerName = process.env
    .RUNNER_NAME
    ?? '',
  runNeeded = runNeededStep,
  runTest = runCrateTestWithBtrfsControls,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
  readonly controlGroupDirectory?: string;
  readonly machineOomCounterPath?: string;
  readonly fetch?: CrateFetcher;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly prerequisites?: Readonly<Record<string, RustJobPrerequisite>>;
  readonly runnerName?: string;
  readonly runNeeded?: NeededStepRunner;
  readonly runTest?: CrateTestRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateTestOutcome[]> {
  /**
   Whether a Namespace machine runs these crates, which keeps the usual task limit.
   */
  const namespaceMachine = runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,);
  /**
   Meets a step two crates need once.
   */
  const runOnce = neededStepsMetOnce(runNeeded,);
  /**
   The order they start in.
   */
  const startOrder = cratesAtOnceOf({
    processors,
    totalMemoryBytes,
  },) === 1
    ? folders
    : startOrderOf({
      folders,
      needs,
    },);
  /**
   The memory counters before the first crate starts.
   */
  const memoryBefore = await jobMemorySnapshotOf({
    controlGroupDirectory,
    machineOomCounterPath,
  },);
  /**
   The memory line each red crate prints beside its own red line.
   */
  const memoryLineByFolder = new Map<string, string>();
  /**
   What became of each crate, in that order.
   */
  const outcomes = await runCratesInBoundedPool<Omit<CrateTestOutcome, 'milliseconds'>>({
    folders: startOrder,
    deadline,
    now,
    processors,
    totalMemoryBytes,
    groupTitleOf: testCrateGroupTitleOf,
    notLookedAtOf: notLookedAtCrateTestOf,
    runCrate: async function testOneCrate({
      folder,
      write,
    },) {
      /**
       What became of this crate.
       */
      const outcome = await outcomeOfCrate({
        folder,
        cwd,
        fetch,
        needs,
        prerequisite: prerequisiteOf({
          folder,
          prerequisites,
        },),
        namespaceMachine,
        runNeeded: runOnce,
        runTest,
        write,
      },);
      if (outcome.verdict === 'failed') {
        /**
         The memory counters after this red crate ended.
         */
        const memoryAfter = await jobMemorySnapshotOf({
          controlGroupDirectory,
          machineOomCounterPath,
        },);
        memoryLineByFolder.set(
          folder,
          memoryLineOfRedCrate({
            folder,
            before: memoryBefore,
            after: memoryAfter,
            totalMemoryBytes,
          },),
        );
      }
      return outcome;
    },
    measuredTimeOf: {
      list: measuredTime.MEASURED_TIME_LISTS
        .rustTests,
      listedMillisecondsOf: listedTestTimeOf,
    },
    aloneOf: function runsAlone(folder,) {
      return runsAloneOf({
        folder,
        needs,
      },);
    },
    afterOutcomeOf: function announce({
      folder,
      outcome,
      milliseconds,
    },) {
      if (outcome.verdict === 'passed') print(`Passed ${folder} in ${measuredTime.secondsTextOf(milliseconds,)}`,);
      else {
        printError(`::error::${folder} is red: ${outcome.reason} (after ${measuredTime.secondsTextOf(milliseconds,)})`,);
        /**
         The memory line read after this red crate, when there is one.
         */
        const memoryLine = memoryLineByFolder.get(folder,);
        if (memoryLine !== undefined) printError(memoryLine,);
      }
    },
    print,
    printError,
  },);
  return outcomes.toSorted(function asGiven(
    left: CrateTestOutcome,
    right: CrateTestOutcome,
  ): number {
    return folders.indexOf(left.folder,) - folders.indexOf(right.folder,);
  },);
}

//endregion Testing the crates of one shard
