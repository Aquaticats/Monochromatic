/**
 The task loop of the heavy Linux jobs of `.github/workflows/push-checks.yml`: the build and unit tasks of the two fast
 subsets the plan selected, run in the job the catalogue gives each, one after another, each one starting whatever the
 tasks before it did.

 The replaced `advisory-core.yml` wrote one task line per task into a step, and the runner runs a Linux step that
 names no shell as `bash -e`, so the first failing line ended the step and the tasks after it never started
 (`doc/troubleshooting/github-actions-implicit-bash-stops-at-the-first-failure.md`). The plan's own answer is one loop
 instead of one job per task, because a loop bills one rounded minute where a matrix bills one per leg, so this program is
 the loop: it runs every selected task, names each failure in the log and the step summary, and ends with status 1 once
 they have all run.

 The entry beside this module, `ci-push-checks-heavy-linux.ts`, reads the job's own id and the plan's `CHECKS_RUN` list
 and writes one `<check id>-outcome` answer per task, which the job's `outputs:` block republishes and both the task's own
 record step and the last job read. Everything the loop decides, and every line it prints, is here, so a case can drive
 it without a runner.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import {
  say,
  sayOnStandardError
} from './github-actions-step-support.ts';

//region Which checks this loop runs

/**
 The marker the checks of the two fast subsets carry, which is what tells a task this loop runs from a check whose job
 runs its own steps.

 The catalogue gives this marker to the fast-subset tasks (the eleven `advisory-core.yml` named and the wrapper
 package's tests), and to no other check, so a check added later with its own steps is never picked up here by
 accident.
 */
export const FAST_SUBSET_MARKER = 'ci-push-checks-task-v1';

/**
 One task this loop runs: the check it belongs to and the Pants task the check names.
 */
export type SubsetTask = {
  /**
   The check's own id, which the workflow's record step for it names.
   */
  readonly id: string;
  /**
   The Pants task the job runs, as the catalogue spells it.
   */
  readonly task: string;
  /**
   The check's own title, which the step summary says in words a person reads.
   */
  readonly title: string;
};

/**
 Every task of the fast subsets the heavy Linux jobs run, in the catalogue's own order.

 @param checks - the checks to read the loop's tasks out of

 @param job - the job whose tasks to keep, as `jobs.<id>` spells it; left out for the tasks of every job

 @returns each check that carries the fast-subset marker and meshes the running of its own task

 @example
 ```ts
 fastSubsetTasksOf({ job: 'heavy-linux-git-wrapper' });
 ```
 */
export function fastSubsetTasksOf({
  checks = CHECK_CATALOGUE,
  job,
}: {
  readonly checks?: readonly PushCheck[];
  readonly job?: string;
} = {},): readonly SubsetTask[] {
  return checks.filter(function isLooped(check: PushCheck,): boolean {
    return (check.tier === 'heavy') && ((job === undefined) || (check.job === job))
      && (check.marker === FAST_SUBSET_MARKER)
      && (check.task !== undefined);
  },)
    .map(function taskOf(check: PushCheck,): SubsetTask {
      return {
        id: check.id,
        task: check.task ?? '',
        title: check.title,
      };
    },);
}

/**
 The tasks the loop runs in one job.

 @param job - the job's id, as `jobs.<id>` spells it

 @returns the job's tasks, in the catalogue's order

 @throws {@link Error} When the catalogue gives the job none, which means the step that runs the loop is in the wrong job
 or the job was renamed; the loop would otherwise end green having run nothing

 @example
 ```ts
 loopTasksOfJob({ job: 'heavy-linux' });
 ```
 */
export function loopTasksOfJob({ job, }: { readonly job: string; },): readonly SubsetTask[] {
  /**
   The tasks the catalogue gives the job.
   */
  const tasks = fastSubsetTasksOf({ job, },);
  if (tasks.length === 0) throw new Error(`the catalogue names no fast-subset task for the job ${job}`,);
  return tasks;
}

