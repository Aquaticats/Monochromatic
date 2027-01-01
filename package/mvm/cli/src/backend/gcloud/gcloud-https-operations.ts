/**
 The per-resource Compute Engine HTTPS read operations.

 @module
 */

import {
  flagValue,
  RESOURCE_NAME_INDEX,
  selectFields,
  type GcloudHttpsReadOutcome,
} from './gcloud-https-requests.ts';
import { isRecord, } from './record-fields.ts';
import { parseLabelFilter, } from './gcloud-https-read-flags.ts';
import {
  readAggregatedRouters,
  readAllPages,
} from './gcloud-https-listings.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import {
  readOneResource,
  readZonedList,
  zonesForRead,
} from './gcloud-https-resources.ts';

/**
 The resource operations compute reads answer over HTTPS.

 @param args - gcloud words after the executable
 
 @param context - read context
 
 @param fields - fields a `--format=json(...)` word asks for
 
 @param label - gcloud operation label
 
 @param nameFilter - machine type names a filter asks for, when any
 
 @param project - project the request path names
 
 @param resource - resource word
 
 @param verb - verb word
 
 @returns the answer, a fallback reason, or that this is not such a read
 
 @example
 ```ts
 await readComputeOperation({ args, context, fields, label, nameFilter, project, resource, verb });
 ```
 */
