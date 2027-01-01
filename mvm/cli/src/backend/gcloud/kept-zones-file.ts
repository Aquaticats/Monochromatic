/**
 The list of zones Google Cloud answers is kept in: where it stands, how one is
 read, and how old an answer may be. It shares the folder and age rule of the
 kept machine types, in a file of its own.

 The file stands beside the kept machine types as
 `gcloud-machine-types/zones-<digest of the project id>.shape-1.json`, so
 deleting that folder clears both and each keeps its own shape number. Its JSON
 is:

 ```json
 {"readAt":"2026-12-24T12:00:00.000Z","zones":[{"name":"us-central1-a","region":"us-central1","status":"UP"}]}
 ```

 A file of another shape or a broken one is read as missing. A refused or half
 answer is never written.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  isKeptAnswerFresh,
  keptAnswerPath,
  writeKeptAnswerFile,
} from '../kept-answer-file.ts';
import { isRecord, } from './record-fields.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudZone, } from './types.ts';
import { KEPT_MACHINE_TYPES_MAX_AGE_MS, } from './kept-machine-types-file.ts';

//region Constants and types

/**
 Shape of the kept file, part of its name. Raise it when the kept record gains a
 field or changes a meaning.
 */
const KEPT_ZONES_SHAPE = 1;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel answered when no kept zone list stands or the file is damaged.
 */
export const NO_KEPT_ZONE_LIST: unique symbol = Symbol('the kept zone list is absent or damaged',);

/**
 One zone list Google Cloud answered, and when.
 */
export type KeptZoneList = {
  readonly readAt: string;
  readonly zones: readonly GcloudZone[];
};

/**
 The file one project's zone list stands in.

 @param dir - folder of the kept answers

 @param project - project the list belongs to

 @returns a path naming the project by digest only

 @example
 ```ts
 const path = keptZonesPath({ dir: keptMachineTypesDir(), project });
 ```
 */
export function keptZonesPath({
  dir,
  project,
}: {
  readonly dir: string;
  readonly project: GcloudProject;
},): string {
  return keptAnswerPath({
    dir,
    key: project.id,
    shape: KEPT_ZONES_SHAPE,
    stem: 'zones-',
  },);
}

//endregion Constants and types

//region Reading and writing

/**
 Whether a parsed value is one zone as this module writes it.

 @param value - parsed JSON value

 @returns whether every field mvm reads is there
 */
function isKeptZone(value: unknown,): value is GcloudZone {
  return isRecord(value,)
    && ((typeof value.name) === 'string')
    && ((typeof value.region) === 'string')
    && ((typeof value.status) === 'string');
}

/**
 Whether a parsed value is a kept zone list.

 @param value - parsed JSON value

 @returns whether the value holds a time and whole zones
 */
function isKeptZoneList(value: unknown,): value is KeptZoneList {
  if (!isRecord(value,))
    return false;
  if ((typeof value.readAt) !== 'string')
    return false;
  /**
   Zones the kept file holds.
   */
  const { zones, } = value;
  if (!Array.isArray(zones,))
    return false;
  if (zones.length === 0)
    return false;
  return zones.every(isKeptZone,);
}

/**
 Reads the zones one file keeps.

 @param path - file of one project

 @returns the kept zone list, or {@link NO_KEPT_ZONE_LIST} when absent or damaged

 @example
 ```ts
 const kept = await readKeptZoneList(path);
 ```
 */
export async function readKeptZoneList(path: string,): Promise<KeptZoneList | typeof NO_KEPT_ZONE_LIST> {
  try {
    /**
     Parsed content of the file.
     */
    const file: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    return isKeptZoneList(file,) ? file : NO_KEPT_ZONE_LIST;
  }
  catch (error: unknown) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      l.debug(`the kept zone list could not be read and is asked anew: ${caughtValueText(error,)}`,);
    return NO_KEPT_ZONE_LIST;
  }
}

/**
 Whether a zone list is young enough to use.

 @param kept - the kept zone list

 @param now - moment of this read

 @returns whether it was read within the last day, and not after now

 @example
 ```ts
 const young = isKeptZoneListFresh({ kept, now: new Date() });
 ```
 */
export function isKeptZoneListFresh({
  kept,
  now,
}: {
  readonly kept: KeptZoneList;
  readonly now: Date;
},): boolean {
  return isKeptAnswerFresh({
    maxAgeMs: KEPT_MACHINE_TYPES_MAX_AGE_MS,
    now,
    readAt: kept.readAt,
  });
}

/**
 Keeps one zone list whole, and logs when it could not be kept.

 @param path - file of one project

 @param kept - the zone list to keep

 @example
 ```ts
 await writeKeptZoneList({ kept, path });
 ```
 */
export async function writeKeptZoneList({
  path,
  kept,
}: {
  readonly path: string;
  readonly kept: KeptZoneList;
},): Promise<void> {
  try {
    await writeKeptAnswerFile({
      content: JSON.stringify(kept,),
      destPath: path,
    },);
  }
  catch (error: unknown) {
    // No caller needs the answer kept: the next one asks again.
    l.warn(`the zone list could not be kept, so the next read asks again: ${caughtValueText(error,)}`,);
  }
}

//endregion Reading and writing
