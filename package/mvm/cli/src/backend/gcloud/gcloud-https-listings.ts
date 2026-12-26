/**
 Reading every page of a Compute Engine list and per-zone lists.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { isRecord, } from './record-fields.ts';
import {
  BAD_REQUEST_STATUS,
  MAX_RESULTS_PER_PAGE,
  NOT_FOUND_STATUS,
  isStop,
  unansweredAnswer,
  type HttpOutcome,
} from './gcloud-https-requests.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { requestUrl, } from './gcloud-https-request-url.ts';
import type { GcloudAnswer, } from './runner.ts';

/**
 Reads every page of one Compute Engine list.

 @param context - read context

 @param label - gcloud operation label

 @param path - resource path below the API root

 @param query - extra query parameters

 @returns every item in page order, or the answer that ends the read

 @example
 ```ts
 await readAllPages({ context, label, path });
 ```
 */
export async function readAllPages({
  context,
  label,
  path,
  query = {},
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly path: string;
  readonly query?: Readonly<Record<string, string>>;
},): Promise<{ readonly items: readonly unknown[]; } | {
  readonly kind: 'stop';
  readonly answer: GcloudAnswer
}> {
  /**
   Items of every page read so far.
   */
  const items: unknown[] = [];
  /**
   Token of the next page, absent for the first.
   */
  const state = { pageToken: '', };
  /**
   Tokens already followed, so a server repeating one cannot loop the read.
   */
  const seenTokens = new Set<string>();
  for (;;) {
    /**
     Query of this page.
     */
    const search = new URLSearchParams(query);
    search.set(
      'maxResults',
      MAX_RESULTS_PER_PAGE,
    );
    if (state.pageToken !== '')
      search.set(
        'pageToken',
        state.pageToken,
      );
    /**
     Outcome of this page request.
     */
    // oxlint-disable-next-line no-await-in-loop -- one page follows the page before it
    const outcome = await requestUrl({
      context,
      label,
      url: `${context.baseUrl}${path}?${search.toString()}`,
    },);
    if (isStop(outcome))
      return outcome;
    if (outcome.kind === 'refusal')
      return {
        answer: {
          status: 1,
          stderr: outcome.stderr,
          stdout: '',
          timedOut: false,
        },
        kind: 'stop',
      };
    if (!isRecord(outcome.value,)) {
      return {
        answer: {
          status: 0,
          stderr: '',
          stdout: JSON.stringify(outcome.value,),
          timedOut: false,
        },
        kind: 'stop',
      };
    }
    if (Array.isArray(outcome.value
      .items,)) {
      for (const item of outcome.value
        .items)
        items.push(item,);
    }
    /**
     Token of the next page, empty when this was the last.
     */
    const next = ((typeof outcome.value
      .nextPageToken) === 'string') ? outcome.value
        .nextPageToken : '';
    if ((next === '') || seenTokens.has(next,))
      return { items, };
    seenTokens.add(next,);
    state.pageToken = next;
  }
}


/**
 Reads every page of one aggregated list, flattening each scope's routers into
 one list.

 @param context - read context

 @param label - gcloud operation label

 @param path - resource path below the API root

 @returns every router in scope and page order, or the answer that ends the read

 @example
 ```ts
 await readAggregatedRouters({ context, label, path });
 ```
 */
export async function readAggregatedRouters({
  context,
  label,
  path,
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly path: string;
},): Promise<{ readonly items: readonly unknown[]; } | {
  readonly kind: 'stop';
  readonly answer: GcloudAnswer
}> {
  /**
   Routers of every page read so far.
   */
  const items: unknown[] = [];
  /**
   Token of the next page, absent for the first.
   */
  const state = { pageToken: '', };
  /**
   Tokens already followed, so a server repeating one cannot loop the read.
   */
  const seenTokens = new Set<string>();
  for (;;) {
    /**
     Query of this page.
     */
    const search = new URLSearchParams();
    search.set(
      'maxResults',
      MAX_RESULTS_PER_PAGE,
    );
    if (state.pageToken !== '')
      search.set(
        'pageToken',
        state.pageToken,
      );
    /**
     Outcome of this page request.
     */
    // oxlint-disable-next-line no-await-in-loop -- one page follows the page before it
    const outcome = await requestUrl({
      context,
      label,
      url: `${context.baseUrl}${path}?${search.toString()}`,
    },);
    if (isStop(outcome))
      return outcome;
    if (outcome.kind === 'refusal') {
      return {
        answer: {
          status: 1,
          stderr: outcome.stderr,
          stdout: '',
          timedOut: false,
        },
        kind: 'stop',
      };
    }
    if (!isRecord(outcome.value)) {
      return {
        answer: {
          status: 0,
          stderr: '',
          stdout: JSON.stringify(outcome.value,),
          timedOut: false,
        },
        kind: 'stop',
      };
    }
    /**
     Parsed body of this page.
     */
    const { value: page, } = outcome;
    /**
     Scope records this page carries.
     */
    const pageItems = page.items;
    if (isRecord(pageItems,)) {
      /**
       Routers grouped by scope.
       */
      const scopes = Object.values(pageItems,);
      for (const scope of scopes) {
        if (isRecord(scope) && Array.isArray(scope.routers)) {
          /**
           Routers one scope carries.
           */
          const routers: readonly unknown[] = scope.routers;
          for (const router of routers)
            items.push(router,);
        }
      }
    }
    /**
     Token of the next page, empty when this was the last.
     */
    const token = page.nextPageToken;
    /**
     Token to follow, empty at the last page.
     */
    const next = ((typeof token) === 'string') ? token : '';
    if ((next === '') || seenTokens.has(next,))
      return { items, };
    seenTokens.add(next,);
    state.pageToken = next;
  }
}