/**
 The tasks of those the plan selected, in the loop's own order.

 @param tasks - every task the loop could run

 @param selected - the plan's `checks-run` list, space-separated

 @returns the tasks to run

 @example
 ```ts
 selectedTasksOf({ tasks, selected: 'unit-logger-core' });
 ```
 */
export function selectedTasksOf({
  tasks,
  selected,
}: {
  readonly tasks: readonly SubsetTask[];
  readonly selected: string;
},): readonly SubsetTask[] {
  /**
   Every selected id, so one lookup answers for every task of the loop.
   */
  const wanted = new Set(selected.split(' ',)
    .filter(function isId(id: string,): boolean {
      return id !== '';
    },),);
  return tasks.filter(function isSelected(task: SubsetTask,): boolean {
    return wanted.has(task.id,);
  },);
}

//endregion Which checks this loop runs

//region Running the tasks, one after another

/**
 What a step and a job report when their own work carried through, which is the word the last job's comparison counts as
 a pass.
 */
const SUCCEEDED = 'success';

/**
 The word a step reports when its own work did not carry through.
 */
const FAILED = 'failure';

/**
 What every line the loop appends ends with: the job's `outputs:` block reads `<check id>-outcome`.
 */
const OUTCOME_SUFFIX = '-outcome';

/**
 What one task of the loop gave.

 The task's own output reaches the step's log as it runs, so a reader of a failed run sees the failing task's message
 beside the line that names it.
 */
export type TaskOutcome = {
  /**
   The task that ran, as the catalogue names it.
   */
  readonly task: string;
  /**
   The check's own id, which the record steps are named for.
   */
  readonly id: string;
  /**
   The exit status the task ended with.
   */
  readonly status: number;
};

/**
 Runs one task of the loop.

 Injection is how the tests reach the loop without a task runner: a stand-in answers instead of Pants.
 */
export type TaskRunner = (task: SubsetTask,) => Promise<number>;

/**
 Runs every task in the order given, whatever the ones before it did.

 @param tasks - the tasks to run

 @param runTask - what runs one task

 @returns what each task gave, in the order they ran

 @example
 ```ts
 const outcomes = await runTasksInOrder({ tasks, runTask: runOneTask });
 ```
 */
export async function runTasksInOrder({
  tasks,
  runTask,
}: {
  readonly tasks: readonly SubsetTask[];
  readonly runTask: TaskRunner;
},): Promise<readonly TaskOutcome[]> {
  /**
   What each task gave, filled in as the loop walks the tasks.
   */
  const outcomes: TaskOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks are ordered: a later task must not start while an earlier one holds the same checkout's pnpm store and build outputs. */
  for (const task of tasks) {
    /**
     The status this task ended with.
     */
    const status = await runTask(task,);
    outcomes.push({
      task: task.task,
      id: task.id,
      status,
    },);
    if (status === 0) {
      say(`- passed: ${task.task}`,);
    }
    else {
      sayOnStandardError(`::error::${task.task} failed`,);
      say(`- failed: ${task.task}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 The `name=value` lines one loop's outcomes give the job's outputs, one line per task.

 The job's `outputs:` block republishes each line as `<id>-outcome`, and two readers take their answer from that one
 name: the task's own record step, which runs only on `success`, and the last job's comparison, which judges the check by
 it. Run 47671949236 of the workflow met what happens when the three disagree: the block published `steps.<id>.outcome`
 for ten step ids no step of the job carried, so the comparison read every task that ran as "unreported".

 @param outcomes - what each task gave

 @returns one line per task, in the order the tasks ran

 @example
 ```ts
 outcomeLinesOf({ outcomes: [{ id: 'unit-logger-core', task: 't', status: 0 }] }); // 'unit-logger-core-outcome=success\n'
 ```
 */
export function outcomeLinesOf({ outcomes, }: { readonly outcomes: readonly TaskOutcome[]; },): string {
  return outcomes.map(function lineOf(outcome: TaskOutcome,): string {
    return `${outcome.id}${OUTCOME_SUFFIX}=${outcome.status === 0 ? SUCCEEDED : FAILED}\n`;
  },)
    .join('',);
}

//endregion Running the tasks, one after another
