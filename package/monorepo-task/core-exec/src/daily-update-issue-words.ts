/**
 The words the daily update writes about one issue's number and what became of publishing it.

 @module
 */

import type { PublishOutcome, } from './daily-update-package-check-types.ts';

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