//endregion Requests

//region Zone listings

/**
 A zone request that did not answer, with its provider words.
 */
export type ZoneFailure = {
  readonly message: string;
  readonly zone: string;
};

/**
 Runs one per-zone question for every zone, keeping zone refusals as failures
 beside the zones that answered.

 @param zones - ordered zones to ask

 @param ask - asks one zone

 @returns per-zone results in zone order, or the answer ending the whole read

 @example
 ```ts
 askEachZone({ ask, zones });
 ```
 */
export async function askEachZone<Result,>({
  ask,
  zones,
}: {
  readonly ask: (zone: string,) => Promise<
    | {
      readonly kind: 'answer';
      readonly value: Result
    }
      | {
        readonly kind: 'stop';
        readonly answer: GcloudAnswer
      }
      | {
        readonly kind: 'refusal';
        readonly message: string;
        readonly status: number
      }
    >;
  readonly zones: readonly string[];
},): Promise<
  | {
    readonly kind: 'done';
    readonly failures: readonly ZoneFailure[];
    readonly values: readonly Result[]
  }
    | {
      readonly kind: 'stop';
      readonly answer: GcloudAnswer
    }
  > {
  /**
   Settled answer of each zone, in zone order.
   */
  const settled = await Promise.allSettled(zones.map(ask,),);
  /**
   Answers of zones that answered.
   */
  const values: Result[] = [];
  /**
   Zones whose request refused.
   */
  const failures: ZoneFailure[] = [];
  for (let index = 0; index < settled.length; index += 1) {
    /**
     Zone at the cursor.
     */
    const zone = zones[index] ?? '';
    /**
     Settled outcome of that zone.
     */
    const outcome = settled[index];
    if ((outcome === undefined) || (outcome.status === 'rejected')) {
      /**
       Why the request could not run.
       */
      return {
        answer: unansweredAnswer(caughtValueText(outcome?.status === 'rejected' ? outcome.reason : '',),),
        kind: 'stop',
      };
    }
    if (outcome.value
      .kind
      === 'stop')
      return outcome.value;
    if (outcome.value
      .kind
      === 'refusal')
      failures.push({
        message: outcome.value
          .message,
        zone,
      },);
    else
      values.push(outcome.value
        .value,);
  }
  return {
    failures,
    kind: 'done',
    values,
  };
}

/**
 The stderr gcloud writes when some zone requests failed, in the shape
 `gcloudZoneFailuresOf` reads.

 @param failures - zone failures

 @returns warning text, empty when every zone answered

 @example
 ```ts
 zoneFailureStderr([]);
 ```
 */
export function zoneFailureStderr(failures: readonly ZoneFailure[],): string {
  if (failures.length === 0)
    return '';
  return [
    'WARNING: Some requests did not succeed.',
    ...failures.map(function oneLine(failure,) {
      return ` - Invalid value for field 'zone': '${failure.zone}'. ${failure.message}`;
    },),
    '',
  ].join('\n',);
}

/**
 Whether a per-zone refusal leaves the other zones able to answer: a zone that
 does not exist or a malformed request, never an authentication or permission
 refusal.
 
 @param status - HTTP status of the zone request

 @returns whether the listing continues without that zone

 @example
 ```ts
 isZoneFailureStatus(404);
 ```
 */
export function isZoneFailureStatus(status: number,): boolean {
  return (status === BAD_REQUEST_STATUS) || (status === NOT_FOUND_STATUS);
}

//endregion Zone listings
