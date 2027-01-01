/**
 Reading a Google Cloud region's disk quota through `gcloud compute regions
 describe` and deciding whether a new kept boot disk would leave too little
 room, and removing the oldest unused kept disk there to keep its place.

 The quota numbers come from the provider at run time and are never typed into
 mvm as limits.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  LIST_TIMEOUT_MS,
} from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  isRecord,
  NO_NUMBER,
  numberOf,
} from './record-fields.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import {
  isKeptRunCommitTemplateDisk,
  lastUsedAtMsOf,
} from './run-commit-kept-disk-expiry.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import { deleteGcloudRunCommitDisk, } from './run-commit-templates.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type { GcloudDisk, } from './types.ts';

//region Constants

/**
 Quota metric Google Cloud counts Hyperdisk boot disks under, quoted by its
 refusal of 2026-12-25 (`Quota 'HDB_TOTAL_GB' exceeded. Limit: 500.0 in region
 asia-south2.`).
 */
export const GCLOUD_HYPERDISK_QUOTA_METRIC = 'HDB_TOTAL_GB';

/**
 Quota metric Google Cloud counts persistent boot disks under.
 */
export const GCLOUD_PERSISTENT_DISK_QUOTA_METRIC = 'DISKS_TOTAL_GB';

//endregion Constants

//region Quota read

/**
 One region's disk quota usage and limit, as `gcloud compute regions describe`
 reported them.

 @example
 ```ts
 const quota = { limit: 500, metric: 'HDB_TOTAL_GB', usage: 480 };
 ```
 */
export type GcloudRegionDiskQuota = {
  readonly limit: number;
  readonly metric: string;
  readonly usage: number;
};

/**
 Reads one region's disk quota usage and limit, or answers undefined when the
 command or answer did not give one.

 @param project - project the commands run in

 @param region - region whose quota is asked

 @param diskType - boot disk type the create asks for

 @param rl - logger a failed read reports through

 @returns the quota numbers, or undefined

 @example
 ```ts
 const { quota } = await readGcloudRegionDiskQuota({ diskType: 'hyperdisk-balanced', project, region: 'asia-south2', rl });
 ```
 */
