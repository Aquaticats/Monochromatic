/**
 The daily update with its report of GitHub's checks: the update runs and commits, and then reads what GitHub's push
 checks say, so each package that turned red on the update's earlier commits gets a fix-forward issue.

 No package is built or tested here. The update never waits on a check and is never undone by one: GitHub checks the push
 of its commits after it has ended, and the next run reads the result. A failure anywhere in the report or in `gh` is
 logged, told to the owner and left for the next run; it never changes the update's exit status.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  NO_CHECK_REPORT,
  reportGithubChecks,
} from './daily-update-github-report.ts';
import {
  landedCommitsLogLines,
  historyForReport,
} from './daily-update-landed-commits.ts';
import { fetchChangedCargoLocks, } from './daily-update-fetch-changed-cargo-locks.ts';
import { retryPendingIssues, } from './daily-update-check-pending-issues.ts';
import { reportFailedSteps, } from './daily-update-failed-step-issue.ts';
import { reportHeldTools, } from './daily-update-held-tool-issue.ts';
import { takePluginBundlesForUpdate, } from './daily-update-plugin-bundles.ts';
import type { renewMeasuredTimesForUpdate, } from './daily-update-renew-measured-times.ts';
import type {
  Attempt,
  CheckEffects,
  CheckReport,
} from './daily-update-package-check-types.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
import {
  type PantsLeftoversReport,
  pantsLeftoversSummary,
  removeOldPantsLeftovers,
} from './daily-update-pants-leftovers.ts';
import { groupProblems, } from './daily-update-run-daily.ts';
import { runGroups, } from './daily-update-run.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

export type { CheckReport, } from './daily-update-package-check-types.ts';

/**
 What the daily update with its checks did.
 */
export type UpdateWithChecksResult = {
  /**
   One report per update group.
   */
  readonly reports: readonly GroupReport[];
  /**
   Exit status: 1 when a group failed or a step failed on a command, otherwise 0; the checks never change it.
   */
  readonly exitCode: number;
  /**
   What GitHub's checks say.
   */
  readonly checks: CheckReport;
  /**
   What the Pants leftover cleanup removed, kept and failed to remove.
   */
  readonly pantsLeftovers: PantsLeftoversReport;
};

/**
 Runs one step of the report so that its failure is logged and told to the owner and goes no further.

 @param effects - the outside world of the update

 @param problems - where problems for the owner are collected

 @param name - what the step is, for the message

 @param run - the step

 @returns the step's value, or a failed attempt when it threw

 @example
 ```ts
 const attempt = await attemptStep({ effects, problems: [], name: 'checking', run: async function one() { return 1; }, },);
 ```
 */
export async function attemptStep<Value,>({
  effects,
  problems,
  name,
  run,
}: {
  readonly effects: DailyUpdateEffects;
  readonly problems: string[];
  readonly name: string;
  readonly run: () => Promise<Value>;
},): Promise<Attempt<Value>> {
  try {
    return {
      failed: false,
      value: await run(),
    };
  }
  catch (error) {
    effects.log(`${name} failed: ${String(error,)}`,);
    problems.push(`${name} failed, and the update went on without it: ${String(error,)}`,);
    return { failed: true, };
  }
}

/**
 Runs the daily update with its report of GitHub's checks.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the report

 @param groups - the update's groups in the order they run

 @param updateImages - after the groups' commits, the step that renews the mvm images

 @param renewMeasuredTimes - after the images step, the step that renews the push checks' measured-time lists

 @param releaseRunLock - releases the checkout's run lock before work that outlives this run

 @returns the groups' reports, the exit status the update alone decides, and what GitHub's checks say

 @example
 ```ts
 const result = await runUpdateWithChecks({ effects, checkEffects, groups: dailyUpdateGroups({ globalLockPath, },), },);
 ```
 */
