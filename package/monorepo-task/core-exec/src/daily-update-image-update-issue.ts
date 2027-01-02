/**
 Opens one issue for a backend whose image update unit failed, or comments on
 its open issue, naming the failure lines the mvm update printed.

 The memory of a failed image update lives in the tracker: a run searches the
 open reports for the phrase every report carries, finds the one whose hidden
 marker names the same backend, and comments on it instead of opening a second
 issue.

 @module
 */

import { homedir, } from 'node:os';

import { maskGcloudText, } from '@monochromatic-dev/mvm-cli/ts/backend/gcloud-command-masking.ts';

import { outcomeWords, } from './daily-update-check-outcome-words.ts';
import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import type { ImageKeepingBackend, } from './daily-update-image-machine-probe.ts';
import {
  type ImageUpdateFailureRecord,
  imageUpdateFailureProblem,
} from './daily-update-image-update-failures.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import {
  fenceAround,
  REPORT_LABEL,
  REPORT_SEARCH_PHRASE,
} from './daily-update-issue-text.ts';
import type {
  CheckEffects,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

//region The issue

/**
 Masks provider identifiers in one failure line and shows the home folder as
 `~`.

 @param line - failure line the update printed

 @returns the line safe to publish

 @example
 ```ts
 issueFailureLine('mvm: renewing alpine failed: /home/me/.cache/mvm: ERROR in projects/blue-example-project');
 ```
 */
function issueFailureLine(line: string,): string {
  /**
   Masked line, before the home folder is shortened.
   */
  const masked = maskGcloudText({ text: line, },);
  /**
   Home folder of the person reading the issue.
   */
  const home = homedir();
  if (home.length <= 1)
    return masked;
  return masked.split(`${home}/`,)
    .join('~/',);
}

/**
 The hidden line that names the backend of the failed image update, which a
 later night searches the open reports for.

 @param backend - backend whose update failed

 @returns the marker

 @example
 ```ts
 imageUpdateIssueMarker({ backend: 'libvirt', });
 ```
 */
export function imageUpdateIssueMarker({ backend, }: { readonly backend: string; },): string {
  return `<!-- toolchain-daily-update mvm-image-update backend=${backend} -->`;
}

/**
 Writes the issue for a backend whose image update unit failed.

 @param backend - backend whose update failed

 @param record - the failure record its unit wrote

 @returns the title, body, comment and labels

 @example
 ```ts
 const issue = renderImageUpdateIssue({ backend: 'libvirt', record, });
 ```
 */
export function renderImageUpdateIssue({
  backend,
  record,
}: {
  readonly backend: ImageKeepingBackend;
  readonly record: ImageUpdateFailureRecord;
},): RenderedIssue {
  /**
   The hidden line later runs search for.
   */
  const marker = imageUpdateIssueMarker({ backend, },);
  /**
   The failure lines the update printed, masked for a public issue.
   */
  const lines = (record.failureLines ?? []).map(issueFailureLine,);
  /**
   Text the issue quotes, or that the run printed no line.
   */
  const excerpt = lines.length === 0
    ? 'That run printed no line for an image.'
    : lines.join('\n',);
  /**
   A fence no line of the excerpt can close.
   */
  const fence = fenceAround(excerpt,);
  /**
   Sentence saying when and how the unit failed and how to read its journal.
   */
  const problem = imageUpdateFailureProblem({
    backend,
    record: record.failureLines === undefined ? record : { ...record, failureLines: lines, },
  },);
  /**
   Lines of the body.
   */
  const body = [
    `The daily update could not renew one or more images of the \`${backend}\` backend: its mvm image update failed, and every other image had its turn.`,
    '',
    problem,
    '',
    '## Which image failed and why, in the words of the failing command',
    '',
    `${fence}text`,
    excerpt,
    fence,
    '',
    'The next night\'s daily update runs the image update again and tries the failed images again.',
    '',
    `This is a ${REPORT_SEARCH_PHRASE}. The first night this image update fails opens this issue, and a later night adds a comment to it.`,
    '',
    marker,
  ].join('\n',);
  /**
   Text of the comment for a night that fails the same backend again.
   */
  const comment = [
    `The mvm image update of the \`${backend}\` backend failed again.`,
    '',
    problem,
    '',
    `${fence}text`,
    excerpt,
    fence,
    '',
    'The next night\'s daily update runs the image update again.',
    '',
    'This is the first night\'s issue, so no second one was opened.',
  ].join('\n',);
  return {
    marker,
    title: `daily update failed to renew mvm images: ${backend}`,
    body,
    comment,
    labels: [REPORT_LABEL,],
  };
}

//endregion The issue

//region Publishing one night's failures

/**
 Opens an issue for each backend whose earlier image update failed, or comments
 on its open issue, and tells the owner what became of it.

 @param checkEffects - the outside world of the checks, for `gh` and the issues an earlier run kept

 @param effects - the outside world of the update, for the journal

 @param failures - the failure records read, each with its backend

 @param problems - where the owner's lines are collected

 @example
 ```ts
 await reportImageUpdateFailures({ checkEffects, effects, failures, problems, });
 ```
 */
export async function reportImageUpdateFailures({
  checkEffects,
  effects,
  failures,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly effects: DailyUpdateEffects;
  readonly failures: readonly {
    readonly backend: ImageKeepingBackend;
    readonly record: ImageUpdateFailureRecord
  }[];
  readonly problems: string[];
},): Promise<void> {
  /**
   The issue for each failed backend.
   */
  const issues = failures.map(function issueOf(entry,) {
    return renderImageUpdateIssue(entry,);
  },);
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
      `mvm image update issue ${outcome.issue
        .title}: ${outcome.action}${
        outcome.issueNumber === undefined ? '' : ` #${outcome.issueNumber}`
      }${outcome.reason === '' ? '' : ` (${outcome.reason})`}`,
    );
    problems.push(`${outcome.issue
      .title}: ${outcomeWords(outcome,)}`,);
  }
}

//endregion Publishing one night's failures
