/**
 The step of the guard inspections check of `.github/workflows/push-checks.yml`: the cases the check chooser selected,
 this matrix leg's part of them run.

 The work: prepare the source navigator's image, runtime and notice files, run each script's selected cases in one
 invocation, and read the verdict the script prints on each of them, naming each red case and why it is red.
 The record step carries the red cases by token.

 @example
 ```bash
 PACKAGES='//package/ide/app:inspect.theme-guards#theme-repaint' node package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-run.ts
 ```
 */

import {
  chmod,
  mkdir,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  parseGuardInspectionCaseToken,
} from './ci-push-checks-guard-inspections-load.ts';
import {
  guardCaseOutcomesOf,
  guardFailingLinesOf,
  guardInspectionsSummaryLinesOf,
  type GuardCaseOutcome,
} from './ci-push-checks-guard-inspections-summary.ts';
import { guardInspectionsShardTasksOf, } from './ci-push-checks-guard-inspections-shards.ts';
import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  parsePackageShard,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import {
  publishRedState,
} from './ci-push-checks-per-package-step.ts';
import {
  failWith,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 The tasks that build what every guard script reads before its first case: the image, its fetched crates, the language
 runtime and the crate licence list.
 */
export const GUARD_INSPECTION_SETUP_TASKS: readonly string[] = [
  '//package/ide/app:image',
  '//package/ide/app:fetch',
  '//package/ide/app:runtime',
  '//package/ide/app:notices',
];

/**
 How long one script may run before it is stopped. The largest, `inspect.source-guards`, needs about 90 minutes for a leg
 full of its cases: 635 seconds for its build and 13 for each run in run 52076219147, with two to three runs a case.
 Twice that long it no longer gets anywhere.
 */
const SCRIPT_LIMIT_MILLISECONDS = 10_800_000;

/**
 The mode of the private scratch folder every guard script requires.
 */
const PRIVATE_DIRECTORY_MODE = 0o700;

//endregion Constants

//region What a leg runs

/**
 Runs one Pants task, with the optional `only` case list of a guard script.
 */
export type GuardTaskRunner = (request: {
  readonly task: string;
  readonly only?: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Runs one guard task through Pants, stopping it at its limit.

 @param task - the guard script or setup task

 @param only - its comma-separated case list, or nothing for a setup task

 @param cwd - the checkout root

 @returns its status and output

 @example
 ```ts
 await runGuardTask({ task: '//package/ide/app:image', cwd: process.cwd() });
 ```
 */
async function runGuardTask({
  task,
  only,
  cwd,
}: {
  readonly task: string;
  readonly only?: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  /**
   The invocation's forwarded words, empty positionals for cache and cargo followed by the case list.
   */
  const words = only === undefined ? [task,] : [
    task,
    '--',
    '',
    '',
    only,
  ];
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words, },)
      .args,
    cwd,
    limitMilliseconds: SCRIPT_LIMIT_MILLISECONDS,
  },);
}

/**
 Runs the cases of one leg, the setup tasks first, naming each case that did not hold.

 @param tokens - the leg's case tokens

 @param cwd - the checkout root

 @param runTask - runs one Pants task

 @param print - where progress lines go

 @param printError - where red case lines go

 @param now - reads the moment

 @returns what became of each case

 @example
 ```ts
 await runGuardInspectionsLeg({ tokens, cwd: process.cwd() });
 ```
 */
