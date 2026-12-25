/**
 The report of GitHub's push checks after the daily update's commits: which packages turned red on the commits the update
 made, an issue for each, and what GitHub has not checked yet.

 The update runs no build and no test here. The push of its commits starts GitHub's checks, which finish after this run
 has ended, so a run reports what the update's earlier commits came to.

 @module
 */

import { movesFor, } from './daily-update-check-moves.ts';
import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { problemsOf, } from './daily-update-check-outcome-words.ts';
import type { AwaitingCommits, } from './daily-update-check-state.ts';
import {
  GITHUB_CHECK_IDS,
  type GithubVerdict,
  packageLinesOf,
  PUSH_CHECKS_WORKFLOW,
  readCheckLog,
  readGithubVerdicts,
} from './daily-update-github-checks.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import { renderIssue, } from './daily-update-issue-text.ts';
import { historyForReport, } from './daily-update-landed-commits.ts';
import {
  pnpmImporterMoves,
  PNPM_LOCK_FILE,
  toolchainMoves,
} from './daily-update-lock-moves.ts';
import type {
  CheckEffects,
  CheckReport,
  GithubCheckId,
  MoveSource,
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
export const WHERE_CHECKS_RUN = `Package checks run on GitHub, in the workflow ${PUSH_CHECKS_WORKFLOW} on the push of each commit to main; this update builds and tests no package on this computer.`;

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
 One red package that gets an issue, with the lines that say why.
 */
type Broken = RedPackage & {
  /**
   The commit the result covers.
   */
  readonly commit: string;
  /**
   The failing lines of the log.
   */
  readonly lines: readonly string[];
};

/**
 What one check's verdict comes to beside the record of the run before.
 */
type Judged = {
  /**
   The packages to remember as red, absent when the check has no result and none was remembered.
   */
  readonly red?: readonly string[];
  /**
   The packages that get an issue.
   */
  readonly broken: readonly Broken[];
  /**
   Whether a later run must look at the waiting commits again for this check.
   */
  readonly waits: boolean;
};

/**
 Judges one check: which red packages are new since the record and turned red on a tree that holds the update's commits.

 A package the job had no time left to start is red on GitHub without having been looked at; it is neither remembered nor
 reported, so a later run judges it. A package whose build cannot run on GitHub's runner is remembered and not reported,
 because no result of it says anything about the update.

 @param checkEffects - the outside world of the report

 @param verdict - what the check says

 @param remembered - the red packages of the record, absent when it holds none of this check

 @param awaiting - the update's commits this check has no result of, absent when none waits

 @param problems - where problems for the owner are collected

 @returns the red packages to remember, the ones to report, and whether to look again

 @example
 ```ts
 const judged = await judgeCheck({ checkEffects, verdict, remembered: [], awaiting, problems: [], },);
 ```
 */
async function judgeCheck({
  checkEffects,
  verdict,
  remembered,
  awaiting,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly verdict: GithubVerdict;
  readonly remembered: readonly string[] | undefined;
  readonly awaiting: AwaitingCommits | undefined;
  readonly problems: string[];
},): Promise<Judged> {
  /**
   The answer when nothing new was learned: keep what was remembered.
   */
  const unchanged: Judged = {
    ...(remembered === undefined ? {} : { red: remembered, }),
    broken: [],
    waits: awaiting !== undefined,
  };
  if (!verdict.found) return unchanged;
  /**
   Whether the result covers every commit that waits.
   */
  const covers = (awaiting === undefined) || await checkEffects.isAncestor({
    ancestor: awaiting.commits
      .at(-1,) ?? '',
    descendant: verdict.commit,
  },);
  /**
   Whether the result is of a tree that holds any of the waiting commits, so a new red one can be the update's.
   */
  const afterTheUpdate = (awaiting !== undefined) && await checkEffects.isAncestor({
    ancestor: awaiting.commits[0] ?? '',
    descendant: verdict.commit,
  },);
  /**
   The red packages that were not red before.
   */
  const candidates = afterTheUpdate && (remembered !== undefined)
    ? verdict.red
      .filter(function isNew(folder: string,): boolean {
        return !remembered.includes(folder,);
      },)
    : [];
  if (candidates.length === 0) {
    return {
      red: verdict.red,
      broken: [],
      waits: !covers,
    };
  }
  try {
    /**
     The log of the job that wrote the record.
     */
    const log = await readCheckLog({
      checkEffects,
      check: verdict.check,
      commit: verdict.commit,
    },);
    /**
     Each new red package with what the log says of it.
     */
    const read = candidates.map(function linesOf(folder: string,) {
      return {
        folder,
        ...packageLinesOf({
          log,
          folder,
        },),
      };
    },);
    /**
     The packages the job had no time left to start.
     */
    const outOfTime = new Set(read.filter(function unstarted(one,): boolean {
      return one.outOfTime;
    },)
      .map(function folderOf({ folder, },): string {
        return folder;
      },),);
    return {
      red: verdict.red
        .filter(function wasStarted(folder: string,): boolean {
          return !outOfTime.has(folder,);
        },),
      broken: read.filter(function wasChecked(one,): boolean {
        return (!one.outOfTime) && (!one.cannotBuild);
      },)
        .map(function brokenOne({
          folder,
          lines,
        },): Broken {
          return {
            check: verdict.check,
            package: folder,
            commit: verdict.commit,
            lines,
          };
        },),
      waits: (!covers) || (outOfTime.size > 0),
    };
  }
  catch (error) {
    problems.push(`The log of GitHub's ${verdict.check} check could not be read, so its new red packages wait for the next run: ${String(error,)}`,);
    return {
      ...unchanged,
      waits: true,
    };
  }
}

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
  return verdict.found
    ? `${verdict.check}: ${verdict.red
      .length} red at ${verdict.commit
        .slice(
        0,
        SHORT_COMMIT_LENGTH,
      )}`
    : `${verdict.check}: no result (${verdict.reason})`;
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
  const state = await checkEffects.readCheckState();
  if (state.kind === 'unreadable')
    problems.push(`The record of GitHub's checks could not be read (${state.reason}), so this run records it anew and opens no issue.`,);
  /**
   The commits of earlier runs each check has no result of.
   */
  const awaiting: Readonly<Record<string, AwaitingCommits>> = state.kind === 'present' ? state.awaiting : {};
  /**
   What each check says now.
   */
  const verdicts = await readGithubVerdicts({
    checkEffects,
    headCommit: await effects.headCommit(),
  },);
  /**
   Each check's judgment, in the order of the verdicts.
   */
  const judged = await Promise.all(verdicts.map(async function judge(verdict,) {
    return await judgeCheck({
      checkEffects,
      verdict,
      remembered: state.kind === 'present' ? state.redPackages[verdict.check] : undefined,
      awaiting: awaiting[verdict.check],
      problems,
    },);
  },),);
  /**
   The commits this run made.
   */
  const made = reports.map(function commitOf(report,) {
    return report.commit;
  },)
    .filter(function exists(commit,) {
      return commit !== '';
    },);
  /**
   The checks that still have no result of an earlier run's commits.
   */
  const unsettled: readonly GithubCheckId[] = GITHUB_CHECK_IDS.filter(function waits(
    check,
    at,
  ): boolean {
    return (awaiting[check] !== undefined) && (judged[at]?.waits ?? false);
  },);
  /**
   What each check waits for after this run: what it still waited for, then this run's commits.
   */
  const nextAwaiting = Object.fromEntries(GITHUB_CHECK_IDS.flatMap(function waiting(check,) {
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
  if (unsettled.length > 0) {
    problems.push(`GitHub has no full result yet for the update's commits from: ${unsettled.map(function named(check,) {
      return `${check} (${awaiting[check]?.commits
        .at(-1,) ?? ''})`;
    },)
      .join(', ',)}. A later run reads it; if this repeats, look at the runs of ${PUSH_CHECKS_WORKFLOW} and whether the commit was pushed.`,);
  }
  /**
   Every package that gets an issue.
   */
  const broken = judged.flatMap(function brokenOf(one,) {
    return one.broken;
  },);
  /**
   The issues, check by check, because each check has its own waiting commits.
   */
  const issues = (await Promise.all(GITHUB_CHECK_IDS.map(async function issuesOfCheck(check,) {
    /**
     The commits this check waited for.
     */
    const waited = awaiting[check];
    /**
     The check's broken packages.
     */
    const ofCheck = broken.filter(function isOfCheck(one,) {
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
  },),)).flat();
  /**
   What came of publishing them.
   */
  const outcomes = await publishIssues({
    gh: checkEffects.gh,
    issues,
  },);
  /**
   Issues that could not be published, which wait for the next run.
   */
  const failed = outcomes.filter(function didFail(outcome,) {
    return outcome.action === 'failed';
  },);
  if (failed.length > 0) {
    await checkEffects.writePendingIssues(oneIssuePerMarker([
      ...await checkEffects.readPendingIssues(),
      ...failed.map(function issueOf(outcome,) {
        return outcome.issue;
      },),
    ],),);
  }
  await checkEffects.writeCheckState({
    kind: 'present',
    redPackages: Object.fromEntries(GITHUB_CHECK_IDS.flatMap(function remembered(
      check,
      at,
    ) {
      /**
       The red packages of this check.
       */
      const red = judged[at]?.red;
      return red === undefined ? [] : [[
        check,
        red,
      ] as const,];
    },),),
    awaiting: nextAwaiting,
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
    newlyRed: broken.map(function redOne({
      check,
      package: folder,
    },): RedPackage {
      return {
        check,
        package: folder,
      };
    },),
    unsettled,
    outcomes,
    notice,
  };
}

/**
 Writes the issue of each package one check found broken.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the report

 @param broken - the packages, all of one check

 @param awaiting - the update's commits that check had no result of

 @param problems - where problems for the owner are collected

 @returns the issues

 @example
 ```ts
 const issues = await issuesFor({ effects, checkEffects, broken: [], awaiting, problems: [], },);
 ```
 */
async function issuesFor({
  effects,
  checkEffects,
  broken,
  awaiting,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly broken: readonly Broken[];
  readonly awaiting: AwaitingCommits;
  readonly problems: string[];
},): Promise<readonly RenderedIssue[]> {
  /**
   The commits the moves are read between.
   */
  const commits = {
    before: awaiting.before,
    after: awaiting.commits
      .at(-1,) ?? awaiting.before,
  };
  /**
   How the repository's toolchain lock moved; the machine-global toolchain is not on GitHub.
   */
  const toolchain = await toolchainMoves({
    checkEffects,
    commits,
    externalBefore: new Map(),
    externalAfter: new Map(),
  },);
  /**
   How the repository root's own dependencies moved, the compiler and the linter among them.
   */
  const root: MoveSource = {
    source: `${PNPM_LOCK_FILE} root importer`,
    moves: pnpmImporterMoves({
      before: await checkEffects.fileAt({
        commit: commits.before,
        path: PNPM_LOCK_FILE,
      },),
      after: await checkEffects.fileAt({
        commit: commits.after,
        path: PNPM_LOCK_FILE,
      },),
      importer: '.',
    },),
  };
  /**
   Commits that landed beside the update's, which can be the cause as well.
   */
  const { landedCommits, historyUnavailable, } = await historyForReport({
    effects,
    problems,
    startHead: commits.before,
    updateCommits: awaiting.commits,
  },);
  return await Promise.all(broken.map(async function issueFor(one,) {
    return renderIssue({
      check: one.check,
      package: one.package,
      resultCommit: one.commit,
      logLines: one.lines,
      updateCommits: awaiting.commits,
      baselineCommit: commits.before,
      landedCommits,
      historyUnavailable,
      moves: await movesFor({
        checkEffects,
        check: one.check,
        package: one.package,
        commits,
        shared: [
          ...toolchain,
          ...(one.check === 'rust-lint' ? [] : [root,]),
        ].filter(function hasMoves(source,) {
          return source.moves
            .length > 0;
        },),
      },),
    },);
  },),);
}
