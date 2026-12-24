/**
 Reading which zones of a `--zones=` listing did not answer.

 The installed `gcloud` 596.0.1 asks each named zone separately and, when some of
 those requests fail, writes a warning on standard error, prints the other zones'
 records and exits 0: captured on 2026-12-24 from
 `gcloud compute instances list --zones=us-central1-a,nowhere-nowhere1-a`, whose
 sentence is the one `WarnIfPartialRequestFail` writes in
 `lib/googlecloudsdk/api_lib/compute/utils.py`. An answer read without that
 warning looks like a shorter list, or an empty one.

 @module
 */

import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';

/**
 First words of the warning.
 */
const PARTIAL_WARNING = 'Some requests did not succeed';

/**
 Start of each line naming one failed request.
 */
const FAILURE_LINE_START = ' - ';

/**
 A listing that did not get an answer from every zone it asked.
 */
export class GcloudZoneFailureError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudZoneFailureError';
}

/**
 The failure a listing's warning reports, when it carries one.

 @param answer - what the listing command answered

 @param project - project id to mask in the words, or omitted

 @param what - name of the listing, as `instances list`

 @returns one failure naming every zone's words, or none when every zone answered

 @example
 ```ts
 const failures = gcloudZoneFailuresOf({ answer, project, what: 'instances list' });
 ```
 */
export function gcloudZoneFailuresOf({
  answer,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
  readonly what: string;
},): readonly GcloudZoneFailureError[] {
  /**
   Where the warning starts, or -1.
   */
  const start = answer.stderr
    .indexOf(PARTIAL_WARNING,);
  if (start === (-1))
    return [];
  /**
   Lines naming the failed requests, which follow the warning's first line.
   */
  const lines: string[] = [];
  for (const line of answer.stderr
    .slice(start,)
    .split('\n',)
    .slice(1,)) {
    if (!line.startsWith(FAILURE_LINE_START,))
      break;
    lines.push(line.slice(FAILURE_LINE_START.length,),);
  }
  /**
   The failed requests in words, the project id masked.
   */
  const said = lines.join('; ',);
  return [
    new GcloudZoneFailureError(
      `the gcloud command for ${what} did not get an answer from every zone, so what it listed is not everything: ${
        (project === undefined) ? said : maskGcloudText({
          project,
          text: said,
        },)
      }`,
    ),
  ];
}