export async function runUpdateWithChecks({
  effects,
  checkEffects,
  groups,
  pluginBundlesWait,
  releaseRunLock,
  renewMeasuredTimes,
  updateImages,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly groups: readonly UpdateGroup[];
  readonly pluginBundlesWait?: {
    readonly looks: number;
    readonly pauseMs: number
  };
  readonly releaseRunLock?: () => Promise<void>;
  readonly renewMeasuredTimes?: typeof renewMeasuredTimesForUpdate;
  readonly updateImages?: (request: {
    readonly checkEffects: CheckEffects;
    readonly effects: DailyUpdateEffects;
    readonly problems: string[];
    readonly releaseRunLock?: () => Promise<void>;
  },) => Promise<void>;
},): Promise<UpdateWithChecksResult> {
  /**
   Problems of the check phase, told to the owner at the end.
   */
  const problems: string[] = [];
  /**
   Commit the run started at, where commits that landed during the run are counted from.
   */
  const initial = await attemptStep({
    effects,
    problems,
    name: 'Reading the starting commit for the daily report',
    run: function readStart() {
      return effects.headCommit();
    },
  },);
  /**
   Never ask Git to guess a missing starting point from the current branch.
   */
  const startHead = initial.failed ? '' : initial.value;
  await attemptStep({
    effects,
    problems,
    name: 'Publishing the issues an earlier run kept',
    run: function retry() {
      return retryPendingIssues({
        effects,
        checkEffects,
        problems,
      },);
    },
  },);
  /**
   What the update's groups did.
   */
  const reports = await runGroups({
    effects,
    groups,
  },);
  /**
   What the removal of old Pants run leftovers did.
   */
  const pantsLeftovers = await removeOldPantsLeftovers({ repository: effects.repository, },);
  effects.log(pantsLeftoversSummary(pantsLeftovers),);
  for (const failure of pantsLeftovers.failures)
    effects.log(`Pants leftovers: ${failure}`,);
  // The crates of the committed Cargo locks are fetched, which compiles nothing, so that a later build here needs no
  // network for them. It runs beside what follows and is settled before the images step and the notification.
  /**
   The one fetch of this run; a failure in it is among the problems and never rejects.
   */
  const cargoFetch = attemptStep({
    effects,
    problems,
    name: 'Fetching the crates of the changed Cargo locks',
    run: function fetchLocks() {
      return fetchChangedCargoLocks({
        reports,
        effects,
        problems,
      },);
    },
  },);
  // A failed step is reported in the tracker before GitHub's checks are read, so a night whose only news is a failed
  // step still opens or comments on its issue.
  await attemptStep({
    effects,
    problems,
    name: 'Reporting the failed steps',
    run: function failedSteps() {
      return reportFailedSteps({
        effects,
        checkEffects,
        reports,
        problems,
      },);
    },
  },);
  // A tool a group held is told to the owner and kept in the tracker.
  await attemptStep({
    effects,
    problems,
    name: 'Reporting the tools the update held',
    run: function held() {
      return reportHeldTools({
        effects,
        checkEffects,
        reports,
        problems,
      },);
    },
  },);
  /**
   What GitHub's checks say, or that they could not be read.
   */
  const second = await attemptStep({
    effects,
    problems,
    name: 'Reading what GitHub says of the packages',
    run: function fromGithub() {
      if (initial.failed) throw new Error('the commit the run started at is not known',);
      return reportGithubChecks({
        effects,
        checkEffects,
        reports,
        headBefore: initial.value,
        problems,
      },);
    },
  },);
  /**
   The plugin bundle commit this run made, empty when it made none.
   */
  const pluginBundles = await attemptStep({
    effects,
    problems,
    name: 'Taking the plugin bundles GitHub built',
    run: function pluginBundlesStep() {
      return takePluginBundlesForUpdate({
        effects,
        checkEffects,
        reports,
        problems,
        ...(pluginBundlesWait === undefined ? {} : { wait: pluginBundlesWait, }),
      },);
    },
  },);
  await cargoFetch;
  if (updateImages !== undefined) {
    await attemptStep({
      effects,
      problems,
      name: 'Updating the mvm images',
      run: function images() {
        return updateImages({
          checkEffects,
          effects,
          problems,
          ...(releaseRunLock === undefined ? {} : { releaseRunLock, }),
        },);
      },
    },);
  }
  /**
   The measured-time commit this run made, empty when it made none.
   */
  const renewedTimes = renewMeasuredTimes === undefined
    ? {
      failed: false,
      value: { commit: '', },
    } as const
    : await attemptStep({
      effects,
      problems,
      name: 'Renewing the measured times of the push checks',
      run: function renewTimes() {
        return renewMeasuredTimes({
          effects,
          checkEffects,
        },);
      },
    },);
  // One notification for the whole run: the groups' problems and the report's problems together, then where the checks
  // ran and what they say.
  /**
   Commits that landed on the branch during the run, not made by the update.
   */
  /**
   Every commit this run made, the plugin bundle commit among them.
   */
  const updateCommits = [
    ...reports.map(function commitOf(report,) {
      return report.commit;
    },),
    ...(pluginBundles.failed ? [] : [pluginBundles.value
      .commit,]),
    ...(renewedTimes.failed ? [] : [renewedTimes.value
      .commit,]),
  ].filter(function isCommit(commit,) {
    return commit !== '';
  },);
  /**
   The commits of this run that landed on the branch.
   */
  const { landedCommits: landed, } = await historyForReport({
    effects,
    problems,
    startHead,
    updateCommits,
  },);
  /**
   Lines naming those commits, empty when none landed.
   */
  const landedLines = landedCommitsLogLines(landed,);
  for (const line of landedLines)
    effects.log(line,);
  /**
   Everything that fires a notification: the groups' problems and the checks' problems; a commit that landed during
   the run is no reason of its own for one.
   */
  const told = [
    ...groupProblems(reports,),
    ...problems,
  ];
  /**
   Where the checks ran, and what they say when they could be read.
   */
  const checkNotice = second.failed ? NO_CHECK_REPORT.notice : second.value
    .notice;
  // A notification fires only when there is a problem to tell; it then also says where the checks ran. A clean night
  // stays silent, and the journal has the same notice.
  if (told.length > 0) {
    /**
     Everything the notification carries: the reasons it fires, the commits that landed during the run, then where
     the checks ran.
     */
    const bodyParts = [
      ...told,
      ...landedLines,
      checkNotice,
    ];
    await effects.notify({
      title: 'Daily update needs a look',
      body: `${bodyParts.join('\n\n',)}\n\nThe journal has the full output: journalctl --user --unit toolchain-daily-update`,
    },);
  }
  return {
    reports,
    exitCode: reports.some(function failed(report,) {
      /**
       The steps this report recorded as failed on a command.
       */
      const { failedSteps, } = report;
      return (report.outcome === 'failed') || (failedSteps.length > 0);
    },) ? 1 : 0,
    checks: second.failed ? NO_CHECK_REPORT : second.value,
    pantsLeftovers,
  };
}
