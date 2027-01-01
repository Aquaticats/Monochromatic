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

import { AsyncLocalStorage, } from 'node:async_hooks';

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';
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

  /**
   The provider's words for each failed request, the project id masked.
   */
  readonly said: readonly string[];

  /**
   @param message - the failure in words

   @param said - the provider's words for each failed request
   */
  constructor({
    message,
    said,
  }: {
    readonly message: string;
    readonly said: readonly string[];
  },) {
    super(message,);
    this.said = said;
  }
}

/**
 Words already said by the operation that runs now, when it asked for each to be
 said once.
 */
const saying = new AsyncLocalStorage<Set<string>>();

/**
 Runs one operation that reads several listings so that a zone that did not
 answer is said once in it, not once for each listing.

 @param work - the operation

 @returns what the operation returns

 @example
 ```ts
 await sayingEachZoneOnce(async () => await createOverChain({ args, ctx }));
 ```
 */
export function sayingEachZoneOnce<Result,>(work: () => Promise<Result>,): Promise<Result> {
  return saying.run(
    new Set<string>(),
    work,
  );
}

/**
 Warns about a zone failure, unless this operation already said its words.

 @param failure - failure to say

 @param rl - logger that warns

 @example
 ```ts
 sayGcloudZoneFailure({ failure, rl });
 ```
 */
export function sayGcloudZoneFailure({
  failure,
  rl,
}: {
  readonly failure: Readonly<Error>;
  readonly rl: { readonly warn: (message: string,) => void; };
},): void {
  /**
   Words this operation has said, when it keeps count.
   */
  const seen = saying.getStore();
  /**
   What identifies this failure: its words, or its whole message.
   */
  const words = (failure instanceof GcloudZoneFailureError)
    ? failure.said
    : [failure.message,];
  if (seen !== undefined) {
    if (words.every(function already(line,) {
      return seen.has(line,);
    },))
      return;
    for (const line of words) {
      seen.add(line,);
    }
  }
  rl.warn(failure.message,);
}

/**
 Which of the asked zones the failures name.

 @param failures - zone failures of one listing

 @param zones - zones the listing asked

 @returns the named zones as `places`, absent when some failed request names
 none, so the unread zones cannot be told

 @example
 ```ts
 zonesNamedByFailures({ failures, zones }); // { places: ['us-central1-a'] }
 ```
 */
export function zonesNamedByFailures({
  failures,
  zones,
}: {
  readonly failures: readonly Readonly<Error>[];
  readonly zones: readonly string[];
},): { readonly places?: readonly string[]; } {
  /**
   Zones named so far.
   */
  const named = new Set<string>();
  for (const failure of failures) {
    if (!(failure instanceof GcloudZoneFailureError))
      return {};
    for (const line of failure.said) {
      /**
       Asked zones this line names.
       */
      const here = zones.filter(function inLine(zone,) {
        return line.includes(zone,);
      },);
      if (here.length === 0)
        return {};
      for (const zone of here) {
        named.add(zone,);
      }
    }
  }
  return { places: [...named,], };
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
  const said = lines.map(function masked(line,) {
    return (project === undefined) ? line : maskGcloudText({
      project,
      text: line,
    },);
  },);
  return [
    new GcloudZoneFailureError({
      message: `the gcloud command for ${what} did not get an answer from every zone, so what it listed is not everything: ${excerptOfCommandOutput(said.join('; ',),)}`,
      said,
    },),
  ];
}
