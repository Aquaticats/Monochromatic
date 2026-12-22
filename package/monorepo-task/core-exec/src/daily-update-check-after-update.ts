/**
 The check pass of the daily update after its commits: only the checks the update moved, the packages that depend on
 them, the packages on the recorded failed list and the weekly full Rust pass run, each newly red check gets an issue,
 and what could not be told is listed for the owner.

 @module
 */

import { isHexText, } from './fetch-rust-dependencies-lock-file.ts';
import { isDigits, } from './daily-update-first-error.ts';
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
import {
  landedCommitsLogLines,
  historyForReport,
} from './daily-update-landed-commits.ts';
import { forkTestComparisons, } from './daily-update-fork-test-issues.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import { problemsOf, } from './daily-update-check-outcome-words.ts';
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
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

export {
  LISTED_ISSUE_LINES,
  LISTED_UNKNOWN_CHECKS,
  numberWords,
  outcomeWords,
  problemsOf,
} from './daily-update-check-outcome-words.ts';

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
 A Pants collision can print competing files, beginning with a digest and a byte count.
 The bounded tail can start in the digest, as in the December 22 run of issue 7190.

 @param line - one line kept in the bounded excerpt

 @returns whether the next lines contain file contents
 */
function startsFileDump(line: string,): boolean {
  if (!line.endsWith(':',)) return false;
  /**
   Label Pants prints after each file number.
   */
  const header = 'file digest=';
  /**
   Text separating the digest from the byte count.
   */
  const separator = ' size=';
  /**
   Start of the byte count label in this header candidate.
   */
  const size = line.lastIndexOf(separator,);
  if ((size === -1) || !isDigits(line.slice(
    size + separator.length,
    -1,
  ),)) return false;
  /**
   Position of the label, absent when the retained output starts within the digest.
   */
  const prefix = line.lastIndexOf(
    header,
    size,
  );
  /**
   Full or truncated digest between the labels.
   */
  const digest = line.slice(
    prefix === -1 ? 0 : prefix + header.length,
    size,
  );
  return (digest !== '') && isHexText(digest,);
}

/**
 Leave binary data, undecodable bytes and file contents in the local log.
 A bare output tail may start midway through a file, so do not publish a prefix of such a tail.

 @param text - error field or output tail being considered for publication

 @returns whether publishing this text could copy a file dump
 */
function needsLocalInspection(text: string,): boolean {
  if (text.includes('\0',) || text.includes('\uFFFD',)) return true;
  return text.split('\n',)
    .some(startsFileDump,);
}

/**
 A readable explanation when the tool printed file contents in place of a diagnostic.
 */
const LOCAL_OUTPUT = 'The check printed non-text data or file contents. Inspect the local journal for the original output.';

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
  /**
   An identified diagnostic takes precedence over the unclassified output tail.
   */
  const { firstError, } = result;
  if (firstError !== undefined) {
    if (needsLocalInspection(firstError.message,) || needsLocalInspection(firstError.code,)) {
      return {
        code: needsLocalInspection(firstError.code,) ? '' : firstError.code,
        message: 'the diagnostic contains file data',
        excerpt: LOCAL_OUTPUT,
      };
    }
    if (!needsLocalInspection(firstError.excerpt,)) return firstError;
    /**
     First compiler line, which may still be readable when the continuation holds file contents.
     */
    const [firstLine = '',] = firstError.excerpt.split(
      '\n',
      1,
    );
    return {
      ...firstError,
      excerpt: needsLocalInspection(firstLine,) ? LOCAL_OUTPUT : `${firstLine}\n${LOCAL_OUTPUT}`,
    };
  }
  /**
   The bounded tail of the check's own output, empty when none was kept.
   */
  const outputTail = result.outputTail ?? '';
  if (outputTail !== '') {
    return {
      code: '',
      message: 'the check failed without printing a line that starts with error',
      excerpt: needsLocalInspection(outputTail,) ? LOCAL_OUTPUT : outputTail,
    };
  }
  return {
    code: '',
    message: 'the check failed without printing a line that starts with error',
    excerpt: 'the check failed without printing a line that starts with error; run the command below for its output',
  };
}

/**
 Checks what the update moved after it commits, compares against the recorded failed packages and publishes an issue for
 each newly red check.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was read before the update

 @param reports - what the groups did

 @param problems - where problems for the owner are collected

 @param startHead - commit the run started at, where commits that landed during the run are counted from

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
  startHead = before.headBefore,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
  readonly startHead?: string;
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
   Commits that landed on the branch during the run, not made by the update, read before the issues are written.
   */
  const {
    landedCommits,
    historyUnavailable,
  } = await historyForReport({
    effects,
    problems,
    startHead,
    updateCommits,
  },);
  for (const line of landedCommitsLogLines(landedCommits,))
    effects.log(line,);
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
        landedCommits,
        historyUnavailable,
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
