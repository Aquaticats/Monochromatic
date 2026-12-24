/**
 The daily update with its package checks: every package is checked before the update, the update runs and commits,
 every package is checked again, and each package that passed before and fails now gets a fix-forward issue.

 The update never waits on a check's verdict and is never undone by it: the commits are made by the groups before the
 second pass starts, and nothing here restores a file. A failure anywhere in the checks or in `gh` is logged, told to
 the owner and left for the next run; it never changes the update's exit status.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  checkAfterUpdate,
  NO_CHECK_REPORT,
} from './daily-update-check-after-update.ts';
import {
  landedCommitsLogLines,
  historyForReport,
} from './daily-update-landed-commits.ts';
import { prepareBeforeUpdate, } from './daily-update-check-before-update.ts';
import { fetchChangedCargoLocks, } from './daily-update-fetch-changed-cargo-locks.ts';
import { retryPendingIssues, } from './daily-update-check-pending-issues.ts';
import { reportFailedSteps, } from './daily-update-failed-step-issue.ts';
import { reportHeldTools, } from './daily-update-held-tool-issue.ts';
import type {
  Attempt,
  CheckEffects,
  CheckReport,
} from './daily-update-package-check-types.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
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
   What the package checks found.
   */
  readonly checks: CheckReport;
};

/**
 Runs one step of the check phase so that its failure is logged and told to the owner and goes no further.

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
 Runs the daily update with its package checks.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param groups - the update's groups in the order they run

 @param updateImages - after the groups' commits, the step that renews the mvm images

 @param releaseRunLock - releases the checkout's run lock before work that outlives this run

 @returns the groups' reports, the exit status the update alone decides, and what the checks found

 @example
 ```ts
 const result = await runUpdateWithChecks({ effects, checkEffects, groups: dailyUpdateGroups({ globalLockPath, },), },);
 ```
 */
export async function runUpdateWithChecks({
  effects,
  checkEffects,
  groups,
  releaseRunLock,
  updateImages,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly groups: readonly UpdateGroup[];
  readonly releaseRunLock?: () => Promise<void>;
  readonly updateImages?: (request: {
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
   What the first pass found, or that it could not run.
   */
  const before = await attemptStep({
    effects,
    problems,
    name: 'Preparing the package checks before the update',
    run: function first() {
      return prepareBeforeUpdate({
        effects,
        checkEffects,
        groups,
      },);
    },
  },);
  // The update runs whatever the checks did: it never waits on their verdict.
  /**
   What the update's groups did.
   */
  const reports = await runGroups({
    effects,
    groups,
  },);
  // The crates of the committed Cargo locks are fetched whatever becomes of the checks. It runs beside what follows,
  // so only the Rust checks wait for it, and it is settled before the images step and the notification.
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
  /**
   Settles once that fetch has, which is what the Rust checks wait for.
   */
  async function cratesFetched(): Promise<void> {
    await cargoFetch;
  }
  // A failed step is reported in the tracker before the second pass runs, so a night whose only news is a failed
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
  // A tool a group held is told to the owner and kept in the tracker before the second pass runs: the second pass is
  // skipped on a night that moved nothing, and a night whose only news is a held tool still opens or comments on its
  // issue.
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
   What the second pass found, or that it could not run.
   */
  const second = before.failed ? before : await attemptStep({
    effects,
    problems,
    name: 'Checking the packages the update moved',
    run: function afterwards() {
      return checkAfterUpdate({
        effects,
        checkEffects,
        before: before.value,
        reports,
        problems,
        startHead,
        prepareRust: cratesFetched,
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
          effects,
          problems,
          ...(releaseRunLock === undefined ? {} : { releaseRunLock, }),
        },);
      },
    },);
  }
  // One notification for the whole run: the groups' problems and the checks' problems together, then what the check
  // pass selected and skipped and when the last full Rust pass ran.
  /**
   Commits that landed on the branch during the run, not made by the update.
   */
  const { landedCommits: landed, } = await historyForReport({
    effects,
    problems,
    startHead,
    updateCommits: reports.map(function commitOf(report,) {
      return report.commit;
    },),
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
   The notice of a check report, empty when the attempt failed.

   @param attempt - the check pass attempt

   @returns the notice text, or the empty string

   @example
   ```ts
   noticeOf(second,);
   ```
   */
  function noticeOf(attempt: typeof second,): string {
    if (attempt.failed) return '';
    /**
     The check report the attempt returned.
     */
    const { value: report, } = attempt;
    return report.notice;
  }
  /**
   What the check pass selected and skipped, empty when it did not run.
   */
  const checkNotice = noticeOf(second,);
  // A notification fires only for the reasons it fires on main; when it fires, it also carries what this check pass
  // selected, skipped and left unknown and when the last full Rust pass ran. A clean night stays silent.
  if (told.length > 0) {
    /**
     Everything the notification carries: the reasons it fires, the commits that landed during the run, then the
     selection notice when there is one.
     */
    const bodyParts = [
      ...told,
      ...landedLines,
      ...(checkNotice === '' ? [] : [checkNotice,]),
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
  };
}
