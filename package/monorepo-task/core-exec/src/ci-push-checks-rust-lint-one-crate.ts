/**
 What one crate of the Rust lint job needs and what becomes of it: its locked dependencies fetched, its format check
 and its Clippy targets run through Pants in order, then its Clippy runs for the code Linux does not compile.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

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
import type { ReleasedMacReach, } from './rust-released-mac-programs.ts';
import {
  crateBuildText,
  crateLintTargetsOf,
} from './ci-push-checks-rust-lint-job-targets.ts';
import {
  extraLintManifestFoldersOf,
} from './ci-push-checks-lint-tasks-cargo-clippy-covers.ts';
import { targetsIn, } from './ci-push-checks-build-targets.ts';
import {
  runCrateCargo,
  runOtherSystemLints,
  type CrateCargoRunner,
} from './ci-push-checks-rust-lint-job-other-system-runs.ts';
import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
import type { RustJobPrerequisite, } from './ci-push-checks-rust-job-prerequisites.data.ts';
import {
  limitOf,
  prerequisiteOf,
  prerequisiteTasksOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
import { runProgram, } from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 How many of one crate's findings the run's last lines repeat.
 */
const REPEATED_FINDING_LIMIT = 3;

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
  /**
   The task limit that stopped one of its tasks, absent when every task ended by itself.
   */
  readonly stoppedAfterMilliseconds?: number;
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

//region Linting one crate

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
export async function fetchCrate({
  folder,
  cwd,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly write?: (text: string,) => void;
},): Promise<number> {
  /**
   What Cargo printed, kept for this crate's group rather than printed among another crate's lines.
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
export type ShardTools = {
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
   Each crate a released Mac program reaches, with its first program and way.
   */
  readonly macReach: ReleasedMacReach;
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
  /**
   The job this runs in, empty outside GitHub.
   */
  readonly job: string;
  /**
   Whether a Namespace machine runs the crate, which keeps the usual task limit.
   */
  readonly namespaceMachine?: boolean;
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
export async function outcomeOf({
  folder,
  tools,
}: {
  readonly folder: string;
  readonly tools: ShardTools;
},): Promise<Omit<CrateLintOutcome, 'milliseconds'>> {
  /**
   The crate's `BUILD` file text.
   */
  const buildText = await tools.buildTextOf({
    folder,
    cwd: tools.cwd,
  },);
  /**
   The targets the crate declares.
   */
  const targets = crateLintTargetsOf({
    folder,
    buildText,
  },);
  /**
   The extra manifest folders its non-Clippy lint tasks read, whose locks must be fetched first.
   */
  const extraManifests = extraLintManifestFoldersOf({
    folder,
    targets: targetsIn(buildText,),
    taskReferences: targets.extraLintTasks,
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
  /* oxlint-disable eslint/no-await-in-loop -- each extra manifest is fetched in order before its task runs. */
  for (const extraFolder of extraManifests) {
    /**
     Cargo's status for the extra manifest's fetch.
     */
    const extraFetched = await tools.fetch({
      folder: extraFolder,
      cwd: tools.cwd,
    },);
    if (extraFetched !== 0) {
      problems.push(`cargo fetch --locked for ${extraFolder} ended with exit status ${String(extraFetched,)}, so no target could run`,);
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
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   What the crate needs before its own targets.
   */
  const prerequisite = prerequisiteOf({
    folder,
    prerequisites: tools.prerequisites,
  },);
  /**
   The time limit this crate's tasks take, or nothing for the usual one.
   */
  const prerequisiteLimit = limitOf({
    prerequisite,
    namespaceMachine: tools.namespaceMachine === true,
  },);
  /**
   The tasks to run: what the crate needs first, then the quick format check, then Clippy.
   */
  const tasks = [
    ...prerequisiteTasksOf({
      prerequisite,
      job: tools.job,
    },),
    ...(targets.formatTask === '' ? [] : [targets.formatTask,]),
    ...targets.clippyTasks,
    ...targets.extraLintTasks,
  ];
  /**
   The task limits that stopped this crate's tasks, in order.
   */
  const stoppedLimits: number[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the targets of a crate share its build folder, so they run in order. */
  for (const task of tasks) {
    tools.print(`Running ${task}`,);
    /**
     What the task left.
     */
    const run = await tools.runTask({
      task,
      cwd: tools.cwd,
      ...prerequisiteLimit,
    },);
    /**
     Why the task is red, or nothing.
     */
    const problem = problemOfRun({ run, },);
    /**
     The task limit that stopped this task, or nothing.
     */
    const { stoppedAfterMilliseconds, } = run;
    if (stoppedAfterMilliseconds !== undefined) stoppedLimits.push(stoppedAfterMilliseconds,);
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
      macReach: tools.macReach,
    },),
    runCargo: tools.runCargo,
    print: tools.print,
    ...prerequisiteLimit,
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
    ...(stoppedLimits.length === 0 ? {} : { stoppedAfterMilliseconds: stoppedLimits[0] ?? 0, }),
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
export async function runPantsTask({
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

//endregion Linting one crate
