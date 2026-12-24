/**
 The commit the daily run compares against for its macOS and Windows checks: the head of the daily run before it.

 A window counted back from the clock loses whatever landed between two daily runs more than a day apart, and GitHub
 starts a scheduled run late by hours and by a different number of hours each day: the runs of 2026-12-07 to 2026-12-24,
 scheduled for 04:17 UTC, started between 09:59 and 20:47, one gap between two of them was 27 hours 33 minutes, and on
 2026-12-15 there was none. The head of the earlier run moves with the runs themselves, so a late, dropped or replaced run
 leaves no commit between two windows.

 What this does not cover: a daily run whose own jobs did not finish (its plan failed, or a job was cancelled) still ends
 `failure`, and the next run starts from its head.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  ancestryOf,
  deepenHistoryTo,
} from './ci-push-checks-history.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  runsOf,
  type WorkflowRun,
} from './ci-push-checks-records-runs.ts';
import {
  present,
  type ProgramRunner,
} from './ci-push-checks-types.ts';

//region What is asked

/**
 How many earlier daily runs are looked through for one to start from, which also bounds how far the history is deepened.
 */
export const DAILY_RUNS_LISTED = 20;

/**
 The query the daily runs of `main` are listed with: the finished ones, newest first.
 */
const DAILY_RUN_QUERY = `?branch=main&event=schedule&status=completed&per_page=${String(DAILY_RUNS_LISTED,)}`;

/**
 The conclusions of a run whose plan and jobs ran to their end. A cancelled run is one a newer run replaced before it
 started, or one stopped part way, and either way what it would have checked is still unchecked.
 */
const FINISHED_CONCLUSIONS: ReadonlySet<string> = new Set([
  'success',
  'failure',
],);

/**
 How many characters of a commit the log line names.
 */
const SHORT_COMMIT_LENGTH = 7;

//endregion What is asked

/**
 The finished daily runs one run-list answer holds, newest first, without this run.

 A run whose plan and jobs did not run to their end is left out before the list is read, so the next older one answers.

 @param answer - the parsed answer of the run list

 @param ownRunId - this run's own identifier

 @returns each earlier run that finished, with its commit and moment

 @throws {@link SelectionError} when the answer holds no run list

 @example
 ```ts
 finishedRunsOf({ answer: { workflow_runs: [] }, ownRunId: 1 });
 ```
 */
function finishedRunsOf({
  answer,
  ownRunId,
}: {
  readonly answer: unknown;
  readonly ownRunId: number;
},): readonly WorkflowRun[] {
  /**
   The list the answer holds, or nothing when the API answered a shape this program does not know.
   */
  const listed = ((typeof answer) === 'object') && (answer !== null)
    ? (answer as { readonly workflow_runs?: unknown; }).workflow_runs
    : undefined;
  if (!Array.isArray(listed,)) throw new SelectionError('the run list answer holds no workflow_runs array',);
  return runsOf({
    workflow_runs: (listed as readonly unknown[]).filter(function ranToItsEnd(run: unknown,): boolean {
      return ((typeof run) === 'object') && (run !== null)
        && FINISHED_CONCLUSIONS.has(String((run as { readonly conclusion?: unknown; }).conclusion,),);
    },),
  },)
    .filter(function isAnotherRun(run: WorkflowRun,): boolean {
      return run.id !== ownRunId;
    },);
}

/**
 The commit the daily run compares against, and one line saying which run it came from or why there is none.

 A read that fails, a list with no finished run, and a list whose commits this head does not descend from all answer no
 commit, and the daily run then reads the whole tree: running a macOS or Windows job once more costs minutes, and skipping
 it loses a change.

 @param runner - the program every read goes through

 @param repository - the repository the read is addressed to

 @param workflowFile - the workflow file whose daily runs are listed

 @param headCommit - the commit this run validates

 @param ownRunId - this run's own identifier, which is never read as an earlier run

 @returns the commit, or an empty string for none, and the line the run's log carries

 @example
 ```ts
 await previousDailyRunOf({ runner, repository, workflowFile, headCommit, ownRunId: 7 });
 ```
 */
export async function previousDailyRunOf({
  runner,
  repository,
  workflowFile,
  headCommit,
  ownRunId,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly headCommit: string;
  readonly ownRunId: number;
},): Promise<{
  readonly commit: string;
  readonly detail: string;
}> {
  try {
    /**
     The finished daily runs before this one, newest first.
     */
    const runs = finishedRunsOf({
      answer: await readApi({
        runner,
        path: `repos/${repository}/actions/workflows/${workflowFile}/runs${DAILY_RUN_QUERY}`,
        attempts: READ_ATTEMPTS,
      },),
      ownRunId,
    },);
    for (const run of runs) {
      /**
       What the run's commit is to this head, once the history reaches back to the run.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- the runs are asked newest first and the first ancestor ends the walk, so deepening for all of them at once would fetch history the answer never needs.
      const descent = run.headSha === headCommit ? 'ancestor' : await ancestryOf({
        runner,
        head: headCommit,
        candidate: run.headSha,
        // oxlint-disable-next-line eslint/no-await-in-loop -- the same walk: the history must reach this run before its commit is asked about.
        deepening: present(await deepenHistoryTo({
          runner,
          moment: run.createdAt,
        },),),
      },);
      if (descent !== 'ancestor') continue;
      /**
       The commit in the short form the log line names it in, and when the earlier run started.
       */
      const short = run.headSha
        .slice(
        0,
        SHORT_COMMIT_LENGTH,
        );
      /**
       When the earlier daily run was created.
       */
      const created = run.createdAt
        .toISOString();
      return {
        commit: run.headSha,
        detail: `compares against ${short}, the commit of the daily run of ${created}`,
      };
    }
    return {
      commit: '',
      detail: 'no earlier daily run has a commit this head descends from, so every check reads the whole tree',
    };
  }
  catch (error) {
    return {
      commit: '',
      detail: `the earlier daily runs could not be read, so every check reads the whole tree: ${String(error,)
        .replaceAll(
          '\n',
          ' ',
        )}`,
    };
  }
}
