/**
 The files the machine types zones offer are kept in: where they stand, how one
 is read, how old an answer may be, and throwing one away. The rules of the kept
 answer are told in `kept-machine-types.ts`, which asks and writes.

 @module
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { CACHE_DIR, } from '../../config.ts';
import {
  isKeptAnswerFresh,
  keptAnswerPath,
} from '../kept-answer-file.ts';
import { isRecord, } from './record-fields.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';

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
 Shape of the kept file, part of its name. Every worktree's build of mvm shares
 the one cache folder, so a file is told apart by the shape of what it holds and
 not by the version of the package that wrote it: told apart by version, each
 build read another's file as holding nothing and asked for every type of every
 zone again. Raise it when a kept record gains a field or changes a meaning.
 */
const KEPT_SHAPE = 2;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 What one zone answered, and when.
 */
export type KeptZone = {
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

 @example
 ```ts
 const path = keptPath({ dir: keptMachineTypesDir(), project });
 ```
 */
export function keptPath({
  dir,
  project,
}: {
  readonly dir: string;
  readonly project: GcloudProject;
},): string {
  return keptAnswerPath({
    dir,
    key: project.id,
    shape: KEPT_SHAPE,
  });
}

//endregion Constants and types

//region Reading and writing

/**
 Whether a parsed value is one machine type as this module writes it.

 @param value - parsed JSON value

 @returns whether every field mvm reads is there
 */
function isKeptType(value: unknown,): value is GcloudMachineType {
  return isRecord(value,)
    && ((typeof value.name) === 'string')
    && ((typeof value.zone) === 'string')
    && ((typeof value.region) === 'string')
    && ((typeof value.vcpus) === 'number')
    && ((typeof value.memoryGiB) === 'number')
    && ((value.architecture === undefined) || ((typeof value.architecture) === 'string'))
    && Array.isArray(value.accelerators,)
    && value.accelerators
      .every(function isText(accelerator,) {
        return (typeof accelerator) === 'string';
      },);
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

 @returns the kept zones, or none when the file is absent or damaged

 @example
 ```ts
 const zones = await readKeptZones(path);
 ```
 */
export async function readKeptZones(path: string,): Promise<ReadonlyMap<string, KeptZone>> {
  try {
    /**
     Parsed content of the file.
     */
    const file: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if ((!isRecord(file,))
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

 @example
 ```ts
 const young = isFresh({ kept, now: new Date() });
 ```
 */
export function isFresh({
  kept,
  now,
}: {
  readonly kept: KeptZone;
  readonly now: Date;
},): boolean {
  return isKeptAnswerFresh({
    maxAgeMs: KEPT_MACHINE_TYPES_MAX_AGE_MS,
    now,
    readAt: kept.readAt,
  });
}

/**
 Throws one project's kept answer away, after Google Cloud refused a type or a
 zone as unknown, so that the next read asks anew.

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