export async function readComputeOperation({
  args,
  context,
  fields,
  label,
  nameFilter,
  project,
  resource,
  verb,
}: {
  readonly args: readonly string[];
  readonly context: ReadContext;
  readonly fields: readonly string[];
  readonly label: string;
  readonly nameFilter?: readonly string[];
  readonly project: string;
  readonly resource: string;
  readonly verb: string;
},): Promise<GcloudHttpsReadOutcome> {
  if ((resource === 'zones') && (verb === 'list')) {
    /**
     Pages of every zone.
     */
    const pages = await readAllPages({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/zones`,
    },);
    if ('kind' in pages)
      return {
        answer: pages.answer,
        kind: 'answer',
      };
    return {
      answer: {
        status: 0,
        stderr: '',
        stdout: JSON.stringify(selectFields({
          fields,
          records: pages.items,
        }),),
        timedOut: false,
      },
      kind: 'answer',
    };
  }
  if (((resource === 'instances') || (resource === 'disks')
    || (resource === 'machine-types')) && (verb === 'list')) {
    /**
     Zones the listing asks.
     */
    const zones = await zonesForRead({
      args,
      context,
      project,
    },);
    if ('kind' in zones)
      return {
        answer: zones.answer,
        kind: 'answer',
      };
    /**
     API path segment of the resource.
     */
    const segment = (resource === 'machine-types') ? 'machineTypes' : resource;
    /**
     Listing answer.
     */
    const answer = await readZonedList({
      context,
      fields,
      ...(((resource === 'machine-types') && (nameFilter !== undefined)) ? { filterNames: nameFilter, } : {}),
      label,
      pathOf: function pathOfZone(zone,) {
        return `/projects/${encodeURIComponent(project,)}/zones/${encodeURIComponent(zone,)}/${segment}`;
      },
      zones: zones.zones,
    },);
    return {
      answer,
      kind: 'answer',
    };
  }
  if (((resource === 'instances') || (resource === 'disks')) && ((verb === 'describe') || (verb === 'get'))) {
    /**
     Resource name.
     */
    const name = args[RESOURCE_NAME_INDEX] ?? '';
    /**
     Zone the resource stands in.
     */
    const zone = flagValue({
      args,
      name: 'zone',
    });
    if ((name === '') || (zone === '')) {
      return {
        kind: 'fallback',
        reason: `${label} needs a resource name and zone this read did not find`,
      };
    }
    /**
     Single resource answer.
     */
    const answer = await readOneResource({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/zones/${encodeURIComponent(zone,)}/${resource}/${encodeURIComponent(name,)}`,
    },);
    return {
      answer,
      kind: 'answer',
    };
  }
  if ((resource === 'images') && (verb === 'describe-from-family')) {
    /**
     Family asked for.
     */
    const family = args[RESOURCE_NAME_INDEX] ?? '';
    if (family === '') {
      return {
        kind: 'fallback',
        reason: `${label} needs an image family this read did not find`,
      };
    }
    /**
     Image family answer.
     */
    const answer = await readOneResource({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/global/images/family/${encodeURIComponent(family,)}`,
    },);
    return {
      answer,
      kind: 'answer',
    };
  }
  if ((resource === 'images') && (verb === 'list')) {
    /**
     Every image page.
     */
    const pages = await readAllPages({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/global/images`,
    },);
    if ('kind' in pages)
      return {
        answer: pages.answer,
        kind: 'answer',
      };
    /**
     Label filter gcloud was given: `labels.key=value` parts joined by OR.
     */
    const filter = flagValue({
      args,
      name: 'filter',
    });
    /**
     Label pairs a record must match one of, when a filter was given.
     */
    const labelFilter = parseLabelFilter(filter,);
    if (labelFilter.kind === 'not-understood')
      return {
        kind: 'fallback',
        reason: 'the images list read carries a --filter this HTTPS path does not understand',
      };
    /**
     Label pairs the records must match one of.
     */
    const wantedLabels = labelFilter.value;
    /**
     Records matching the labels, or every record when no label filter was
     given.
     */
    const items = (wantedLabels.length === 0)
      ? pages.items
      : pages.items
        .filter(function matchesLabel(item,) {
          if ((!isRecord(item,)) || (!isRecord(item.labels,)))
            return false;
        /**
         Label map of this record.
         */
          const {labels} = item;
          return wantedLabels.some(function pairMatches([key, value,],) {
            return labels[key] === value;
          },);
        },);
    return {
      answer: {
        status: 0,
        stderr: '',
        stdout: JSON.stringify(selectFields({
          fields,
          records: items,
        }),),
        timedOut: false,
      },
      kind: 'answer',
    };
  }
  if ((resource === 'regions') && (verb === 'describe')) {
    /**
     Region asked for.
     */
    const region = args[RESOURCE_NAME_INDEX] ?? '';
    if (region === '') {
      return {
        kind: 'fallback',
        reason: `${label} needs a region this read did not find`,
      };
    }
    /**
     Region answer.
     */
    const answer = await readOneResource({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/regions/${encodeURIComponent(region,)}`,
    },);
    return {
      answer,
      kind: 'answer',
    };
  }
  if ((resource === 'operations') && (verb === 'list')) {
    /**
     Zones the operations listing asks.
     */
    const zones = await zonesForRead({
      args,
      context,
      project,
    },);
    if ('kind' in zones)
      return {
        answer: zones.answer,
        kind: 'answer',
      };
    /**
     Filter gcloud was given, restricting the listing to one machine.
     */
    const filter = flagValue({
      args,
      name: 'filter',
    });
    /**
     Operations listing answer across the selected zones.
     */
    const answer = await readZonedList({
      context,
      fields,
      label,
      pathOf: function pathOfZone(zone,) {
        return `/projects/${encodeURIComponent(project,)}/zones/${encodeURIComponent(zone,)}/operations`;
      },
      query: {
        // Google's API finds a part of a link only with a star in front of it and answers an empty list without one, while
        // the gcloud program finds it by its words and not with a star. Both were asked on 2027-01-01.
        filter: filter.replace(
          'targetLink:',
          'targetLink:*/',
        ),
      },
      zones: zones.zones,
    },);
    return {
      answer,
      kind: 'answer',
    };
  }
  if ((resource === 'routers') && (verb === 'list')) {
    /**
     Routers across every region.
     */
    const pages = await readAggregatedRouters({
      context,
      label,
      path: `/projects/${encodeURIComponent(project,)}/aggregated/routers`,
    },);
    if ('kind' in pages)
      return {
        answer: pages.answer,
        kind: 'answer',
      };
    return {
      answer: {
        status: 0,
        stderr: '',
        stdout: JSON.stringify(selectFields({
          fields,
          records: pages.items,
        }),),
        timedOut: false,
      },
      kind: 'answer',
    };
  }
  return { kind: 'not-read', };
}
