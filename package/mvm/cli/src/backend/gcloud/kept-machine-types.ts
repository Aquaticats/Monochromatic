/**
 The machine types zones offer, kept on disk for a day so that no create,
 sizes listing or machine listing asks Google Cloud for every type of every zone
 each time.

 One file stands for each project, named by a digest so that no project id is
 written in clear, and holding only the fields mvm reads. A file that is
 absent, damaged or written by another version of mvm is read as holding
 nothing. Each zone keeps the time it was read, and a zone older than a day is
 asked again. A zone that did not answer is not kept, so it is asked again the
 next time.

 The file is written under another name and renamed into place
 ({@link writeCacheFileIntoPlace}), so a crash or two creates at once leave a
 whole file without a lock; the later of two writers wins.

 @module
 */

import { writeFile, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import packageManifest from '../../../package.json' with { type: 'json', };
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import {
  isFresh,
  keptMachineTypesDir,
  keptPath,
  readKeptZones,
  type KeptZone,
} from './kept-machine-types-file.ts';
import {
  askGcloudMachineTypes,
  listGcloudMachineTypes,
} from './list-machine-types.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';
import {
  sayGcloudZoneFailure,
  zonesNamedByFailures,
} from './zone-failures.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Answering

/**
 Tells a caller the oldest time the kept zones it is given were read.

 @param kept - kept zones the answer uses

 @param onKept - caller to tell, or omitted
 */
function sayKept({
  kept,
  onKept,
}: {
  readonly kept: readonly KeptZone[];
  readonly onKept?: (oldestReadAt: string) => void;
},): void {
  /**
   Times the used zones were read, oldest first.
   */
  const [oldest,] = kept.map(function readAtOf(zone,) {
    return zone.readAt;
  },)
    .toSorted();
  if (oldest !== undefined)
    onKept?.(oldest,);
}

/**
 The machine types of the zones, from the kept answer where it is young enough
 and from Google Cloud for the other zones, which are then kept.

 @param project - project the zones are read in

 @param zones - ordered zones to read

 @param now - moment of this read

 @param dir - folder of the kept answers

 @param onKept - told the oldest time a used zone was read, when at least one
 zone came from the kept answer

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
  onKept,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly now?: Date;
  readonly dir?: string;
  readonly ask?: typeof askGcloudMachineTypes;
  readonly onKept?: (oldestReadAt: string) => void;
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
  sayKept({
    kept: zones.flatMap(function keptOf(zone,) {
      /**
       This zone's answer, when one is kept.
       */
      const kept = fresh.get(zone,);
      return (kept === undefined) ? [] : [kept,];
    },),
    ...((onKept === undefined) ? {} : { onKept, }),
  },);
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
    // No caller needs the answer kept: the next one asks again.
    l.warn(`the machine types could not be kept, so the next read asks again: ${caughtValueText(error,)}`,);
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
 One machine type a caller needs: its name, and its zone when the caller needs
 it in that zone and no other.

 @example
 ```ts
 const wanted: WantedGcloudMachineType = { name: 'e2-medium', zone: 'us-central1-a' };
 ```
 */
export type WantedGcloudMachineType = {
  readonly name: string;
  readonly zone?: string;
};

/**
 The one answer to which machine types zones offer, for a create, a sizes
 listing and a machine listing.

 With no type wanted, every type of the zones, through the kept answer. With
 types wanted, the kept answer's records of those names when every zone is young
 and each wanted type stands in it, asked by name otherwise and not kept, since a
 type may be newer than the kept answer.

 @param wanted - types the caller needs, or empty for every type

 @param project - project the zones are read in

 @param zones - ordered zones to read

 @param now - moment of this read

 @param dir - folder of the kept answers

 @param onKept - told the oldest time a used zone was read, when the answer came
 wholly or partly from the kept one

 @returns the types to choose from

 @example
 ```ts
 const types = await gcloudMachineTypes({ wanted: [], project, zones });
 ```
 */
export async function gcloudMachineTypes({
  wanted,
  project,
  zones,
  now = new Date(),
  dir = keptMachineTypesDir(),
  onKept,
}: {
  readonly wanted: readonly WantedGcloudMachineType[];
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly now?: Date;
  readonly dir?: string;
  readonly onKept?: (oldestReadAt: string) => void;
},): Promise<readonly GcloudMachineType[]> {
  if (wanted.length === 0) {
    return await keptGcloudMachineTypes({
      dir,
      now,
      ...((onKept === undefined) ? {} : { onKept, }),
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
   Young answers of the searched zones, one for each zone that has one.
   */
  const young = zones.flatMap(function youngOf(zone,) {
    /**
     This zone's answer, when one is kept.
     */
    const answer = kept.get(zone,);
    if ((answer === undefined) || (!isFresh({
      kept: answer,
      now,
    },)))
      return [];
    return [answer,];
  },);
  /**
   Names wanted, each once.
   */
  const names = new Set(wanted.map(function nameOf(type,) {
    return type.name;
  },),);
  /**
   Types of those names the young answers hold.
   */
  const known = young.flatMap(function namedIn(answer,) {
    return answer.types
      .filter(function named(type,) {
        return names.has(type.name,);
      },);
  },);
  /**
   Whether every searched zone is young and every wanted type stands in one.
   */
  const covered = (young.length === zones.length)
    && wanted.every(function held(needed,) {
      return known.some(function meets(type,) {
        return (type.name === needed.name)
          && ((needed.zone === undefined) || (type.zone === needed.zone));
      },);
    },);
  if (!covered) {
    return await listGcloudMachineTypes({
      names: [...names,],
      project,
      zones,
    },);
  }
  sayKept({
    kept: young,
    ...((onKept === undefined) ? {} : { onKept, }),
  },);
  return known;
}

//endregion Answering
