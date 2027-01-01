/**
 Reading the quota Google Cloud reports for a refused request through
 `gcloud quotas info describe`, keeping only the safe fields of the answer.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { LIST_TIMEOUT_MS, } from './config.ts';
import { isRecord, } from './record-fields.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

//region Constants

/**
 The Cloud Quotas quota id for each Compute quota name a refusal can carry, as
 `gcloud quotas info list --service=compute.googleapis.com` reports them; a
 name this table does not know falls back to the global CPU quota.
 */
const QUOTA_INFO_IDS: Readonly<Record<string, string>> = {
  CPUS: 'CPUS-per-project-region',
  CPUS_ALL_REGIONS: 'CPUS-ALL-REGIONS-per-project',
};

/**
 Cloud Quotas service name for Compute Engine quotas.
 */
const QUOTA_SERVICE = 'compute.googleapis.com';

//endregion Constants

//region Quota name

/**
 Extracts the quota name a refusal names, if it quotes one.

 @param text - the command's combined words

 @returns the quoted quota name, or empty text

 @example
 ```ts
 quotaRefOf("Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0"); // 'CPUS_ALL_REGIONS'
 ```
 */
export function quotaRefOf(text: string,): string {
  /**
   The words a Compute Engine quota refusal wraps the quota name in.
   */
  const marker = "Quota '";
  /**
   Where the marker stands, or -1 when absent.
   */
  const start = text.indexOf(marker,);
  if (start !== (-1)) {
    /**
     Where the closing quote stands after the marker.
     */
    const end = text.indexOf(
      "'",
      start + marker.length,
    );
    if (end !== (-1)) {
      return text.slice(
        start + marker.length,
        end,
      )
        .trim();
    }
  }
  /**
   Lower-cased words, read only for the fallback names.
   */
  const lower = text.toLowerCase();
  if (lower.includes('cpus_all_regions',))
    return 'CPUS_ALL_REGIONS';
  if (lower.includes('cpus',))
    return 'CPUS';
  return '';
}

/**
 The Cloud Quotas quota id to describe for one quota name.

 @param quotaName - name the refusal quoted

 @returns the quota id to pass to `gcloud quotas info describe`

 @example
 ```ts
 quotaInfoIdFor('CPUS_ALL_REGIONS'); // 'CPUS-ALL-REGIONS-per-project'
 ```
 */
function quotaInfoIdFor(quotaName: string,): string {
  /**
   Exact id the table knows for this name.
   */
  const exact = QUOTA_INFO_IDS[quotaName];
  if (exact !== undefined)
    return exact;
  if (quotaName.toLowerCase()
    .endsWith('_cpus',))
    return 'CPUS-PER-VM-FAMILY-per-project-region';
  return QUOTA_INFO_IDS.CPUS_ALL_REGIONS ?? 'CPUS-ALL-REGIONS-per-project';
}

//endregion Quota name

//region Quota answer

/**
 Formats the safe fields of one quota info answer as a line, keeping no project
 id or provider link.

 @param value - parsed JSON value of `gcloud quotas info describe`

 @returns one clause naming the quota and its reported limit, or empty text

 @example
 ```ts
 quotaInfoLine({ dimensionsInfos: [{ details: { value: 32 }, dimensions: { global: '' } }], quotaDisplayName: 'CPUs (all regions)', metricUnit: '1' });
 ```
 */
function quotaInfoLine(value: unknown,): string {
  if (!isRecord(value,))
    return '';
  /**
   Quota display name or id as printed.
   */
  const name = ((typeof value.quotaDisplayName) === 'string') && (value.quotaDisplayName !== '')
    ? value.quotaDisplayName
    : ((typeof value.quotaId) === 'string') ? value.quotaId : '';
  /**
   Quota metric unit as printed, when any.
   */
  const unit = ((typeof value.metricUnit) === 'string') ? value.metricUnit : '';
  /**
   One limit clause per dimension info that carries a limit and a dimension.
   */
  const limits: string[] = [];
  for (const info of Array.isArray(value.dimensionsInfos,) ? value.dimensionsInfos : []) {
    if (!isRecord(info,))
      continue;
    /**
     Details record that carries the effective limit.
     */
    const details = isRecord(info.details,) ? info.details : undefined;
    /**
     Effective limit number or text when present.
     */
    const limit = (details === undefined) ? undefined : details.value;
    if (((typeof limit) !== 'number') && ((typeof limit) !== 'string'))
      continue;
    /**
     Dimension map of this quota info, usually naming region or global.
     */
    const dimensions = isRecord(info.dimensions,) ? Object.keys(info.dimensions,) : [];
    /**
     Applicable locations of this quota info, when printed.
     */
    const locations = Array.isArray(info.applicableLocations,)
      ? info.applicableLocations
        .filter(function isText(item: unknown,): item is string {
          return (typeof item) === 'string';
        },)
      : [];
    /**
     The most specific readable dimension label for this limit.
     */
    const label = (dimensions.length > 0)
      ? dimensions.join('=',)
      : (locations.length > 0) ? locations[0] ?? '' : 'limit';
    limits.push(`${label}: ${String(limit,)}`,);
    if (limits.length >= 2)
      break;
  }
  if (name === '')
    return (limits.length === 0) ? '' : `quota: ${limits.join(', ',)}`;
  return `${name}${(unit === '') ? '' : ` (${unit})`}${
    (limits.length === 0) ? '' : `: ${limits.join(', ',)}`
  }`;
}

/**
 Reads the quota's reported limit through `gcloud quotas info describe`, turning
 a failed read into a clause rather than a throw.

 @param project - the project the command runs in

 @param quotaName - quota name the refusal quoted

 @returns one clause naming the quota the project reports, or why it could not be read

 @example
 ```ts
 const line = await readGcloudQuotaLine({ project, quotaName: 'CPUS_ALL_REGIONS' });
 ```
 */
export async function readGcloudQuotaLine({
  project,
  quotaName,
}: {
  readonly project: GcloudProject;
  readonly quotaName: string;
},): Promise<string> {
  /**
   What the quota describe command answered.
   */
  const answer = await runGcloud({
    args: [
      'quotas',
      'info',
      'describe',
      quotaInfoIdFor(quotaName,),
      `--service=${QUOTA_SERVICE}`,
      `--project=${project.id}`,
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  try {
    /**
     Safe quota fields from the answer.
     */
    const line = quotaInfoLine(parseGcloudJson({
      answer,
      project: project.id,
      what: 'quotas info describe',
    },),);
    return (line === '') ? 'the quota describe answer printed no readable limit' : `quota read: ${line}`;
  }
  catch (error: unknown) {
    return `the quota read failed: ${caughtValueText(error,)}`;
  }
}

//endregion Quota answer
