/**
 What the daily update tells the owner about the issues a check pass opened and the checks that could not be compared.

 @module
 */

import type {
  CheckComparison,
  PublishOutcome,
} from './daily-update-package-check-types.ts';

/**
 Unknown checks named in the notification; the journal lists all of them.
 The desktop shows the first thousand characters of a notification, which fits this many lines of the form
 `package task: reason`.
 */
export const LISTED_UNKNOWN_CHECKS = 8;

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
