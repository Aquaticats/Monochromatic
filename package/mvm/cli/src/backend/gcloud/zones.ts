/**
 Resolving which Google Cloud zones an operation searches.

 There is no default region: the owner's answer of 2026-12-19 is "global,
 everywhere, auto fallback."
 (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
 "The design's questions, answered at about 18:40"), so a command that names no
 location reads every zone `gcloud compute zones list` answers. `--location` and
 `MVM_GCLOUD_ZONES` override that list in order, and a region entry expands to
 its zones in gcloud's order.

 @module
 */

import {
  gcloudZonesOverride,
  LIST_TIMEOUT_MS,
} from './config.ts';
import { zonesFromListAnswer, } from './records.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type { GcloudZone, } from './types.ts';

//region Zones

/**
 Every zone Google Cloud lists, read from one `gcloud compute zones list` call.

 @param project - the project the command runs in

 @param deadlineMs - milliseconds the listing command may take

 @returns every zone, in the order gcloud listed them

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const zones = await listGcloudZones({ project });
 ```
 */
export async function listGcloudZones({
  project,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly project: GcloudProject;
  readonly deadlineMs?: number;
},): Promise<readonly GcloudZone[]> {
  /**
   What the zones listing answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'zones',
      'list',
      ...project.projectArgs,
    ],
    deadlineMs,
  },);
  return zonesFromListAnswer({
    answer,
    project: project.id,
  },);
}

/**
 Whether one zone-list entry names a zone: every region name ends in a digit
 and every zone name ends in a lowercase letter after its last hyphen.

 @param entry - one entry named by `--location` or `MVM_GCLOUD_ZONES`

 @returns whether the entry is a zone name rather than a region name

 @example
 ```ts
 isZoneName('us-central1-a'); // true
 isZoneName('us-central1'); // false
 ```
 */
function isZoneName(entry: string,): boolean {
  /**
   Last character of the entry.
   */
  const last = entry.slice(-1,);
  return (last >= 'a') && (last <= 'z');
}

/**
 Adds a zone name once, keeping the order first seen.

 @param seen - zones already added

 @param zone - zone name to add

 @param zones - ordered zone names being built

 @example
 ```ts
 addZone({ seen, zone: 'us-central1-a', zones });
 ```
 */
function addZone({
  seen,
  zone,
  zones,
}: {
  readonly seen: Set<string>;
  readonly zone: string;
  readonly zones: string[];
},): void {
  if (seen.has(zone,))
    return;
  seen.add(zone,);
  zones.push(zone,);
}

/**
 Resolves the ordered zone list an operation searches: the entries named by
 `--location` or `MVM_GCLOUD_ZONES` when either names any, with a region entry
 expanded to its zones in `gcloud compute zones list` order, otherwise every
 zone Google Cloud lists.

 @param location - per-invocation location entries, or omitted

 @param project - the project the command runs in

 @returns ordered zone names, never empty

 @throws Error when a named region holds no zone or gcloud lists no zone

 @example
 ```ts
 const zones = await resolveGcloudZones({ location: 'northamerica-northeast1', project });
 ```
 */
export async function resolveGcloudZones({
  location,
  project,
}: {
  readonly location?: string;
  readonly project: GcloudProject;
},): Promise<readonly string[]> {
  /**
   Entries named by `--location` or the environment, in order.
   */
  const entries = gcloudZonesOverride(location,);
  if (entries.length === 0) {
    /**
     Every zone Google Cloud lists, in its own order.
     */
    const allZones = await listGcloudZones({ project, },);
    if (allZones.length === 0) {
      throw new Error(
        'Google Cloud listed no zone in this project: name zones or regions with --location or MVM_GCLOUD_ZONES',
      );
    }
    return allZones.map(function zoneNameOfRecord(zone,) {
      return zone.name;
    },);
  }
  /**
   Whether any entry names a region and needs the zone list to expand.
   */
  const needsZoneList = entries.some(function isRegion(entry,) {
    return !isZoneName(entry,);
  },);
  /**
   Zones Google Cloud lists when a region has to be expanded, or none.
   */
  const knownZones = needsZoneList ? await listGcloudZones({ project, },) : [];
  /**
   Ordered zone names collected so far.
   */
  const zones: string[] = [];
  /**
   Zones already collected.
   */
  const seen = new Set<string>();
  for (const entry of entries) {
    if (isZoneName(entry,)) {
      addZone({
        seen,
        zone: entry,
        zones,
      },);
      continue;
    }
    /**
     Zones of the named region, in gcloud's order.
     */
    const inRegion = knownZones.filter(function sameRegion(zone,) {
      return zone.region === entry;
    },);
    if (inRegion.length === 0) {
      throw new Error(`no Google Cloud zone is in region "${entry}"`,);
    }
    for (const zone of inRegion) {
      addZone({
        seen,
        zone: zone.name,
        zones,
      },);
    }
  }
  if (zones.length === 0) {
    throw new Error(
      'no Google Cloud zone was selected: name zones or regions with --location or MVM_GCLOUD_ZONES',
    );
  }
  return zones;
}

//endregion Zones
