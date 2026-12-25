/**
 The report of GitHub's push checks after the daily update's commits: which packages turned red on the commits the update
 made, an issue for each, and what GitHub has not checked yet.

 The update runs no build and no test here. The push of its commits starts GitHub's checks, which finish after this run
 has ended, so a run reports what the update's earlier commits came to.

 @module
 */

import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { problemsOf, } from './daily-update-check-outcome-words.ts';
import type {
  AwaitingCommits,
  CheckState,
} from './daily-update-check-state.ts';
import {
  GITHUB_CHECK_IDS,
  type GithubVerdict,
  PUSH_CHECKS_WORKFLOW,
  readGithubVerdicts,
} from './daily-update-github-checks.ts';
import { issuesFor, } from './daily-update-github-issues.ts';
import {
  type Broken,
  judgeCheck,
  type Judged,
} from './daily-update-github-judgment.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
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
 The line of the notice for one check.

 @param verdict - what the check says

 @returns the line

 @example
 ```ts
 noticeLine({ found: false, check: 'rust-lint', reason: 'no run', },);
 ```
 */
function noticeLine(verdict: GithubVerdict,): string {
  if (!verdict.found) return `${verdict.check}: no result (${verdict.reason})`;
  /**
   The commit in the short form the line names.
   */
  const short = verdict.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  return `${verdict.check}: ${verdict.red
    .length} red at ${short}`;
}

/**
 What each check waits for after this run: what it still waited for, then this run's commits.

 @param awaiting - what each check waited for before this run

 @param unsettled - the checks that still have no result of it

 @param made - the commits this run made

 @param headBefore - the commit this run started at

 @returns the waiting commits by check, with no entry for a check that waits for none

 @example
 ```ts
 awaitingAfter({ awaiting: {}, unsettled: [], made: ['b',], headBefore: 'a', },);
 ```
 */
function awaitingAfter({
  awaiting,
  unsettled,
  made,
  headBefore,
}: {
  readonly awaiting: Readonly<Record<string, AwaitingCommits>>;
  readonly unsettled: readonly GithubCheckId[];
  readonly made: readonly string[];
  readonly headBefore: string;
},): Readonly<Record<string, AwaitingCommits>> {
  return Object.fromEntries(GITHUB_CHECK_IDS.flatMap(function waiting(check: GithubCheckId,): readonly (readonly [
    string,
    AwaitingCommits,
  ])[] {
    /**
     What the check keeps waiting for.
     */
    const kept = unsettled.includes(check,) ? awaiting[check] : undefined;
    /**
     The kept commits, then this run's.
     */
    const commits = [
      ...kept?.commits ?? [],
      ...made,
    ];
    return commits.length === 0 ? [] : [[
      check,
      {
        before: kept?.before ?? headBefore,
        commits,
      },
    ] as const,];
  },),);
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
}: {
  readonly checkEffects: CheckEffects;
  readonly issues: readonly RenderedIssue[];
},): Promise<readonly PublishOutcome[]> {
  /**
   What came of publishing them.
   */
  const outcomes = await publishIssues({
    gh: checkEffects.gh,
    issues,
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
 Reads GitHub's results, compares them with what an earlier run recorded and publishes an issue for each package that
 turned red on the update's commits.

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
    problems.push(`The record of GitHub's checks could not be read (${state.reason}), so this run records it anew and opens no issue.`,);
  /**
   The commits of earlier runs each check has no result of.
   */
  const awaiting: Readonly<Record<string, AwaitingCommits>> = state.kind === 'present' ? state.awaiting : {};
  /**
   The red packages each check was recorded with.
   */
  const remembered: Readonly<Record<string, readonly string[]>> = state.kind === 'present' ? state.redPackages : {};
  /**
   What each check says now.
   */
  const verdicts = await readGithubVerdicts({
    checkEffects,
    headCommit: await effects.headCommit(),
  },);
  /**
   Each check's judgment.
   */
  const judged = await Promise.all(verdicts.map(async function judge(verdict: GithubVerdict,): Promise<Judged> {
    /**
     What the record holds of this check.
     */
    const [red, waited,] = [
      remembered[verdict.check],
      awaiting[verdict.check],
    ];
    return await judgeCheck({
      checkEffects,
      verdict,
      ...(red === undefined ? {} : { remembered: red, }),
      ...(waited === undefined ? {} : { awaiting: waited, }),
      problems,
    },);
  },),);
  /**
   The commits this run made.
   */
  const made = reports.map(function commitOf(report: GroupReport,): string {
    return report.commit;
  },)
    .filter(function exists(commit: string,): boolean {
      return commit !== '';
    },);
  /**
   The checks that still have no result of an earlier run's commits.
   */
  const unsettled = judged.filter(function waits(one: Judged,): boolean {
    return one.waits && (awaiting[one.check] !== undefined);
  },)
    .map(function checkOf(one: Judged,): GithubCheckId {
      return one.check;
    },);
  if (unsettled.length > 0) {
    /**
     Each waiting check with the newest commit it waits for.
     */
    const named = unsettled.map(function withCommit(check: GithubCheckId,): string {
      return `${check} (${awaiting[check]
        ?.commits
        .at(-1,)
        ?? ''})`;
    },)
      .join(', ',);
    problems.push(`GitHub has no full result yet for the update's commits from: ${named}. A later run reads it; if this repeats, look at the runs of ${PUSH_CHECKS_WORKFLOW} and whether the commit was pushed.`,);
  }
  /**
   Every package that gets an issue.
   */
  const broken = judged.flatMap(function brokenOf(one: Judged,): readonly Broken[] {
    return one.broken;
  },);
  /**
   The issues, check by check, because each check has its own waiting commits.
   */
  const issues = await Promise.all(GITHUB_CHECK_IDS.map(async function issuesOfCheck(check: GithubCheckId,) {
    /**
     The commits this check waited for.
     */
    const waited = awaiting[check];
    /**
     The check's broken packages.
     */
    const ofCheck = broken.filter(function isOfCheck(one: Broken,): boolean {
      return one.check === check;
    },);
    return (waited === undefined) || (ofCheck.length === 0)
      ? []
      : await issuesFor({
        effects,
        checkEffects,
        broken: ofCheck,
        awaiting: waited,
        problems,
      },);
  },),);
  /**
   What came of publishing them.
   */
  const outcomes = await publishOrKeep({
    checkEffects,
    issues: issues.flat(),
  },);
  await checkEffects.writeCheckState({
    kind: 'present',
    redPackages: Object.fromEntries(judged.flatMap(function redOfCheck(one: Judged,): readonly (readonly [
      string,
      readonly string[],
    ])[] {
      return one.red === undefined ? [] : [[
        one.check,
        one.red,
      ] as const,];
    },),),
    awaiting: awaitingAfter({
      awaiting,
      unsettled,
      made,
      headBefore,
    },),
  },);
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
    ...verdicts.map(noticeLine,),
    ...(state.kind === 'present' ? [] : ['There was no earlier record, so the red packages are recorded and no issue is opened for them.',]),
  ].join('\n',);
  effects.log(notice,);
  return {
    newlyRed: broken.map(function redOne(one: Broken,): RedPackage {
      return {
        check: one.check,
        package: one.package,
      };
    },),
    unsettled,
    outcomes,
    notice,
  };
}
