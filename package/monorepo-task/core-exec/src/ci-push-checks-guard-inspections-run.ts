/**
 The step of the guard inspections check of `.github/workflows/push-checks.yml`: the cases the plan selected, this
 matrix leg's part of them run.

 The work: prepare the source navigator's image, runtime and notice files, run each script's selected cases in one
 invocation, and when a case fails go on with the script's later cases, naming each red case and what the script said.
 The record step carries the red cases by token.

 @example
 ```bash
 PACKAGES='//package/ide/app:inspect.theme-guards#theme-repaint' node package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-run.ts
 ```
 */

import { chmod, mkdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  parseGuardInspectionCaseToken,
} from './ci-push-checks-guard-inspections-cases.ts';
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
 How long one script invocation of its selected cases may run before it is stopped: one hour and five minutes.
 */
const BATCH_LIMIT_MILLISECONDS = 3_900_000;

/**
 How many lines of one red script's output the leg's summary repeats.
 */
const FAILING_LINE_LIMIT = 8;

//endregion Constants

//region What a leg runs

/**
 Runs one Pants task, with the optional `only` case list of a guard script.

 @param request - the task, its optional case list and the checkout root

 @returns its status and output

 @example
 ```ts
 await runGuardTask({ task: '//package/ide/app:inspect.theme-guards', only: 'theme-repaint', cwd: process.cwd() });
 ```
 */
export type GuardTaskRunner = (request: {
  readonly task: string;
  readonly only?: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Runs one guard task through Pants, stopping it at one batch limit.

 @param request - the task, its optional case list and the checkout root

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
  const words = only === undefined ? [task,] : [task, '--', '', '', only,];
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words, },).args,
    cwd,
    limitMilliseconds: BATCH_LIMIT_MILLISECONDS,
  },);
}

/**
 What became of one guard case in a leg.
 */
export type GuardCaseOutcome = {
  /** The case's token, as `task#name`. */
  readonly token: string;
  /** Whether the case held. */
  readonly verdict: 'passed' | 'failed';
  /** Why a red case did not hold. */
  readonly reason: string;
  /** What the script said about it. */
  readonly failingLines: readonly string[];
  /** How long its script invocation took. */
  readonly milliseconds: number;
};

/**
 The lines of one red script's output that say what went wrong.

 @param output - everything the script printed

 @returns the saying lines, up to eight, or the last nonempty lines when none carries a mark

 @example
 ```ts
 guardFailingLinesOf({ output: 'Error: Unexpected removed result for a; inspect /tmp/x' });
 ```
 */
export function guardFailingLinesOf({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The lines that carry a mark of the script's own error.
   */
  const marked = output.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function saysFailure(line: string,): boolean {
      return line.includes('Unexpected',)
        || line.includes('Mutation',)
        || line.includes('Error:',)
        || line.includes('Cannot build',)
        || line.includes('::error::',);
    },);
  /**
   The output's nonempty lines as fallback.
   */
  const lines = marked.length > 0
    ? marked
    : output.split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },);
  return lines.slice(-FAILING_LINE_LIMIT,);
}

/**
 How many of a script invocation's selected cases completed, read from the JSON result lines it printed.

 A case is complete after its restored run passed, which every script prints as one JSON line with `accepted: true`
 and either phase `restored` or a name ending `-restored`.

 @param output - everything the script printed

 @returns how many cases completed before the script stopped

 @example
 ```ts
 completedGuardCasesIn('{"name":"a","phase":"restored","accepted":true}'); // 1
 ```
 */
export function completedGuardCasesIn(output: string,): number {
  /**
   The completed cases counted.
   */
  let completed = 0;
  for (const line of output.split('\n',)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('{',)) continue;
    /**
     The line parsed as the script's JSON result, or nothing when it is no such line.
     */
    let parsed: unknown;
    try {
      parsed = JSON.parse(trimmed,);
    }
    catch (error) {
      void String(error,);
      continue;
    }
    if ((typeof parsed) !== 'object') continue;
    if (parsed === null) continue;
    /**
     The result's accepted and phase fields.
     */
    const accepted = Object.getOwnPropertyDescriptor(parsed, 'accepted',)?.value;
    if (accepted !== true) continue;
    /**
     The result's phase field.
     */
    const phase = Object.getOwnPropertyDescriptor(parsed, 'phase',)?.value;
    /**
     The result's name field.
     */
    const name = Object.getOwnPropertyDescriptor(parsed, 'name',)?.value;
    if ((phase === 'restored') || ((typeof name) === 'string' && name.endsWith('-restored',))) completed += 1;
  }
  return completed;
}

