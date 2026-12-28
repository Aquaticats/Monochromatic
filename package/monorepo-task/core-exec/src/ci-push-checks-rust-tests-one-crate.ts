/**
 What one crate of the Rust tests check reads and does: its locked dependencies, the steps before its tests, and the
 target's own run, judged into an outcome.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { fetchPackage, } from './cargo-fetch-locked-package.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-run.ts';
import {
  dependenciesSubjectOf,
  limitOf,
  otherCrateFetchesNeededBy,
  prerequisiteTasksOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
import type { NeededStepRunner, } from './ci-push-checks-needed-steps-met-once.ts';
import {
  stepsNeededBy,
  type NeededStep,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import {
  redReasonOf,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import type { RustJobPrerequisite, } from './ci-push-checks-rust-job-prerequisites.data.ts';
import {
  CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST,
  crateFailingLinesOf,
  crateRedReasonOf,
  pantsLostADigestBeforeProgramBegan,
} from './ci-push-checks-rust-tests-task.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import type { ProgramResult, } from './github-actions-step-support-program.ts';
import { runProgram, } from './github-actions-step-support.ts';

//region What a run reads and does

/**
 What became of one crate of a shard: a package's outcome without the tasks that run it again, which the step that
 publishes them reads from the crate's `BUILD` file.
 */
export type CrateTestOutcome = Omit<PackageTestOutcome, 'redTasks'>;

/**
 Fetches one crate's dependencies, locked to its manifest unless told otherwise.
 */
export type CrateFetcher = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly locked?: boolean;
  readonly write?: (text: string,) => void;
},) => Promise<ProgramResult>;

/**
 Runs one crate's test task.
 */
export type CrateTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},) => Promise<PackageTestRun>;

/**
 Fetches one crate's dependencies, printing what cargo prints into the crate's group when a writer is given.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param locked - whether Cargo refuses to change the manifest's `Cargo.lock`

 @param write - where cargo's output goes, or the step's streams when left out

 @returns cargo's status and output

 @example
 ```ts
 await fetchCrate({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function fetchCrate({
  folder,
  cwd,
  locked = true,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly locked?: boolean;
  readonly write?: (text: string,) => void;
},): Promise<ProgramResult> {
  return await fetchPackage({
    folder,
    cwd,
    locked,
    run: async function runFetch(request,) {
      /**
       What Cargo printed, captured so it goes into this crate's group and not another's.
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
}

//endregion What a run reads and does

//region Testing the crates of one shard

/**
 The first step one crate needs before its tests that failed, or nothing when each of them ended well.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param needs - the needs data

 @param prerequisite - the tasks and time limit a job gives this crate beyond every crate's, when it needs them

 @param namespaceMachine - whether a Namespace machine runs the task, which keeps the usual task limit

 @param runNeeded - meets one step, once a run however many crates need it

 @returns why the tests cannot run, and what the step printed, or nothing

 @example
 ```ts
 await failedStepOf({ folder: 'package/file-enforcer/cli', cwd: process.cwd(), needs, prerequisite: NOTHING_FOUND, runNeeded });
 ```
 */
