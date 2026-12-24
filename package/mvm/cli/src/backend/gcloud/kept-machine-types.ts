/**
 The machine types zones offer, kept on disk for a day so that a create does not
 ask Google Cloud for every type of every zone each time.

 One file stands for each project, named by a digest so that no project id is
 written in clear, and holding only the fields a create reads. A file that is
 absent, damaged or written by another version of mvm is read as holding
 nothing. Each zone keeps the time it was read, and a zone older than a day is
 asked again. A zone that did not answer is not kept, so it is asked again the
 next time.

 The file is written under another name and renamed into place
 ({@link writeCacheFileIntoPlace}), so a crash or two creates at once leave a
 whole file without a lock; the later of two writers wins.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import packageManifest from '../../../package.json' with { type: 'json', };
import { CACHE_DIR, } from '../../config.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import {
  askGcloudMachineTypes,
  listGcloudMachineTypes,
} from './list-machine-types.ts';
import { isRecord, } from './record-fields.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';
import {
  sayGcloudZoneFailure,
  zonesNamedByFailures,
} from './zone-failures.ts';

//region Constants and types

/**
 Hours in a day.
 */
const HOURS_PER_DAY = 24;

/**
 Minutes in an hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Seconds in a minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in a second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Longest one zone's kept answer is used, in milliseconds: a day, the limit
 decided for this kept answer on 2026-12-24, since the types a zone offers
 change rarely.
 */
export const KEPT_MACHINE_TYPES_MAX_AGE_MS: number = HOURS_PER_DAY
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 What one zone answered, and when.
 */
type KeptZone = {
  readonly readAt: string;
  readonly types: readonly GcloudMachineType[];
};

/**
 The folder the kept answers stand in.

 @returns the folder under mvm's cache folder

 @example
 ```ts
 keptMachineTypesDir(); // '~/.cache/mvm/gcloud-machine-types'
 ```
 */
export function keptMachineTypesDir(): string {
  return join(
    CACHE_DIR,
    'gcloud-machine-types',
  );
}

/**
 The file one project's answer stands in.

 @param dir - folder of the kept answers

 @param project - project the answer belongs to

 @returns a path naming the project by digest only
 */
function keptPath({
  dir,
  project,
}: {
  readonly dir: string;
  readonly project: GcloudProject;
},): string {
  return join(
    dir,
    `${createHash('sha256',)
      .update(project.id,)
      .digest('hex',)}.json`,
  );
}

//endregion Constants and types

//region Reading and writing

/**
 Whether a parsed value is one machine type as this module writes it.

 @param value - parsed JSON value

 @returns whether every field a create reads is there
 */
function isKeptType(value: unknown,): value is GcloudMachineType {
  return isRecord(value,)
    && ((typeof value.name) === 'string')
    && ((typeof value.zone) === 'string')
    && ((typeof value.region) === 'string')
    && ((typeof value.vcpus) === 'number')
    && ((typeof value.memoryGiB) === 'number')
    && ((value.architecture === undefined) || ((typeof value.architecture) === 'string'));
}

/**
 Whether a parsed value is one zone's kept answer.

 @param value - parsed JSON value

 @returns whether the value holds a time and whole types
 */
function isKeptZone(value: unknown,): value is KeptZone {
  return isRecord(value,)
    && ((typeof value.readAt) === 'string')
    && Array.isArray(value.types,)
    && value.types
      .every(isKeptType,);
}

/**
 Reads the zones one file keeps.

 @param path - file of one project

 @returns the kept zones, or none when the file is absent, damaged or another
 version's
 */
async function readKeptZones(path: string,): Promise<ReadonlyMap<string, KeptZone>> {
  try {
    /**
     Parsed content of the file.
     */
    const file: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if ((!isRecord(file,))
      || (file.mvmVersion !== packageManifest.version)
      || (!isRecord(file.zones,)))
      return new Map();
    /**
     Zones of the file whose content is whole.
     */
    const zones = new Map<string, KeptZone>();
    for (const [zone, kept,] of Object.entries(file.zones,)) {
      if (!isKeptZone(kept,))
        return new Map();
      zones.set(
        zone,
        kept,
      );
    }
    return zones;
  }
  catch (error: unknown) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      l.debug(`the kept machine types could not be read and are asked anew: ${caughtValueText(error,)}`,);
    return new Map();
  }
}

/**
 Whether a zone's answer is young enough to use.

 @param kept - one zone's answer

 @param now - moment of this read

 @returns whether it was read within the last day, and not after now
 */
function isFresh({
  kept,
  now,
}: {
  readonly kept: KeptZone;
  readonly now: Date;
},): boolean {
  /**
   Milliseconds since the zone was read; not a number for an unreadable time.
   */
  const age = now.getTime() - Date.parse(kept.readAt,);
  return (age >= 0) && (age < KEPT_MACHINE_TYPES_MAX_AGE_MS);
}

/**
 Throws one project's kept answer away, after Google Cloud refused a type or a
 zone as unknown, so that the next create reads anew.

 @param project - project whose answer is thrown away

 @param dir - folder of the kept answers

 @example
 ```ts
 await forgetGcloudMachineTypes({ project });
 ```
 */
export async function forgetGcloudMachineTypes({
  project,
  dir = keptMachineTypesDir(),
}: {
  readonly project: GcloudProject;
  readonly dir?: string;
},): Promise<void> {
  try {
    await rm(
      keptPath({
        dir,
        project,
      },),
      { force: true, },
    );
  }
  catch (error: unknown) {
    // A create goes on without this: the answer ages out within a day.
    l.warn(`the kept machine types could not be thrown away: ${caughtValueText(error,)}`,);
  }
}

//endregion Reading and writing

