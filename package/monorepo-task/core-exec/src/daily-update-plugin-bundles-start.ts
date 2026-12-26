/**
 Starting a `plugin-bundles` run for one commit on a temporary branch, and removing that branch again.

 The branch gives the run a concurrency group of its own, so a push to `main` replaces it never. The run carries only
 the check `plugin-bundles`.

 @module
 */

import { setTimeout as pause, } from 'node:timers/promises';

import type {
  CheckEffects,
  GhResult,
} from './daily-update-package-check-types.ts';
import {
  type PLUGIN_BUNDLES_RUN_WAIT,
  apiChange,
  changeTextOf,
  PLUGIN_BUNDLES_BRANCH_PREFIX,
  REPOSITORY,
  runsListed,
  type ListedRun
} from './daily-update-plugin-bundles-gh.ts';

/**
 Removes one branch, accepting GitHub's answer that it is not there.

 @param checkEffects - the outside world of the report

 @param branch - branch name without `refs/heads/`

 @throws Error when GitHub refuses for another reason

 @example
 ```ts
 await removeBranch({ checkEffects, branch: 'daily-update-plugin-bundles/abc', },);
 ```
 */
export async function removeBranch({
  checkEffects,
  branch,
}: {
  readonly checkEffects: CheckEffects;
  readonly branch: string;
},): Promise<void> {
  /**
   What `gh` answered.
   */
  const answer = await apiChange({
    checkEffects,
    method: 'DELETE',
    path: `repos/${REPOSITORY}/git/refs/heads/${branch}`,
    fields: [],
  },);
  if ((answer.exitCode !== 0) && (!changeTextOf(answer,)
    .includes('Reference does not exist',)))
    throw new Error(`the temporary branch ${branch} could not be removed: ${changeTextOf(answer,)}`,);
}

/**
 Makes a branch at a commit, replacing a leftover branch of the same name.

 @param checkEffects - the outside world of the report

 @param commit - commit the branch stands at

 @param branch - branch name without `refs/heads/`

 @throws Error when GitHub refuses

 @example
 ```ts
 await createBranch({ checkEffects, commit: 'abc', branch: 'daily-update-plugin-bundles/abc', },);
 ```
 */
async function createBranch({
  checkEffects,
  commit,
  branch,
}: {
  readonly checkEffects: CheckEffects;
  readonly commit: string;
  readonly branch: string;
},): Promise<void> {
  /**
   The raw fields making the branch at the commit.
   */
  const fields = [
    `ref=refs/heads/${branch}`,
    `sha=${commit}`,
  ];
  /**
   Posts the branch creation.

   @returns what `gh` answered
   */
  async function postRef(): Promise<GhResult> {
    return await apiChange({
      checkEffects,
      method: 'POST',
      path: `repos/${REPOSITORY}/git/refs`,
      fields,
    },);
  }
  /**
   The answer to the first attempt.
   */
  const first = await postRef();
  if (first.exitCode === 0) return;
  if (!changeTextOf(first,)
    .includes('Reference already exists',))
    throw new Error(`the branch ${branch} at ${commit} could not be made: ${changeTextOf(first,)}`,);
  await removeBranch({
    checkEffects,
    branch,
  },);
  /**
   The answer to the second attempt, after the leftover branch was removed.
   */
  const second = await postRef();
  if (second.exitCode !== 0)
    throw new Error(`the branch ${branch} at ${commit} could not be made: ${changeTextOf(second,)}`,);
}

/**
 Waits for the run of one commit on the temporary branch to finish.

 @param checkEffects - the outside world of the report

 @param commit - the update's commit

 @param branch - branch the run was dispatched on

 @param wait - how often the run is looked for and how long one look waits

 @returns the run's number

 @throws Error when the run is cancelled or does not appear within the wait

 @example
 ```ts
 await waitForPluginBundlesRun({ checkEffects, commit: 'abc', branch, wait: PLUGIN_BUNDLES_RUN_WAIT, },);
 ```
 */
async function waitForPluginBundlesRun({
  checkEffects,
  commit,
  branch,
  wait,
}: {
  readonly checkEffects: CheckEffects;
  readonly commit: string;
  readonly branch: string;
  readonly wait: typeof PLUGIN_BUNDLES_RUN_WAIT;
},): Promise<string> {
  /* oxlint-disable eslint/no-await-in-loop -- one look at a time, each after a pause, until the run appears and ends. */
  for (let look = 0; look < wait.looks; look += 1) {
    /**
     The runs of the dispatched workflow for the commit.
     */
    const runs = await runsListed({
      checkEffects,
      query: `event=workflow_dispatch&head_sha=${encodeURIComponent(commit,)}&per_page=100`,
    },);
    /**
     The run on this step's own branch.
     */
    const run = runs.find(function isTheStartedRun(one: ListedRun,): boolean {
      return (one.branch === branch) && (one.id !== '');
    },);
    if ((run !== undefined) && (run.status === 'completed')) {
      if (run.conclusion === 'cancelled')
        throw new Error(`the plugin-bundles run ${run.id} of commit ${commit} was cancelled`,);
      return run.id;
    }
    if (look < (wait.looks - 1)) await pause(wait.pauseMs,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(
    `no run of commit ${commit} appeared within ${String(wait.looks * wait.pauseMs,)} ms, so its plugin bundles were not taken`,
  );
}

/**
 Starts a run for one commit with only the check `plugin-bundles`, on a temporary branch at that commit, and waits for it.

 @param checkEffects - the outside world of the report

 @param commit - the update's commit

 @param wait - how often the run is looked for and how long one look waits

 @returns the run's number and the branch it was started on

 @throws Error when GitHub refuses, when the run is cancelled, or when no run appears within the wait

 @example
 ```ts
 await startPluginBundlesRun({ checkEffects, commit: 'abc', wait: PLUGIN_BUNDLES_RUN_WAIT, },);
 ```
 */
export async function startPluginBundlesRun({
  checkEffects,
  commit,
  wait,
}: {
  readonly checkEffects: CheckEffects;
  readonly commit: string;
  readonly wait: typeof PLUGIN_BUNDLES_RUN_WAIT;
},): Promise<{
  readonly runId: string;
  readonly branch: string;
}> {
  /**
   The temporary branch the run is started on.
   */
  const branch = `${PLUGIN_BUNDLES_BRANCH_PREFIX}${commit}`;
  await createBranch({
    checkEffects,
    commit,
    branch,
  },);
  try {
    /**
     What GitHub answered to the dispatch.
     */
    const dispatch = await apiChange({
      checkEffects,
      method: 'POST',
      path: `repos/${REPOSITORY}/actions/workflows/push-checks.yml/dispatches`,
      fields: [
        `ref=${branch}`,
        'inputs[checks]=plugin-bundles',
      ],
    },);
    if (dispatch.exitCode !== 0)
      throw new Error(`GitHub refused to start a plugin-bundles run for commit ${commit}: ${changeTextOf(dispatch,)}`,);
    /**
     The started run's number.
     */
    const runId = await waitForPluginBundlesRun({
      checkEffects,
      commit,
      branch,
      wait,
    },);
    return {
      runId,
      branch,
    };
  }
  catch (error) {
    try {
      await removeBranch({
        checkEffects,
        branch,
      },);
    }
    catch (cleanupError) {
      throw new Error(
        `${String(error,)}; removing branch ${branch} also failed: ${String(cleanupError,)}`,
        { cause: cleanupError },
      );
    }
    throw error;
  }
}
