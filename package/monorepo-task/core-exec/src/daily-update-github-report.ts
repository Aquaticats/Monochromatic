/**
 The report of GitHub's push checks after the daily update's commits: which packages turned red on the commits an earlier
 run made, an issue for each, and what GitHub has not checked yet.

 The update runs no build and no test here. The push of its commits starts GitHub's checks, which finish after this run
 has ended, so a run reports what the update's earlier commits came to.

 @module
 */

import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { problemsOf, } from './daily-update-check-outcome-words.ts';
import type {
  CheckState,
  Waiting,
} from './daily-update-check-state.ts';
import {
  GITHUB_CHECK_IDS,
  listPushRuns,
  type PushCheckRun,
  PUSH_CHECKS_WORKFLOW,
  readRunRecords,
} from './daily-update-github-checks.ts';
import { issuesFor, } from './daily-update-github-issues.ts';
import {
  type Broken,
  judgeWaiting,
  type Judged,
} from './daily-update-github-judgment.ts';
import type { RecordsOfRun, } from './daily-update-github-newest-record.ts';
import {
  closePassingReports,
  openAfterClosing,
} from './daily-update-github-open-reports.ts';
import {
  listOpenReports,
  type OpenReportsRead,
  publishIssues,
} from './daily-update-issue-publish.ts';
import { reportMarkerOf, } from './daily-update-issue-text.ts';
import type {
  CheckEffects,
  CheckReport,
  GithubCheckId,
  PublishOutcome,
  RedPackage,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 What the journal says on every run about where the packages are checked.
 */
export const WHERE_CHECKS_RUN: string = `Package checks run on GitHub, in the workflow ${PUSH_CHECKS_WORKFLOW} on the push of each commit to main; this update builds and tests no package on this computer.`;

/**
 The report of a run that could not read anything.
 */
export const NO_CHECK_REPORT: CheckReport = {
  newlyRed: [],
  unsettled: [],
  outcomes: [],
  notice: WHERE_CHECKS_RUN,
};

/**
 Characters of a commit the notice names.
 */
const SHORT_COMMIT_LENGTH = 11;

/**
 A reader of one run's records that reads each run at most once, so two entries never read one run's jobs twice.

 @param checkEffects - the outside world of the report

 @returns the reader

 @example
 ```ts
 const recordsOf = recordsReaderOf({ checkEffects, },);
 ```
 */
function recordsReaderOf({
  checkEffects,
}: {
  readonly checkEffects: CheckEffects;
},): RecordsOfRun {
  /**
   Each run's records as they are read, by the run's identifier.
   */
  const read = new Map<number, ReturnType<RecordsOfRun>>();
  return async function recordsOfRun(run: PushCheckRun,): ReturnType<RecordsOfRun> {
    /**
     The read an earlier entry asked for, or this one.
     */
    const records = read.get(run.id,) ?? readRunRecords({
      checkEffects,
      run,
    },);
    read.set(
      run.id,
      records,
    );
    return await records;
  };
}

/**
 Judges everything that waits, over one reading of the push runs.

 @param checkEffects - the outside world of the report

 @param waiting - what waits

 @param problems - where problems for the owner are collected

 @returns each entry judged

 @example
 ```ts
 await judgeAll({ checkEffects, waiting: [], problems: [], },);
 ```
 */
async function judgeAll({
  checkEffects,
  waiting,
  runs,
  recordsOf,
  listed,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly waiting: readonly Waiting[];
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly listed: boolean;
  readonly problems: string[];
},): Promise<readonly Judged[]> {
  if (waiting.length === 0) return [];
  if (!listed) {
    return waiting.map(function keep(entry: Waiting,): Judged {
      return {
        waiting: entry,
        broken: [],
        passedLater: [],
        remaining: entry,
      };
    },);
  }
  return await Promise.all(waiting.map(async function judge(entry: Waiting,): Promise<Judged> {
    return await judgeWaiting({
      checkEffects,
      waiting: entry,
      runs,
      recordsOf,
      problems,
    },);
  },),);
}

/**
 The line of the notice for one entry.

 @param judged - the entry judged

 @returns the line

 @example
 ```ts
 noticeLine({ waiting, broken: [], },);
 ```
 */
function noticeLine(judged: Judged,): string {
  /**
   The check and the update's commits.
   */
  const {
    check,
    commits,
  } = judged.waiting;
  /**
   The commit in the short form the line names.
   */
  const short = (commits.at(-1,) ?? '').slice(
    0,
    SHORT_COMMIT_LENGTH,
  );
  return `${check} of the update's commit ${short}: ${judged.broken
    .length} newly red${judged.remaining === undefined ? '' : ', a result still missing'}`;
}

/**
 Publishes the issues and keeps the ones that could not be published for the next run.

 @param checkEffects - the outside world of the report

 @param issues - the issues

 @returns what came of each

 @example
 ```ts
 const outcomes = await publishOrKeep({ checkEffects, issues: [], },);
 ```
 */
async function publishOrKeep({
  checkEffects,
  issues,
  openReports,
}: {
  readonly checkEffects: CheckEffects;
  readonly issues: readonly RenderedIssue[];
  readonly openReports: OpenReportsRead;
},): Promise<readonly PublishOutcome[]> {
  /**
   What came of publishing them.
   */
  const outcomes = await publishIssues({
    gh: checkEffects.gh,
    issues,
    openReports,
  },);
  /**
   Issues that could not be published.
   */
  const failed = outcomes.filter(function didFail(outcome: PublishOutcome,): boolean {
    return outcome.action === 'failed';
  },)
    .map(function issueOf(outcome: PublishOutcome,): RenderedIssue {
      return outcome.issue;
    },);
  if (failed.length > 0) {
    await checkEffects.writePendingIssues(oneIssuePerMarker([
      ...await checkEffects.readPendingIssues(),
      ...failed,
    ],),);
  }
  return outcomes;
}

/**
 Reads the push runs when a waiting entry or an open report needs them, keeping what was waiting when the list fails.

 @param checkEffects - the outside world of the report

 @param needed - whether a waiting entry or an open report needs the runs

 @param problems - where a listing failure is told to the owner

 @returns the runs and whether the listing was read

 @example
 ```ts
 const { runs, listed, } = await pushRunsForNight({ checkEffects, needed: false, problems: [], },);
 ```
 */
async function pushRunsForNight({
  checkEffects,
  needed,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly needed: boolean;
  readonly problems: string[];
},): Promise<{
  readonly runs: readonly PushCheckRun[];
  readonly listed: boolean
}> {
  if (!needed)
    return { runs: [], listed: true, };
  try {
    return {
      runs: await listPushRuns({ checkEffects, },),
      listed: true,
    };
  }
  catch (error) {
    problems.push(`GitHub's push runs could not be listed, so their results are read by the next run: ${String(error,)}`,);
    return { runs: [], listed: false, };
  }
}

/**
 Reads GitHub's results of the update's earlier commits and publishes an issue for each package that turned red on them,
 then records this run's commits for a later one.

 The record is written after the issues are published or kept, so a run that dies in between judges the same results
 again, and an issue that is already open gets a comment instead of a second issue.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the report

 @param reports - what the update's groups did

 @param headBefore - commit the repository was at before the groups ran

 @param problems - where problems for the owner are collected

 @returns what was found

 @example
 ```ts
 const report = await reportGithubChecks({ effects, checkEffects, reports, headBefore, problems: [], },);
 ```
 */
export async function reportGithubChecks({
  effects,
  checkEffects,
  reports,
  headBefore,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly reports: readonly GroupReport[];
  readonly headBefore: string;
  readonly problems: string[];
},): Promise<CheckReport> {
  effects.log(WHERE_CHECKS_RUN,);
  /**
   What an earlier run recorded.
   */
  const state: CheckState = await checkEffects.readCheckState();
  if (state.kind === 'unreadable')
    problems.push(`The record of what waits for GitHub could not be read (${state.reason}), so the results of the update's earlier commits are not read.`,);
  /**
   The open reports as the night found them.
   */
  const open = await listOpenReports({ gh: checkEffects.gh, },);
  /**
   What waits for GitHub from earlier runs.
   */
  const waiting = state.kind === 'present' ? state.waiting : [];
  /**
   The open reports as listed.
   */
  const listedReports = open.reports;
  /**
   Whether an open report names a package and check to close.
   */
  const hasReportsToClose = listedReports.some(function isReport(report,) {
    /**
     The marker the report body carries, if any.
     */
    const marker = reportMarkerOf(report.body,);
    return marker.present;
  },);
  /**
   The push runs, newest first, empty when no waiting entry or report needs them.
   */
  const { runs, listed, } = await pushRunsForNight({
    checkEffects,
    needed: (waiting.length > 0) || hasReportsToClose,
    problems,
  },);
  /**
   Reads one run's records at most once.
   */
  const recordsOf = recordsReaderOf({ checkEffects, },);
  /**
   Each waiting entry judged.
   */
  const judged = await judgeAll({
    checkEffects,
    waiting,
    runs,
    recordsOf,
    listed,
    problems,
  },);
  /**
   The open report issues closed because a newer record passes them.
   */
  const closed: readonly number[] = (listed && hasReportsToClose)
    ? await closePassingReports({
      effects,
      checkEffects,
      open,
      runs,
      recordsOf,
      problems,
    },)
    : [];
  /**
   The entries of earlier runs that still wait.
   */
  const remaining = judged.flatMap(function stillWaits(one: Judged,): readonly Waiting[] {
    return one.remaining === undefined ? [] : [one.remaining,];
  },);
  if (remaining.length > 0) {
    /**
     Each waiting check with the commit it waits for.
     */
    const named = remaining.map(function withCommit({
      check,
      commits,
    }: Waiting,): string {
      return `${check} (${commits.at(-1,) ?? ''})`;
    },)
      .join(', ',);
    problems.push(`GitHub has no full result yet for the update's commits from: ${named}. A later run reads it; if this repeats, look at the runs of ${PUSH_CHECKS_WORKFLOW} and whether the commit was pushed.`,);
  }
  /**
   The issues, entry by entry, because each has its own commits.
   */
  const issues = await Promise.all(judged.map(async function issuesOfEntry(one: Judged,) {
    return await issuesFor({
      checkEffects,
      broken: one.broken,
      waiting: one.waiting,
    },);
  },),);
  /**
   The issues to publish.
   */
  const flatIssues = issues.flat();
  /**
   The open reports still open after the closing step.
   */
  const openReports: OpenReportsRead = {
    reports: openAfterClosing({
      reports: listedReports,
      closed,
    },),
    problem: open.problem,
  };
  if ((open.problem !== '') && (flatIssues.length === 0))
    problems.push(`The open issues of the daily update could not be listed, so none was closed: ${open.problem}`,);
  /**
   What came of publishing them.
   */
  const outcomes = await publishOrKeep({
    checkEffects,
    issues: flatIssues,
    openReports,
  },);
  /**
   The commits this run made.
   */
  const made = reports.map(function commitOf(report: GroupReport,): string {
    return report.commit;
  },)
    .filter(function exists(commit: string,): boolean {
      return commit !== '';
    },);
  await checkEffects.writeCheckState({
    kind: 'present',
    waiting: [
      ...remaining,
      ...made.length === 0 ? [] : GITHUB_CHECK_IDS.map(function waitFor(check: GithubCheckId,): Waiting {
        return {
          check,
          before: headBefore,
          commits: made,
        };
      },),
    ],
  },);
  for (const one of judged) {
    for (const passed of one.passedLater) {
      /**
       The package, check and runs the journal line names.
       */
      const {
        check,
        foundRun,
        package: packageDirectory,
        passedRun,
      } = passed;
      effects.log(`package ${packageDirectory} (${check}) was found red in run ${String(foundRun.id,)} at ${foundRun.headSha} and passed in newer run ${String(passedRun.id,)} at ${passedRun.headSha}, so no issue is opened.`,);
    }
  }
  for (const outcome of outcomes) {
    effects.log(
      `issue ${outcome.issue
        .title}: ${outcome.action}${
        outcome.issueNumber === undefined ? '' : ` #${outcome.issueNumber}`
      }${outcome.reason === '' ? '' : ` (${outcome.reason})`}`,
    );
  }
  problems.push(...problemsOf({ outcomes, },),);
  /**
   Where the checks ran and what they say.
   */
  const notice = [
    WHERE_CHECKS_RUN,
    ...judged.map(noticeLine,),
    ...(judged.length === 0 ? ['No earlier commit of the update waits for a result.',] : []),
  ].join('\n',);
  effects.log(notice,);
  return {
    newlyRed: judged.flatMap(function brokenOf(one: Judged,): readonly RedPackage[] {
      return one.broken
        .map(function redOne(broken: Broken,): RedPackage {
          return {
            check: broken.check,
            package: broken.package,
          };
        },);
    },),
    unsettled: remaining.map(function checkOf({ check, }: Waiting,): GithubCheckId {
      return check;
    },),
    outcomes,
    notice,
  };
}