//region Answering a create

/**
 The machine types of the zones, from the kept answer where it is young enough
 and from Google Cloud for the other zones, which are then kept.

 @param project - project the zones are read in

 @param zones - ordered zones the create searches

 @param now - moment of this read

 @param dir - folder of the kept answers

 @param ask - asks Google Cloud for the types of some zones

 @returns the types, zone by zone in the order given

 @throws Error when a question fails

 @example
 ```ts
 const types = await keptGcloudMachineTypes({ project, zones });
 ```
 */
export async function keptGcloudMachineTypes({
  project,
  zones,
  now = new Date(),
  dir = keptMachineTypesDir(),
  ask = askGcloudMachineTypes,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly now?: Date;
  readonly dir?: string;
  readonly ask?: typeof askGcloudMachineTypes;
},): Promise<readonly GcloudMachineType[]> {
  /**
   File of this project.
   */
  const path = keptPath({
    dir,
    project,
  },);
  /**
   Zones the file holds that are young enough, asked for now or not.
   */
  const fresh = new Map<string, KeptZone>();
  for (const [zone, kept,] of await readKeptZones(path,)) {
    if (isFresh({
      kept,
      now,
    },))
      fresh.set(
        zone,
        kept,
      );
  }
  /**
   Zones to ask.
   */
  const missing = zones.filter(function unread(zone,) {
    return !fresh.has(zone,);
  },);
  if (missing.length === 0) {
    return zones.flatMap(function typesOf(zone,) {
      /**
       This zone's answer, when one is kept.
       */
      const kept = fresh.get(zone,);
      return kept?.types ?? [];
    },);
  }
  /**
   What the zones to ask answered, and which of them did not.
   */
  const {
    types,
    failures,
  } = await ask({
    project,
    zones: missing,
  },);
  for (const failure of failures) {
    sayGcloudZoneFailure({
      failure,
      rl: l,
    },);
  }
  /**
   Zones the failures name, or nothing when a failure names none, so that no
   zone can be told apart from a failed one.
   */
  const { places: unread, } = zonesNamedByFailures({
    failures,
    zones: missing,
  },);
  /**
   The answer of each asked zone.
   */
  const answered = Map.groupBy(
    types,
    function zoneOf(type,) {
      return type.zone;
    },
  );
  /**
   The zones to keep: those already young, and each asked one that answered.
   */
  const keeping = new Map(fresh,);
  for (const zone of missing) {
    /**
     Types this zone answered.
     */
    const offered = answered.get(zone,) ?? [];
    // Where a request failed, a zone without any type may be the failed one, and is not kept as offering nothing.
    /**
     Whether this zone is known to have answered.
     */
    const answeredWhole = (unread !== undefined)
      && (!unread.includes(zone,))
      && (offered.length > 0);
    if ((failures.length === 0) || answeredWhole) {
      keeping.set(
        zone,
        {
          readAt: now.toISOString(),
          types: offered,
        },
      );
    }
  }
  try {
    await writeCacheFileIntoPlace({
      destPath: path,
      write: async function writeKept(temporaryPath: string,): Promise<void> {
        await writeFile(
          temporaryPath,
          JSON.stringify({
            mvmVersion: packageManifest.version,
            zones: Object.fromEntries(keeping,),
          },),
          'utf8',
        );
      },
    },);
  }
  catch (error: unknown) {
    // A create does not need the answer kept: the next one asks again.
    l.warn(`the machine types could not be kept, so the next create asks again: ${caughtValueText(error,)}`,);
  }
  return zones.flatMap(function typesOf(zone,) {
    /**
     This zone's kept answer, when one is young enough.
     */
    const kept = fresh.get(zone,);
    if (kept !== undefined)
      return kept.types;
    return answered.get(zone,) ?? [];
  },);
}

/**
 The machine types a create chooses from: every type of the zones through the
 kept answer, or the named type from the kept answer when that holds it, asked
 by name otherwise, since a type may be newer than the kept answer.

 @param named - machine type the caller named, or `''` to choose by floors

 @param project - project the zones are read in

 @param zones - ordered zones the create searches

 @param now - moment of this read

 @param dir - folder of the kept answers

 @returns the types to choose from

 @example
 ```ts
 const types = await gcloudMachineTypesForCreate({ named: '', project, zones });
 ```
 */
export async function gcloudMachineTypesForCreate({
  named,
  project,
  zones,
  now = new Date(),
  dir = keptMachineTypesDir(),
}: {
  readonly named: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly now?: Date;
  readonly dir?: string;
},): Promise<readonly GcloudMachineType[]> {
  if (named === '') {
    return await keptGcloudMachineTypes({
      dir,
      now,
      project,
      zones,
    },);
  }
  /**
   Kept zones of this project.
   */
  const kept = await readKeptZones(keptPath({
    dir,
    project,
  },),);
  /**
   Whether every searched zone has a young answer.
   */
  const covered = zones.every(function young(zone,) {
    /**
     This zone's answer, when one is kept.
     */
    const answer = kept.get(zone,);
    return (answer !== undefined) && isFresh({
      kept: answer,
      now,
    },);
  },);
  /**
   Types of that name the kept answer holds in the searched zones.
   */
  const known = covered
    ? zones.flatMap(function namedIn(zone,) {
      /**
       This zone's kept answer.
       */
      const answer = kept.get(zone,);
      /**
       Types the zone offers.
       */
      const offered = answer?.types ?? [];
      return offered.filter(function sameName(type,) {
        return type.name === named;
      },);
    },)
    : [];
  return (known.length > 0)
    ? known
    : await listGcloudMachineTypes({
      names: [named,],
      project,
      zones,
    },);
}

//endregion Answering a create
