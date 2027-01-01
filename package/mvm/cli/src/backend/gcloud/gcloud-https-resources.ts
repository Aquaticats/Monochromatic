/**
 Listing and describing Compute Engine resources over HTTPS.

 @module
 */

import { isRecord, } from './record-fields.ts';
import {
  flagList,
  selectFields,
  type HttpOutcome,
} from './gcloud-https-requests.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { requestUrl, } from './gcloud-https-request-url.ts';
import {
  askEachZone,
  readAllPages,
  zoneFailureStderr,
} from './gcloud-https-listings.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Operations

/**
 Reads the zones named by the arguments, or every zone when none are named.

 @param args - gcloud words

 @param context - read context

 @param project - configured project

 @returns zone names, or the answer ending the read

 @example
 ```ts
 await zonesForRead({ args, context, project });
 ```
 */
export async function zonesForRead({
  args,
  context,
  project,
}: {
  readonly args: readonly string[];
  readonly context: ReadContext;
  readonly project: string;
},): Promise<{ readonly zones: readonly string[]; } | {
  readonly kind: 'stop';
  readonly answer: GcloudAnswer
}> {
  /**
   Zones named by `--zones`.
   */
  const named = flagList({
    args,
    name: 'zones',
  });
  if (named.length > 0)
    return { zones: named, };
  /**
   Pages of the zones listing.
   */
  const pages = await readAllPages({
    context,
    label: 'compute.zones.list',
    path: `/projects/${encodeURIComponent(project,)}/zones`,
  },);
  if ('kind' in pages)
    return pages;
  return {
    zones: pages.items
      .flatMap(function zoneNameOf(item,) {
        return (isRecord(item,) && ((typeof item.name) === 'string')
          && (item.name !== '')) ? [item.name,] : [];
      },),
  };
}

/**
 Answers one per-zone list read, with zone failures kept in stderr as gcloud
 prints them.

 @param zones - ordered zones to read
 
 @param pathOf - path of one zone's resource
 
 @param label - gcloud operation label
 
 @param context - read context
 
 @param fields - fields a format asks for
 
 @param filterNames - machine type names asked for, when any

 @param query - extra query parameters of each zone's request

 @returns the listing answer

 @example
 ```ts
 await readZonedList({ context, fields, label, pathOf, zones });
 ```
 */
export async function readZonedList({
  fields,
  label,
  pathOf,
  query,
  zones,
  context,
  filterNames,
}: {
  readonly context: ReadContext;
  readonly fields: readonly string[];
  readonly filterNames?: readonly string[];
  readonly label: string;
  readonly pathOf: (zone: string,) => string;
  readonly query?: Readonly<Record<string, string>>;
  readonly zones: readonly string[];
},): Promise<GcloudAnswer> {
  /**
   Per-zone outcomes.
   */
  const read = await askEachZone({
    ask: async function askZone(zone,): Promise<
      | {
        readonly kind: 'answer';
        readonly value: readonly unknown[]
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
      > {
      /**
       Pages of this zone.
       */
      const pages = await readAllPages({
        context,
        label,
        path: pathOf(zone,),
        ...((query === undefined) ? {} : { query, }),
      },);
      if ('kind' in pages)
        return pages;
      /**
       Records of this zone, filtered by type names when asked.
       */
      const filtered = (filterNames === undefined)
        ? pages.items
        : pages.items
          .filter(function wantedName(item,) {
            return isRecord(item,) && ((typeof item.name) === 'string')
              && filterNames.includes(item.name,);
          },);
      return {
        kind: 'answer',
        value: selectFields({
          fields,
          records: filtered,
        }),
      };
    },
    zones,
  },);
  if (read.kind === 'stop')
    return read.answer;
  return {
    status: 0,
    stderr: zoneFailureStderr(read.failures,),
    stdout: JSON.stringify(read.values
      .flat(),),
    timedOut: false,
  };
}

/**
 Reads one resource, returning the answer with its JSON body or the refusal.

 @param context - read context

 @param label - gcloud operation label

 @param path - resource path below the API root

 @returns the answer

 @example
 ```ts
 await readOneResource({ context, label, path });
 ```
 */
export async function readOneResource({
  context,
  label,
  path,
}: {
  readonly context: ReadContext;
  readonly label: string;
  readonly path: string;
},): Promise<GcloudAnswer> {
  /**
   Request outcome.
   */
  const outcome = await requestUrl({
    context,
    label,
    url: `${context.baseUrl}${path}`,
  },);
  if (outcome.kind === 'stop')
    return outcome.answer;
  if (outcome.kind === 'refusal') {
    return {
      status: 1,
      stderr: outcome.stderr,
      stdout: '',
      timedOut: false,
    };
  }
  return {
    status: 0,
    stderr: '',
    stdout: JSON.stringify(outcome.value,),
    timedOut: false,
  };
}