export async function runGuardInspectionsLeg({
  tokens,
  cwd,
  runTask = runGuardTask,
  print = say,
  printError = sayOnStandardError,
  now = Date.now,
}: {
  readonly tokens: readonly string[];
  readonly cwd: string;
  readonly runTask?: GuardTaskRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
  readonly now?: () => number;
},): Promise<readonly GuardCaseOutcome[]> {
  /**
   Each script's selected cases, in the order the check chooser gave them.
   */
  const byTask = new Map<string, string[]>();
  for (const token of tokens) {
    /**
     The token's task and case name.
     */
    const {
      task,
      name,
    } = parseGuardInspectionCaseToken(token,);
    /**
     The cases already filed under this task.
     */
    const list = byTask.get(task,);
    if (list === undefined) byTask.set(
      task,
      [name,]
    );
    else list.push(name,);
  }
  /**
   What became of each case.
   */
  const outcomes: GuardCaseOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the setup tasks build what the next one and the cases read, so they run in order. */
  for (const task of GUARD_INSPECTION_SETUP_TASKS) {
    /**
     When the setup task started.
     */
    const startedAt = now();
    /**
     What the setup task left.
     */
    const run = await runTask({
      task,
      cwd,
    },);
    if (run.status !== 0) {
      /**
       Why every case of the leg is red.
       */
      const reason = `its setup task ${task} ended with exit status ${String(run.status,)}`;
      /**
       What the setup task said.
       */
      const failingLines = guardFailingLinesOf({ output: run.output, },);
      for (const token of tokens) {
        outcomes.push({
          token,
          verdict: 'failed',
          reason,
          failingLines,
          milliseconds: now() - startedAt,
        },);
      }
      return outcomes;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /* oxlint-disable eslint/no-await-in-loop -- the scripts share the runner's images, build cache and disk, so they run one after another. */
  for (const [task, names,] of byTask) {
    /**
     When the script started.
     */
    const startedAt = now();
    print(`Running ${task}: ${names.join(' ',)}`,);
    /**
     What the script left.
     */
    const run = await runTask({
      task,
      only: names.join(',',),
      cwd,
    },);
    /**
     What became of its cases.
     */
    const judged = guardCaseOutcomesOf({
      task,
      names,
      run,
      milliseconds: now() - startedAt,
    },);
    for (const outcome of judged) {
      if (outcome.verdict !== 'passed') printError(`::error::${outcome.token} is red: ${outcome.reason}`,);
    }
    outcomes.push(...judged,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 Runs this leg, writes its red cases into the record state, and turns a red case into the step's status.

 @throws {@link StepExitError} With status 1 when a case is red

 @example
 ```ts
 await runGuardInspectionsStep();
 ```
 */
async function runGuardInspectionsStep(): Promise<void> {
  /**
   The shard this matrix leg runs.
   */
  const shard: PackageShard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   This leg's cases.
   */
  const tokens = guardInspectionsShardTasksOf({
    packages: requiredEnvironment('PACKAGES',),
    shard,
  },);
  if (tokens.length === 0) {
    failWith({
      message: '::error::PACKAGES names no guard case for this shard, so nothing would be run; the plan step writes the list',
      status: 1,
    },);
  }
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  say(`Running ${String(tokens.length,)} guard case(s): ${tokens.join(' ',)}`,);
  /**
   The private scratch root every guard script checks before it starts.
   */
  const privateRoot = join(
    homedir(),
    'temp',
    'agent',
  );
  await mkdir(
    privateRoot,
    {
      recursive: true,
      mode: PRIVATE_DIRECTORY_MODE,
    },
  );
  await chmod(
    privateRoot,
    PRIVATE_DIRECTORY_MODE,
  );
  /**
   What became of each case.
   */
  const outcomes = await runGuardInspectionsLeg({
    tokens,
    cwd,
  },);
  for (const line of guardInspectionsSummaryLinesOf({ outcomes, },)) say(line,);
  /**
   The red cases the next night runs again.
   */
  const red = outcomes.filter(function isRed(outcome: GuardCaseOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function tokenOf(outcome: GuardCaseOutcome,): string {
      return outcome.token;
    },);
  await publishRedState({
    redPackages: red,
    shard,
  },);
  if (red.length === 0) return;
  throw new StepExitError(1,);
}

if (import.meta.main) await runStep(runGuardInspectionsStep,);
