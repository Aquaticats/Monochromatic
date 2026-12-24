/**
 Asking Google Cloud which machine types zones offer: every type, or only the
 named ones.

 A zone that does not answer is said as a warning, since what the other zones
 offer is still what a person can use.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { LIST_TIMEOUT_MS, } from './config.ts';
import {
  GCLOUD_KEEP_WARNINGS,
  gcloudZonesArgument,
} from './listing-arguments.ts';
import { machineTypesFromListAnswer, } from './records.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachineType, } from './types.ts';
import {
  gcloudZoneFailuresOf,
  sayGcloudZoneFailure,
  type GcloudZoneFailureError,
} from './zone-failures.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Whether a word can stand inside a `gcloud` filter's list of names as it is.

 @param name - candidate machine type name

 @returns whether every character is a lowercase letter, a digit or a hyphen
 */
function isTypeName(name: string,): boolean {
  /**
   Characters of the name.
   */
  const characters = name.split('',);
  return (name !== '') && characters.every(function nameCharacter(c,) {
    return ((c >= 'a') && (c <= 'z'))
      || ((c >= '0') && (c <= '9'))
      || (c === '-');
  },);
}

/**
 The filter asking Google Cloud for the named machine types only.

 @param names - type names asked for, or omitted

 @returns the `--filter=` word, or no word when the question stays unnarrowed

 @example
 ```ts
 typeNameFilter(['e2-medium']); // ['--filter=name=(e2-medium)']
 ```
 */
function typeNameFilter(names?: readonly string[],): readonly string[] {
  if ((names === undefined)
    || (names.length === 0)
    || (!names.every(isTypeName,)))
    return [];
  return [`--filter=name=(${names.join(' ',)})`,];
}

/**
 Asks one `gcloud compute machine-types list` across the zones, keeping what the
 answering zones offer apart from the zones that did not answer.

 @param project - the project the command runs in

 @param zones - zones to search

 @param deadlineMs - milliseconds the listing command may take

 @param names - type names asked for, or omitted for every type; a name holding a
 character no machine type name has leaves the question unnarrowed

 @returns the types in the order gcloud listed them, and the zone failures

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const { types, failures } = await askGcloudMachineTypes({ project, zones });
 ```
 */
export async function askGcloudMachineTypes({
  names,
  project,
  zones,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly names?: readonly string[];
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly deadlineMs?: number;
},): Promise<{
  readonly types: readonly GcloudMachineType[];
  readonly failures: readonly GcloudZoneFailureError[];
}> {
  /**
   What the machine-types listing answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'machine-types',
      'list',
      ...project.projectArgs,
      gcloudZonesArgument(zones,),
      ...typeNameFilter(names,),
      GCLOUD_KEEP_WARNINGS,
    ],
    deadlineMs,
  },);
  return {
    failures: gcloudZoneFailuresOf({
      answer,
      project: project.id,
      what: 'machine-types list',
    },),
    types: machineTypesFromListAnswer({
      answer,
      project: project.id,
    },),
  };
}

/**
 Every machine type offered in the selected zones, read from one `gcloud compute
 machine-types list` call.

 @param project - the project the command runs in

 @param zones - zones to search

 @param deadlineMs - milliseconds the listing command may take

 @param names - type names asked for, or omitted for every type; a name holding a
 character no machine type name has leaves the question unnarrowed

 @returns every offered machine type, in the order gcloud listed them

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const types = await listGcloudMachineTypes({ project, zones });
 ```
 */
export async function listGcloudMachineTypes({
  names,
  project,
  zones,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly names?: readonly string[];
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly deadlineMs?: number;
},): Promise<readonly GcloudMachineType[]> {
  /**
   Types the answering zones offer, and the zones that did not answer.
   */
  const {
    types,
    failures,
  } = await askGcloudMachineTypes({
    deadlineMs,
    ...((names === undefined) ? {} : { names, }),
    project,
    zones,
  },);
  for (const failure of failures) {
    sayGcloudZoneFailure({
      failure,
      rl: l,
    },);
  }
  return types;
}
