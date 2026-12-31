/**
 Link of a workflow run, from what GitHub answered about it or from the repository named on the command line.

 @module
 */

import type { Lookup } from './lookup.ts';
import type { RunOutcome } from './run-outcome.ts';

/**
 Link of a run, from its answer or the named repository.

 @param outcome - what the run says about itself

 @param repo - repository named on the command line, when one was

 @param runId - numeric run identifier

 @returns the link, or an empty text when neither names one

 @example
 ```ts
 runLinkOf({ outcome, repo: 'o/r', runId: '77' });
 ```
 */
export function runLinkOf({
  outcome,
  repo,
  runId,
}: {
  readonly outcome: Lookup<RunOutcome>;
  readonly repo?: string;
  readonly runId: string;
}): string {
  if (!outcome.found)
    return '';
  /**
   What the run says about itself.
   */
  const { value } = outcome;
  if (value.link !== undefined)
    return value.link;
  if (repo === undefined)
    return '';
  return `https://github.com/${repo}/actions/runs/${runId}`;
}
