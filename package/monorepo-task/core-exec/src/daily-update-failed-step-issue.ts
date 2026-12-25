/**
 Opens one issue for a daily update step that failed on a command, or comments on its open issue, naming the step, its
 command, its exit status and the last lines of its output.

 The memory of a failed step lives in the tracker, as a failed check's does: a run searches the open reports for the
 phrase every report carries, finds the one whose hidden marker names the same group and step, and comments on it
 instead of opening a second issue.

 @module
 */

import { outcomeWords, } from './daily-update-check-outcome-words.ts';
import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import {
  REPORT_LABEL,
  REPORT_SEARCH_PHRASE,
} from './daily-update-issue-text.ts';
import type {
  CheckEffects,
  PublishOutcome,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  FailedStep,
  GroupReport,
} from './daily-update-run-types.ts';

//region The issue

/**
 The hidden line that names the failed step, which a later run searches the open reports for.

 @param groupName - the group the step belongs to

 @param stepName - the failed step's name

 @returns the marker

 @example
 ```ts
 failedStepMarker({ groupName: 'dependency locks', stepName: 'update the pnpm lock', });
 ```
 */
export function failedStepMarker({
  groupName,
  stepName,
}: {
  readonly groupName: string;
  readonly stepName: string;
},): string {
  return `<!-- toolchain-daily-update failed-step group=${groupName} step=${stepName} -->`;
}

/**
 Words for how the failed command ended.

 @param failedStep - the failed step

 @returns the exit status or time bound, with the status

 @example
 ```ts
 failedStepEnding(failedStep); // 'exited with status 1'
 ```
 */
export function failedStepEnding(failedStep: FailedStep,): string {
  if (failedStep.timedOut)
    return `ran past its time bound and was stopped (exit status ${failedStep.exitCode})`;
  return `exited with status ${failedStep.exitCode}`;
}

/**
 Writes the issue for one failed step of the daily update.

 @param failedStep - the failed step

 @returns the title, body, comment and labels

 @example
 ```ts
 const issue = renderFailedStepIssue(failedStep,);
 ```
 */
export function renderFailedStepIssue(failedStep: FailedStep,): RenderedIssue {
  /**
   The hidden line later runs search for.
   */
  const marker = failedStepMarker({
    groupName: failedStep.groupName,
    stepName: failedStep.stepName,
  },);
  /**
   How the command ended.
   */
  const ending = failedStepEnding(failedStep,);
  /**
   Lines of the body.
   */
  const body = [
    `The daily update's step \`${failedStep.stepName}\` of group \`${failedStep.groupName}\` failed on a command:`,
    '',
    '## Failed command',
    '',
    `\`${failedStep.commandLabel}\``,
    '',
    `- Exit status: ${ending}.`,
    '- Last lines of its output:',
    '',
    '```text',
    failedStep.outputTail,
    '```',
    '',
    'The update keeps the commits the other groups made; this issue is the fix-forward report.',
    '',
    `This is a ${REPORT_SEARCH_PHRASE}. The first night this step fails opens it, and a later night adds a comment to it.`,
    '',
    marker,
  ].join('\n',);
  /**
   Text of the comment for a night that fails the same step again.
   */
  const comment = [
    `The daily update's step \`${failedStep.stepName}\` of group \`${failedStep.groupName}\` failed again on a command.`,
    '',
    `- Command: \`${failedStep.commandLabel}\`.`,
    `- Exit status: ${ending}.`,
    '- Last lines of its output:',
    '',
    '```text',
    failedStep.outputTail,
    '```',
    '',
    'This is the first night\'s issue, so no second one was opened.',
  ].join('\n',);
  return {
    marker,
    title: `daily update failed step: ${failedStep.groupName}: ${failedStep.stepName}`,
    body,
    comment,
    labels: [REPORT_LABEL,],
  };
}

//endregion The issue

//region Publishing one night's failures

/**
 Every failed step the night's group reports, in the order the groups ran.

 @param reports - what the groups did

 @returns the failed steps
 */
function failedStepsOfReports(reports: readonly GroupReport[],): readonly FailedStep[] {
  return reports.flatMap(function stepsOf(report,) {
    return report.failedSteps;
  },);
}

/**
 Opens an issue for each step this night failed, or comments on its open issue, and tells the owner what became of it.

 @param effects - the outside world of the update, for the journal

 @param checkEffects - the outside world of the checks, for `gh` and the issues an earlier run kept

 @param reports - what the groups did

 @param problems - where the owner's lines are collected

 @returns what became of each issue, in order; empty when no step failed

 @example
 ```ts
 const outcomes = await reportFailedSteps({ effects, checkEffects, reports, problems, },);
 ```
 */
export async function reportFailedSteps({
  effects,
  checkEffects,
  reports,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
},): Promise<readonly PublishOutcome[]> {
  /**
   Every failed step the night reported.
   */
  const failedSteps = failedStepsOfReports(reports,);
  if (failedSteps.length === 0)
    return [];
  effects.log(`reporting ${failedSteps.length} failed step(s) as issue(s)`,);
  /**
   The issue for each failed step.
   */
  const issues = failedSteps
    .map(renderFailedStepIssue,);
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
      `failed step issue ${outcome.issue
        .title}: ${outcome.action}${
        outcome.issueNumber === undefined ? '' : ` #${outcome.issueNumber}`
      }${outcome.reason === '' ? '' : ` (${outcome.reason})`}`,
    );
    problems.push(
      `${outcome.issue
        .title}: ${outcomeWords(outcome,)}`,
    );
  }
  return outcomes;
}

//endregion Publishing one night's failures
