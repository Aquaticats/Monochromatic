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
import { keptMachineTypesDir, } from './kept-machine-types-file.ts';
import {
  isKeptZoneListFresh,
  keptZonesPath,
  NO_KEPT_ZONE_LIST,
  readKeptZoneList,
  writeKeptZoneList,
} from './kept-zones-file.ts';
import { zonesFromListAnswer, } from './records.ts';
import {
  namedGcloudProjectArgs,
  resolveGcloudProject,
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import type { GcloudZone, } from './types.ts';

//region Zones

/**
 Asks `gcloud compute zones list` once, leaving the answer unread so that the
 question can stand open while the project is still being read.

 @param projectArgs - `--project` words of the command

 @param deadlineMs - milliseconds the listing command may take

 @returns what the command answered

 @example
 ```ts
 const answer = await askGcloudZones({ projectArgs: [] });
 ```
 */
function askGcloudZones({
  projectArgs,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly projectArgs: readonly string[];
  readonly deadlineMs?: number;
},): Promise<GcloudAnswer> {
  return runGcloud({
    args: [
      'compute',
      'zones',
      'list',
      ...projectArgs,
    ],
    deadlineMs,
  },);
}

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
  return zonesFromListAnswer({
    answer: await askGcloudZones({
      deadlineMs,
      projectArgs: project.projectArgs,
    },),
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
 Whether selecting zones takes the list of every zone: when no entry names any,
 or one names a region.

 @param entries - entries named by `--location` or the environment

 @returns whether the zone list has to be read
 */
function needsZoneList(entries: readonly string[],): boolean {
  return (entries.length === 0) || entries.some(function isRegion(entry,) {
    return !isZoneName(entry,);
  },);
}

/**
 The ordered zones the entries select.

 @param entries - entries named by `--location` or the environment

 @param knownZones - every zone Google Cloud lists, or none when the entries all name zones

 @returns ordered zone names, never empty

 @throws Error when a named region holds no zone or gcloud lists no zone
 */
function selectedZones({
  entries,
  knownZones,
}: {
  readonly entries: readonly string[];
  readonly knownZones: readonly GcloudZone[];
},): readonly string[] {
  if (entries.length === 0) {
    /**
     Every zone Google Cloud lists, in its own order.
     */
    const allZones = knownZones;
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
  return selectedZones({
    entries,
    knownZones: needsZoneList(entries,) ? await listGcloudZones({ project, },) : [],
  },);
}

/**
 Resolves the ordered zone list `sizes` searches, from the kept list while it is
 young enough and from Google Cloud otherwise, which is then kept.

 @param location - per-invocation location entries, or omitted

 @param project - the project the command runs in

 @param now - moment of this read

 @param dir - folder of the kept answers

 @param ask - reads the zone list from Google Cloud

 @returns ordered zone names, never empty

 @throws Error when Google Cloud fails, lists no zone, or a named region holds no zone

 @example
 ```ts
 const zones = await keptGcloudZones({ project });
 ```
 */
export async function keptGcloudZones({
  location,
  project,
  now = new Date(),
  dir = keptMachineTypesDir(),
  ask = listGcloudZones,
}: {
  readonly location?: string;
  readonly project: GcloudProject;
  readonly now?: Date;
  readonly dir?: string;
  readonly ask?: (input: { readonly project: GcloudProject; }) => Promise<readonly GcloudZone[]>;
},): Promise<readonly string[]> {
  /**
   Entries named by `--location` or the environment, in order.
   */
  const entries = gcloudZonesOverride(location,);
  if (!needsZoneList(entries,))
    return selectedZones({
      entries,
      knownZones: [],
    },);
  /**
   File of this project's kept zone list.
   */
  const path = keptZonesPath({
    dir,
    project,
  },);
  /**
   Kept zone list of this project, when one stands.
   */
  const kept = await readKeptZoneList(path,);
  if ((kept !== NO_KEPT_ZONE_LIST) && isKeptZoneListFresh({
    kept,
    now,
  },))
    return selectedZones({
      entries,
      knownZones: kept.zones,
    },);
  /**
   Zones Google Cloud listed now.
   */
  const zones = await ask({ project, },);
  /**
   Ordered zone names the entries select from what Google Cloud listed.
   */
  const selected = selectedZones({
    entries,
    knownZones: zones,
  },);
  await writeKeptZoneList({
    kept: {
      readAt: now.toISOString(),
      zones,
    },
    path,
  },);
  return selected;
}

/**
 The project and the selected zones together, the zone list asked while the
 project is still being read, so the pair costs the slower question only.

 @param location - per-invocation location entries, or omitted

 @returns the project and the ordered zones

 @throws Error as {@link resolveGcloudProject} and {@link resolveGcloudZones} do

 @example
 ```ts
 const { project, zones } = await resolveGcloudProjectAndZones();
 ```
 */
export async function resolveGcloudProjectAndZones({
  location,
}: {
  readonly location?: string;
} = {},): Promise<{
  readonly project: GcloudProject;
  readonly zones: readonly string[];
}> {
  /**
   Entries named by `--location` or the environment, in order.
   */
  const entries = gcloudZonesOverride(location,);
  /**
   The `--project` words, known before the project is read.
   */
  const projectArgs = namedGcloudProjectArgs();
  /**
   The project and the zone list's answer, when one has to be read.
   */
  const [project, answer,] = await Promise.all([
    resolveGcloudProject(),
    needsZoneList(entries,) ? askGcloudZones({ projectArgs, },) : Promise.resolve(undefined,),
  ],);
  return {
    project,
    zones: selectedZones({
      entries,
      knownZones: (answer === undefined) ? [] : zonesFromListAnswer({
        answer,
        project: project.id,
      },),
    },),
  };
}

//endregion Zones
