/**
 The check pass of the daily update after its commits: only the checks the update moved, the packages that depend on
 them, the packages on the recorded failed list and the weekly full Rust pass run, each newly red check gets an issue,
 and what could not be told is listed for the owner.

 @module
 */

import { CHECK_PASS_DEADLINE_MS, } from './daily-update-check-bounds.ts';
import { compareAfterUpdate, } from './daily-update-check-failed-packages.ts';
import {
  selectChecksForUpdate,
} from './daily-update-check-selection.ts';
import {
  logSelection,
  selectionNotice,
} from './daily-update-check-selection-notice.ts';
import { readExternal, } from './daily-update-check-before-update.ts';
import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { runChecks, } from './daily-update-check-run.ts';
import { fetchChangedCargoLocks, } from './daily-update-fetch-changed-cargo-locks.ts';
import { forkTestComparisons, } from './daily-update-fork-test-issues.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import { movesFor, } from './daily-update-check-moves.ts';
import { linterMoveComparisons, } from './daily-update-linter-move.ts';
import { renderIssue, } from './daily-update-issue-text.ts';
import { toolchainMoves, } from './daily-update-lock-moves.ts';
import type {
  BeforeUpdate,
  CheckComparison,
  CheckEffects,
  CheckReport,
  CheckResult,
  CheckVerdict,
  FirstError,
  PublishOutcome,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Unknown checks named in the notification; the journal lists all of them.
 The desktop shows the first thousand characters of a notification, which fits this many lines of the form
 `package task: reason`.
 */
export const LISTED_UNKNOWN_CHECKS = 8;

/**
 The report of a run that did not compare anything.
 */
export const NO_CHECK_REPORT: CheckReport = {
  ran: false,
  fullPass: false,
  selected: [],
  skipped: [],
  rustFullPass: false,
  lastFullRustPassAtBefore: '',
  lastFullRustPassAt: '',
  notice: '',
  comparisons: [],
  newlyRed: [],
  alreadyRed: [],
  unknown: [],
  recovered: [],
  outcomes: [],
};

/**
 First error to show for a check that did not pass, with a stand-in when it printed no error line.

 @param result - the failed or stopped result

 @returns the error

 @example
 ```ts
 const error = errorOf(result,);
 ```
 */
export function errorOf(result: CheckResult,): FirstError {
  if (result.firstError !== undefined)
    return result.firstError;
  /**
   The bounded tail of the check's own output, empty when none was kept.
   */
  const outputTail = result.outputTail ?? '';
  if (outputTail !== '') {
    return {
      code: '',
      message: 'the check failed without printing a line that starts with error',
      excerpt: outputTail,
    };
  }
  return {
    code: '',
    message: 'the check failed without printing a line that starts with error',
    excerpt: 'the check failed without printing a line that starts with error; run the command below for its output',
  };
}

/**
 Issues named one per line in the notification; the journal names them all.
 The desktop shows the first thousand characters of a notification, which fits this many lines of the form
 `package: check fails after the daily update (code): issue opened (address)`.
 */
export const LISTED_ISSUE_LINES = 5;

/**
 The issue number written as `#N`, or nothing when there is none.

 @param issueNumber - the number, absent when unknown

 @returns the words

 @example
 ```ts
 numberWords(7,); // '#7'
 ```
 */
export function numberWords(issueNumber?: number,): string {
  return issueNumber === undefined ? '' : `#${issueNumber}`;
}

/**
 Words that say what became of one issue, with where to find it.

 @param outcome - what came of publishing it

 @returns the words

 @example
 ```ts
 const words = outcomeWords(outcome,);
 ```
 */
export function outcomeWords(outcome: PublishOutcome,): string {
  if (outcome.action === 'failed')
    return `the issue could not be published and is kept for the next run (${outcome.reason})`;
  /**
   Where the issue is: its address when `gh` printed one, otherwise its number.
   */
  const where = (outcome.address ?? '') !== '' ? outcome.address : numberWords(outcome.issueNumber,);
  return `${outcome.action === 'created' ? 'issue opened' : 'comment added'}${where === '' ? '' : ` (${where})`}`;
}

/**
 Writes what the owner is told about the issues and the checks that could not be compared: one text for all issues and
 one for all unknown checks, however many packages there are.

 @param comparisons - every check compared

 @param outcomes - what came of publishing the issues

 @returns the texts to tell, none when there is nothing to tell

 @example
 ```ts
 const told = problemsOf({ comparisons, outcomes, },);
 ```
 */
export function problemsOf({
  comparisons,
  outcomes,
}: {
  readonly comparisons: readonly CheckComparison[];
  readonly outcomes: readonly PublishOutcome[];
},): readonly string[] {
  /**
   Checks whose result was not a clear pass or fail.
   */
  const unknown = comparisons.filter(function isUnknown(comparison,) {
    return comparison.verdict === 'unknown';
  },);
  /**
   The text for the issues.
   */
  const issuesText = outcomes.length === 0 ? [] : [
    [
      `${outcomes.length} ${outcomes.length === 1 ? 'package' : 'packages'} broke in the update; the issues:`,
      ...outcomes.slice(
        0,
        LISTED_ISSUE_LINES,
      )
        .map(function lineOf(outcome,) {
          return `${outcome.issue
            .title}: ${outcomeWords(outcome,)}`;
        },),
      ...outcomes.length > LISTED_ISSUE_LINES
        ? [`and ${outcomes.length - LISTED_ISSUE_LINES} more; the journal lists them all.`,]
        : [],
    ].join('\n',),
  ];
  /**
   The text for the checks that could not be compared.
   */
  const unknownText = unknown.length === 0 ? [] : [
    [
      `${unknown.length} package checks could not be compared across the update, so no issue was opened for them:`,
      ...unknown.slice(
        0,
        LISTED_UNKNOWN_CHECKS,
      )
        .map(function lineOf(comparison,) {
          return `${comparison.check
            .package} ${comparison.check
              .task}: ${comparison.reason}`;
        },),
      ...unknown.length > LISTED_UNKNOWN_CHECKS
        ? [`and ${unknown.length - LISTED_UNKNOWN_CHECKS} more; the journal lists them all.`,]
        : [],
    ].join('\n',),
  ];
  return [
    ...issuesText,
    ...unknownText,
  ];
}

/**
 Checks what the update moved after it commits, compares against the recorded failed packages and publishes an issue for
 each newly red check.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was read before the update

 @param reports - what the groups did

 @param problems - where problems for the owner are collected

 @returns what the checks found

 @example
 ```ts
 const report = await checkAfterUpdate({ effects, checkEffects, before, reports, problems: [], },);
 ```
 */
export async function checkAfterUpdate({
  effects,
  checkEffects,
  before,
  reports,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
},): Promise<CheckReport> {
  /**
   Commits the update made.
   */
  const updateCommits = reports.map(function commitOf(report,) {
    return report.commit;
  },)
    .filter(function exists(commit,) {
      return commit !== '';
    },);
  /**
   Last commit of the update, where the repository's own locks are read.
   */
  const commits = {
    before: before.headBefore,
    after: updateCommits.at(-1,) ?? before.headBefore,
  };
  /**
   Files outside the repository, as they are after.
   */
  const externalAfter = await readExternal({
    effects,
    paths: [...before.externalBefore
      .keys(),],
  },);
  /**
   How the toolchain locks moved, used in issue text.
   */
  const shared = await toolchainMoves({
    checkEffects,
    commits,
    externalBefore: before.externalBefore,
    externalAfter,
  },);
  /**
   ISO 8601 wall-clock time of this run.
   */
  const nowIso = new Date(checkEffects.wallNow(),).toISOString();
  /**
   What this run selects and why.
   */
  const selection = await selectChecksForUpdate({
    checks: before.checks,
    checkEffects,
    state: before.checkState,
    commits,
    nowIso,
  },);
  logSelection({
    effects,
    selection,
  },);
  /**
   What the report holds whatever the run does with the selected checks.
   */
  const reportBase = {
    fullPass: selection.fullPass,
    selected: selection.selected,
    skipped: selection.skipped,
    rustFullPass: selection.rustFullPass,
    lastFullRustPassAtBefore: selection.lastFullRustPassAtBefore,
    lastFullRustPassAt: selection.lastFullRustPassAt,
    notice: selectionNotice(selection,),
  } as const;
  /**
   The checks this run selected.
   */
  const { selectedChecks, } = selection;
  if (selectedChecks.length === 0)
    effects.log('no package check is selected, so the main check pass runs nothing',);
  /**
   Results of the selected checks, none when the run selected none.
   */
  const results = selectedChecks.length === 0 ? [] : await runChecks({
    effects: checkEffects,
    checks: selectedChecks,
    prepareRust: function prepareRust() {
      return fetchChangedCargoLocks({
        checks: selection.selectedChecks,
        reports,
        effects,
        problems,
      },);
    },
    deadlineAt: checkEffects.now() + CHECK_PASS_DEADLINE_MS,
    log: effects.log,
  },);
  /**
   Comparisons against the failed list and the failed list for the next run.
   */
  const priorState = before.checkState;
  /**
   The failed packages recorded before this run.
   */
  const failedBefore = priorState.kind === 'present' ? priorState.failedPackages : [];
  /**
   This run's comparisons and the failed list for the next run.
   */
  const compared = compareAfterUpdate({
    results,
    failedPackages: failedBefore,
  },);
  if ((selection.fullPass) || (selectedChecks.length > 0)) {
    try {
      await checkEffects.writeCheckState({
        failedPackages: compared.failedPackages,
        lastFullRustPassAt: selection.lastFullRustPassAt,
      },);
    }
    catch (error) {
      effects.log(`the check state could not be written: ${String(error,)}`,);
      problems.push(`The check state could not be written: ${String(error,)}`,);
    }
  }
  /**
   Every check compared across the update, the moved-original fuzz suites last.
   */
  const comparisons: readonly CheckComparison[] = [
    ...compared.comparisons,
    ...await forkTestComparisons({
      effects,
      checkEffects,
      before,
      reports,
      problems,
    },),
    ...await linterMoveComparisons({
      effects,
      checkEffects,
      before,
      reports,
      problems,
    },),
  ];
  /**
   Comparisons with a verdict.

   @param verdict - the verdict

   @returns the comparisons that have it
   */
  function withVerdict(verdict: CheckVerdict,): readonly CheckComparison[] {
    return comparisons.filter(function has(comparison,) {
      return comparison.verdict === verdict;
    },);
  }
  // The journal names every unknown check and its cause on every run, whether a notification fires or not.
  for (const comparison of withVerdict('unknown',)) {
    /**
     The check that could not be judged.
     */
    const { check, } = comparison;
    /**
     The package folder of that check.
     */
    const { package: checkPackage, } = check;
    /**
     The task name of that check.
     */
    const { task: checkTask, } = check;
    effects.log(`unknown check ${checkPackage} ${checkTask}: ${comparison.reason}`,);
  }
  /**
   The issue for each newly red check.
   */
  const issues = await Promise.all(withVerdict('newly-red',)
    .map(async function issueFor(comparison,) {
      /**
       The check's result after the update.
       */
      const { after, } = comparison;
      return renderIssue({
        check: comparison.check,
        firstError: errorOf(after,),
        updateCommits,
        baselineCommit: before.headBefore,
        buildFailed: after.status === 'build-failed',
        moves: await movesFor({
          checkEffects,
          check: comparison.check,
          commits,
          shared,
        },),
      },);
    },),);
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
  for (const outcome of outcomes) {
    effects.log(
      `issue ${outcome.issue
        .title}: ${outcome.action}${
        outcome.issueNumber === undefined ? '' : ` #${outcome.issueNumber}`
      }${outcome.reason === '' ? '' : ` (${outcome.reason})`}`,
    );
  }
  problems.push(...problemsOf({
    comparisons,
    outcomes,
  },),);
  return {
    ran: (selectedChecks.length > 0) || (comparisons.length > 0),
    ...reportBase,
    comparisons,
    newlyRed: withVerdict('newly-red',),
    alreadyRed: withVerdict('already-red',),
    unknown: withVerdict('unknown',),
    recovered: withVerdict('recovered',),
    outcomes,
  };
}
