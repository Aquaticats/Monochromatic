/**
 The daily update's step that takes the plugin bundles GitHub built for the commit it just landed.

 When the update's own commits moved a lock file, the step finds a finished run of the last update commit whose
 `plugin-bundles` step failed, or starts one on a temporary branch at that commit with only that check and waits for it.
 A red run's `plugin-bundles-built` artifact is downloaded into the update's scratch folder, filtered so no plugin whose
 own files or a lock file changed since the update's commit is overwritten, and committed with explicit paths. Nothing is
 built on this computer.

 @module
 */

import {
  findCompletedPluginBundlesRun,
  pluginBundlesRunOutcome,
} from './daily-update-plugin-bundles-api.ts';
import { PLUGIN_BUNDLES_RUN_WAIT, } from './daily-update-plugin-bundles-gh.ts';
import {
  removeBranch,
  startPluginBundlesRun,
} from './daily-update-plugin-bundles-start.ts';
import {
  takePluginBundlesArtifact,
} from './daily-update-plugin-bundles-write.ts';
import { isPluginBundleLockFile, } from './daily-update-check-git.ts';
import type {
  CheckEffects,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

export {
  PLUGIN_BUNDLES_BRANCH_PREFIX,
  PLUGIN_BUNDLES_CHECK_STEP_NAME,
  PLUGIN_BUNDLES_RUN_WAIT,
} from './daily-update-plugin-bundles-gh.ts';

/**
 Tells a problem line to the owner once, in the journal and the problems the notification carries.

 @param problems - where the lines are collected

 @param effects - the outside world

 @param line - the line to tell

 @example
 ```ts
 tellProblem({ problems: [], effects, line: 'Plugin bundles: left package/a as it was', });
 ```
 */
function tellProblem({
  problems,
  effects,
  line,
}: {
  readonly problems: string[];
  readonly effects: DailyUpdateEffects;
  readonly line: string;
},): void {
  if (problems.includes(line,)) return;
  problems.push(line,);
  effects.log(line,);
}

/**
 Takes the plugin bundles a red run built for the last commit this update made.

 @param effects - the outside world

 @param checkEffects - the outside world of the report

 @param reports - what the update's groups did

 @param problems - where the owner's problem lines are collected

 @param wait - how long a started run is waited for

 @returns the commit made, or an empty string when there was nothing to take

 @throws Error when GitHub did not answer, no run appeared, a bundle build failed, the artifact was missing or a
   commit was refused; the caller reports it as a failed step

 @example
 ```ts
 await takePluginBundlesForUpdate({ effects, checkEffects, reports, problems: [], },);
 ```
 */
export async function takePluginBundlesForUpdate({
  effects,
  checkEffects,
  reports,
  problems,
  wait = PLUGIN_BUNDLES_RUN_WAIT,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
  readonly wait?: typeof PLUGIN_BUNDLES_RUN_WAIT;
},): Promise<{ readonly commit: string }> {
  /**
   The commits this run made, oldest first.
   */
  const made = reports.map(function commitOf(report,) {
    return report.commit;
  },)
    .filter(function isCommit(commit,) {
      return commit !== '';
    },);
  if (made.length === 0) return { commit: '', };
  /**
   The newest commit this update made, whose tree holds every group's locked versions.
   */
  const commit = made.at(-1,) ?? '';
  /**
   What the update's commits changed.
   */
  const changed = (await Promise.all(made.map(async function changedBy(one,) {
    return await checkEffects.changedPathsOfCommit({ commit: one, },);
  },))).flat();
  if (!changed.some(function isLockFile(path: string,): boolean {
    return isPluginBundleLockFile(path,);
  },)) return { commit: '', };
  effects.log(`plugin bundles: looking for a run of commit ${commit} whose plugin-bundles check is red`,);
  /**
   What GitHub already holds for the update's commit.
   */
  const found = await findCompletedPluginBundlesRun({
    checkEffects,
    commit,
  },);
  if (found.kind === 'not-red') return { commit: '', };
  /**
   A branch this update made for a started run, removed when the step ends.
   */
  const cleanup: {
    branch: string;
    readonly [Symbol.asyncDispose]: () => Promise<void>;
  } = {
    branch: '',
    [Symbol.asyncDispose]: async function disposeStartedBranch(): Promise<void> {
      if (cleanup.branch === '') return;
      try {
        await removeBranch({
          checkEffects,
          branch: cleanup.branch,
        },);
      }
      catch (error) {
        tellProblem({
          problems,
          effects,
          line: `Plugin bundles: the temporary branch ${cleanup.branch} could not be removed: ${String(error,)}`,
        },);
      }
    },
  };
  /**
   The started branch cleanup registered for the end of this step.
   */
  await using started = cleanup;
  /**
   The run to read.
   */
  const runId = found.kind === 'red'
    ? found.runId
    : '';
  /**
   The run's number, starting a run when GitHub held none.
   */
  const chosen = runId === ''
    ? await startPluginBundlesRun({
      checkEffects,
      commit,
      wait,
    },)
    : {
      runId,
      branch: '',
    };
  started.branch = chosen.branch;
  /**
   What the run's `plugin-bundles` step came to.
   */
  const outcome = await pluginBundlesRunOutcome({
    checkEffects,
    runId: chosen.runId,
    started: runId === '',
  },);
  if (!outcome.red) return { commit: '', };
  return await takePluginBundlesArtifact({
    effects,
    checkEffects,
    problems,
    runId: chosen.runId,
    commit,
  },);
}