async function failedStepOf({
  folder,
  cwd,
  needs,
  prerequisite,
  namespaceMachine,
  runNeeded,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly needs: readonly PackageRunnerNeed[];
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly namespaceMachine: boolean;
  readonly runNeeded: NeededStepRunner;
},): Promise<Absence<{
  readonly reason: string;
  readonly output: string;
}>> {
  /**
   The tasks the crate's prerequisite names, none for a crate without one or one whose tests run on the runner.
   */
  const prerequisiteTasks = prerequisiteTasksOf({
    prerequisite,
    job: process.env
      .GITHUB_JOB
      ?? '',
  },);
  /**
   The tasks that build what the crate's own targets need, then what its tests need beyond that.
   */
  const steps: readonly NeededStep[] = [
    ...prerequisiteTasks.map(function stepOfTask(target: string,): NeededStep {
      return {
        kind: 'task',
        target,
      };
    },),
    ...stepsNeededBy({
      folder,
      needs,
    },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- a task may build what the next one uses, so they run in order. */
  for (const step of steps) {
    /**
     What the step left.
     */
    const run = await runNeeded({
      step,
      cwd,
      ...limitOf({
        prerequisite,
        namespaceMachine,
      },),
    },);
    /**
     Why it is red, or an empty string.
     */
    const reason = redReasonOf({ run, },);
    if (reason !== '') return present({
      reason: `${step.target}, which its tests need, failed: ${reason}`,
      output: run.output,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return NOTHING_FOUND;
}

/**
 Fetches the dependencies one crate's tests read: its own locked ones, and those of every other crate or fixture manifest
 its needs name.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches one crate's dependencies

 @param needs - the needs data

 @returns why the tests cannot run, when a fetch failed

 @example
 ```ts
 await failedFetchOf({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, needs: [] });
 ```
 */
async function failedFetchOf({
  folder,
  cwd,
  fetch,
  needs,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly needs: readonly PackageRunnerNeed[];
},): Promise<Absence<string>> {
  /**
   Every crate to fetch, the crate's own locked dependencies first.
   */
  const fetches = [
    {
      folder,
      locked: true,
    },
    ...otherCrateFetchesNeededBy({
      folder,
      needs,
    },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- cargo holds one lock on its registry, so fetches go one after another. */
  for (const wanted of fetches) {
    /**
     What fetching the dependencies left.
     */
    const fetched = await fetch({
      folder: wanted.folder,
      cwd,
      locked: wanted.locked,
    },);
    if (fetched.status !== 0) {
      /**
       Whose dependencies they are, as the reason says it.
       */
      const whose = dependenciesSubjectOf({
        fetch: wanted,
        own: folder,
      },);
      return present(`${whose} could not be fetched: cargo ended with exit status ${String(fetched.status,)}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return NOTHING_FOUND;
}

/**
 What one crate's fetch and tests left.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches the crate's dependencies

 @param needs - the needs data

 @param prerequisite - the tasks and time limit a job gives this crate beyond every crate's, when it needs them

 @param namespaceMachine - whether a Namespace machine runs the task, which keeps the usual task limit

 @param runNeeded - meets one step the crate's tests need

 @param runTest - runs its test task

 @param write - where the crate's output goes

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOfCrate({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, needs: [], prerequisite: NOTHING_FOUND, runNeeded: runNeededStep, runTest: runCrateTest, write: () => {} });
 ```
 */
export async function outcomeOfCrate({
  folder,
  cwd,
  fetch,
  needs,
  prerequisite,
  namespaceMachine = false,
  runNeeded,
  runTest,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly needs: readonly PackageRunnerNeed[];
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly namespaceMachine?: boolean;
  readonly runNeeded: NeededStepRunner;
  readonly runTest: CrateTestRunner;
  readonly write: (text: string,) => void;
},): Promise<Omit<CrateTestOutcome, 'milliseconds'>> {
  /**
   Why the dependencies the tests read are not all there, when a fetch failed.
   */
  const unfetched = await failedFetchOf({
    folder,
    cwd,
    fetch: async function fetchWithOutput(request,) {
      return await fetch({
        ...request,
        write,
      },);
    },
    needs,
  },);
  if (unfetched.present) return {
    folder,
    verdict: 'failed',
    reason: unfetched.value,
    failingLines: [],
  };
  /**
   The step before the tests that failed, when one did.
   */
  const before = await failedStepOf({
    folder,
    cwd,
    needs,
    prerequisite,
    namespaceMachine,
    runNeeded,
  },);
  if (before.present) return {
    folder,
    verdict: 'failed',
    reason: before.value
      .reason,
    failingLines: crateFailingLinesOf({ output: before.value
      .output, },),
  };
  /**
   The request that starts this crate's test task.
   */
  const request = {
    folder,
    cwd,
    ...limitOf({
      prerequisite,
      namespaceMachine,
    },),
    write,
  } as const;
  /**
   What the first try left.
   */
  const firstRun = await runTest(request,);
  /**
   Why the first try is red, or nothing.
   */
  const firstReason = crateRedReasonOf({ run: firstRun, },);
  /*
   Workaround for Pants 2.34.0: a file changed while Pants stores it leaves a digest absent from the local store,
   so a task started before the crate's own program begins ends with "Could not identify a process to backtrack to
   for: Missing digest". Start the task once more, only for that answer and only while the program has not begun.
   Remove this second start when the locked Pants release stops returning a digest it did not store, and a file
   rewritten during a task no longer answers PANTS_LOST_DIGEST_ANSWER.
   doc/troubleshooting/pants-loses-a-digest-when-a-file-changes-while-a-task-starts.md
   */
  /**
   Whether this crate's task is started once more for Pants's lost-digest answer before the program began.
   */
  const startsAgain = (firstReason !== '')
    && pantsLostADigestBeforeProgramBegan({ run: firstRun, },);
  if (startsAgain) write(`${CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST}\n`,);
  /**
   What the test task left, after its one more start when it was given.
   */
  const run = startsAgain ? await runTest(request,) : firstRun;
  /**
   Why the run is red, or nothing.
   */
  const reason = startsAgain ? crateRedReasonOf({ run, },) : firstReason;
  return {
    folder,
    verdict: reason === '' ? 'passed' : 'failed',
    reason,
    failingLines: reason === '' ? [] : crateFailingLinesOf({ output: run.output, },),
    ...(run.stoppedAfterMilliseconds === undefined ? {} : { stoppedAfterMilliseconds: run.stoppedAfterMilliseconds, }),
  };
}