export async function readGcloudRegionDiskQuota({
  diskType,
  project,
  region,
  rl,
}: {
  readonly diskType: string;
  readonly project: GcloudProject;
  readonly region: string;
  readonly rl: GcloudLog;
},): Promise<{ readonly quota?: GcloudRegionDiskQuota }> {
  /**
   Metric this disk type is counted under.
   */
  const metric = (diskType === 'pd-balanced')
    ? GCLOUD_PERSISTENT_DISK_QUOTA_METRIC
    : GCLOUD_HYPERDISK_QUOTA_METRIC;
  try {
    /**
     What `gcloud compute regions describe` answered.
     */
    const answer = await runGcloud({
      args: [
        'compute',
        'regions',
        'describe',
        region,
        ...project.projectArgs,
      ],
      deadlineMs: LIST_TIMEOUT_MS,
    },);
    /**
     Parsed region record.
     */
    const parsed = parseGcloudJson({
      answer,
      project: project.id,
      what: 'regions describe',
    },);
    if (!isRecord(parsed,))
      return {};
    /**
     Quota entries the region record carried.
     */
    const quotas = Array.isArray(parsed.quotas,) ? parsed.quotas : [];
    for (const entry of quotas) {
      if (!isRecord(entry,))
        continue;
      if (entry.metric !== metric)
        continue;
      /**
       Usage and limit numbers this entry reports.
       */
      const usage = numberOf(entry.usage,);
      /**
       Limit number this entry reports.
       */
      const limit = numberOf(entry.limit,);
      if ((usage === NO_NUMBER) || (limit === NO_NUMBER))
        return {};
      return { quota: {
        limit,
        metric,
        usage,
      }, };
    }
    return {};
  }
  catch (error: unknown) {
    // A region quota that cannot be read leaves the create as it was.
    rl.debug(`the disk quota of region ${region} could not be read: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Whether a new kept disk of the configured size would leave less than one disk's
 room in the region under its quota.

 @param quota - region's disk quota numbers

 @returns whether the quota is near

 @example
 ```ts
 isGcloudRegionDiskQuotaNear({ limit: 500, metric: 'HDB_TOTAL_GB', usage: 480 }); // true
 ```
 */
export function isGcloudRegionDiskQuotaNear({
  diskSizeGb = GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  quota,
}: {
  readonly diskSizeGb?: number;
  readonly quota: GcloudRegionDiskQuota;
},): boolean {
  return (quota.limit - quota.usage) < diskSizeGb;
}

//endregion Quota read

//region Eviction

/**
 Picks the oldest unused kept disk in one region whose template is not the one
 named, preferring disks with a known age and taking the least recently used.

 @param disks - disks the listing returned

 @param exceptTemplateName - this run's own template name, left alone

 @param region - region the disk must stand in

 @returns the oldest unused kept disk there, or undefined

 @example
 ```ts
 const { disk: oldest } = await oldestUnusedKeptDiskInRegion({ disks, exceptTemplateName: 'wt-a', region: 'asia-south2' });
 ```
 */
export async function oldestUnusedKeptDiskInRegion({
  disks,
  exceptTemplateName,
  region,
}: {
  readonly disks: readonly GcloudDisk[];
  readonly exceptTemplateName: string;
  readonly region: string;
},): Promise<{ readonly disk?: GcloudDisk }> {
  /**
   Candidate disks, with their last-used time for ordering.
   */
  const candidates: {
    readonly disk: GcloudDisk;
    readonly usedAtMs?: number;
  }[] = [];
  for (const disk of disks) {
    if (disk.region !== region)
      continue;
    if (!isKeptRunCommitTemplateDisk(disk,))
      continue;
    if (disk.usedBy
      .length
      > 0)
      continue;
    /**
     Template name the disk carries.
     */
    const templateName = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
    if (templateName === exceptTemplateName)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each lock checked before it is chosen
    if (await isRunCommitLockHeld({ name: templateName, },))
      continue;
    /**
     Time the disk was made, when its record carried one.
     */
    const { usedAtMs, } = lastUsedAtMsOf({ disk, },);
    candidates.push({
      disk,
      ...(usedAtMs === undefined ? {} : { usedAtMs, }),
    },);
  }
  if (candidates.length === 0)
    return {};
  candidates.sort(function oldestFirst(
    left,
    right,
  ) {
    /**
     Time the left disk was made, when known.
     */
    const leftAt = left.usedAtMs;
    /**
     Time the right disk was made, when known.
     */
    const rightAt = right.usedAtMs;
    if (leftAt === undefined)
      return rightAt === undefined ? 0 : 1;
    if (rightAt === undefined)
      return -1;
    return leftAt - rightAt;
  },);
  /**
   Oldest candidate found.
   */
  const [oldest] = candidates;
  return oldest === undefined ? {} : { disk: oldest.disk, };
}

/**
 Removes the oldest unused kept disk in one region so a new kept disk can take
 its place, reporting one line. A failed removal is said and does not fail the
 caller.

 @param disks - disks one listing returned

 @param exceptTemplateName - this run's own template name, left alone

 @param project - project the commands run in

 @param region - region whose quota is near

 @param rl - logger

 @returns whether a disk was removed

 @example
 ```ts
 const freed = await freeKeptDiskPlaceInRegion({ disks, exceptTemplateName: 'wt-a', project, region: 'asia-south2', rl });
 ```
 */
export async function freeKeptDiskPlaceInRegion({
  disks,
  exceptTemplateName,
  project,
  region,
  rl,
}: {
  readonly disks: readonly GcloudDisk[];
  readonly exceptTemplateName: string;
  readonly project: GcloudProject;
  readonly region: string;
  readonly rl: GcloudLog;
},): Promise<boolean> {
  /**
   Oldest unused kept disk in this region, when one stands.
   */
  const { disk: oldest, } = await oldestUnusedKeptDiskInRegion({
    disks,
    exceptTemplateName,
    region,
  },);
  if (oldest === undefined)
    return false;
  /**
   Template name of the evicted disk.
   */
  const templateName = oldest.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
  rl.info(`removing the oldest unused kept run-commit disk ${oldest.name} in ${oldest.zone} (template ${templateName}) to keep the new one within the disk quota of ${region}`,);
  try {
    await deleteGcloudRunCommitDisk({
      diskName: oldest.name,
      project,
      zone: oldest.zone,
    },);
    return true;
  }
  catch (error: unknown) {
    rl.info(`could not remove the oldest kept disk ${oldest.name} in ${oldest.zone}: ${caughtValueText(error,)}`,);
    return false;
  }
}

//endregion Eviction