/**
 Whether a red script invocation's message names a case failure rather than a build or setup failure.

 @param output - everything the script printed

 @returns whether it reached a case and rejected its result

 @example
 ```ts
 isCaseFailure('Error: Unexpected removed result for a; inspect /tmp/x'); // true
 ```
 */
function isCaseFailure(output: string,): boolean {
  return output.includes('Unexpected',)
    || output.includes('Mutation',)
    || output.includes('names no native, library, or integration test',);
}

/**
 Runs the cases of one leg, the setup tasks first, naming each case that did not hold and going on with the rest.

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
   Each script's selected cases, in the order the plan gave them.
   */
  const byTask = new Map<string, string[]>();
  for (const token of tokens) {
    /**
     The token's task and case name.
     */
    const { task, name, } = parseGuardInspectionCaseToken(token,);
    /**
     The cases already filed under this task.
     */
    const list = byTask.get(task,);
    if (list === undefined) byTask.set(task, [name,]);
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
     The cases of this script still to run.
     */
    let remaining = [...names,];
    while (remaining.length > 0) {
      /**
       When this script invocation started.
       */
      const startedAt = now();
      print(`Running ${task}: ${remaining.join(' ',)}`,);
      /**
       What the invocation left.
       */
      const run = await runTask({
        task,
        only: remaining.join(',',),
        cwd,
      },);
      /**
       How long it took.
       */
      const milliseconds = now() - startedAt;
      if (run.status === 0) {
        for (const name of remaining) {
          outcomes.push({
            token: `${task}#${name}`,
            verdict: 'passed',
            reason: '',
            failingLines: [],
            milliseconds,
          },);
        }
        remaining = [];
        continue;
      }
      /**
       What the script said.
       */
      const failingLines = guardFailingLinesOf({ output: run.output, },);
      /**
       How many cases completed before the script stopped.
       */
      const completed = Math.min(
        completedGuardCasesIn(run.output,),
        remaining.length - 1,
      );
      for (const name of remaining.slice(0, completed,)) {
        outcomes.push({
          token: `${task}#${name}`,
          verdict: 'passed',
          reason: '',
          failingLines: [],
          milliseconds,
        },);
      }
      /**
       The cases not yet run, or not known to have passed.
       */
      const rest = remaining.slice(completed,);
      if (!isCaseFailure(run.output,)) {
        /**
         Why every remaining case is red.
         */
        const reason = `its script ended with exit status ${String(run.status,)}`;
        for (const name of rest) {
          outcomes.push({
            token: `${task}#${name}`,
            verdict: 'failed',
            reason,
            failingLines,
            milliseconds,
          },);
        }
        break;
      }
      /**
       The case the script stopped at.
       */
      const name = rest[0] ?? '';
      /**
       Why it is red.
       */
      const reason = `its script ended with exit status ${String(run.status,)}`;
      printError(`::error::${task}#${name} is red: ${reason}`,);
      outcomes.push({
        token: `${task}#${name}`,
        verdict: 'failed',
        reason,
        failingLines,
        milliseconds,
      },);
      remaining = rest.slice(1,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 The leg's last lines: how many cases passed, and each red one with why and what the script said.

 @param outcomes - what became of each case

 @returns the lines

 @example
 ```ts
 guardInspectionsSummaryLinesOf({ outcomes: [] }); // ['0 guard case(s) passed, 0 red']
 ```
 */
export function guardInspectionsSummaryLinesOf({
  outcomes,
}: {
  readonly outcomes: readonly GuardCaseOutcome[];
},): readonly string[] {
  /**
   The red cases.
   */
  const red = outcomes.filter(function isRed(outcome: GuardCaseOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} guard case(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: GuardCaseOutcome,): readonly string[] {
      return [
        `red ${outcome.token}: ${outcome.reason}`,
        ...outcome.failingLines.map(function indented(line: string,): string {
          return `    ${line}`;
        },),
      ];
    },),
  ];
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
      mode: 0o700,
    },
  );
  await chmod(privateRoot, 0o700,);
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
