/**
 Listing mvm-owned Google Cloud machines with their state, size and region, and
 keeping verified rows beside any record that could not be read.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  IncompleteListingError,
  UnreadPlacesListingError,
} from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { sweepGcloudFoldersOfGoneMachines, } from './leftover-folders.ts';
import {
  INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
  readGcloudMachines,
} from './machine-presence.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import type {
  GcloudMachine,
  GcloudMachineType,
} from './types.ts';
import {
  sayGcloudZoneFailure,
  zonesNamedByFailures,
} from './zone-failures.ts';
import { resolveGcloudProjectAndZones, } from './zones.ts';

//region Listing

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: gcloudList.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 The unprefixed name of one Google Cloud machine whose full name carries mvm's
 prefix.

 @param machine - machine read from Google Cloud's listing

 @returns the name without the mvm- prefix

 @example
 ```ts
 unprefixedName(machine); // 'dev-01'
 ```
 */
function unprefixedName(machine: GcloudMachine,): string {
  return machine.fullName
    .startsWith(VM_PREFIX,)
    ? machine.fullName
      .slice(VM_PREFIX.length,)
    : machine.fullName;
}

/**
 Lists mvm-owned Google Cloud machines with their state, size and region.

 @returns VM entries with the unprefixed name, the state Compute Engine reports
 lower-cased, the region the machine stands in, and the vCPUs and memory the
 offered machine type states when the listing offers it

 @throws Error when the command fails, does not answer in time, prints
 something other than the JSON list mvm reads, or no owned machine could be read

 @throws IncompleteListingError when readable machines stand beside an owned or
 unidentifiable record that could not be read

 @example
 ```ts
 const vms = await gcloudList();
 ```
 */
export async function gcloudList(): Promise<readonly VmInfo[]> {
  /**
   The project the commands run in and the ordered zones searched.
   */
  const {
    project,
    zones,
  } = await resolveGcloudProjectAndZones();
  /**
   Readable machines and row failures of the listing.
   */
  const {
    machines,
    onlyZonesUnread,
    problems,
  } = await readGcloudMachines({
    project,
    zones,
  },);
  /**
   Logger scoped to this listing so its steps are attributable.
   */
  const rl = tagged({
    tag: gcloudList.name,
    l,
  },);
  if ((!onlyZonesUnread)
    && (problems.length > 0)
    && (machines.length === 0)) {
    /**
     First failure when no owned machine was readable.
     */
    const [firstProblem,] = problems;
    if (firstProblem !== undefined)
      throw firstProblem;
  }
  for (const problem of problems) {
    sayGcloudZoneFailure({
      failure: problem,
      rl,
    },);
  }
  /**
   Types of the listed machines, read best effort to show each machine's size,
   from the kept answer or asked by name in their zones only; no machine means no
   question, and no type wanted would read every type.
   */
  const offered: readonly GcloudMachineType[] = await (async function readTypes(): Promise<readonly GcloudMachineType[]> {
    if (machines.length === 0)
      return [];
    try {
      return await gcloudMachineTypes({
        wanted: machines.map(function typeOf(machine,) {
          return {
            name: machine.machineType,
            zone: machine.zone,
          };
        },),
        project,
        zones: [...new Set(machines.map(function zoneOf(machine,) {
          return machine.zone;
        },),),],
      },);
    }
    catch (error: unknown) {
      // A type listing this display read could not answer leaves the sizes unstated, not the listing failed.
      rl.warn(`the sizes of the listed machines could not be read: ${caughtValueText(error,)}`,);
      return [];
    }
  })();
  /**
   Offered type records by zone and name, so a listed machine names its size.
   */
  const typeByNameAndZone = new Map(offered.map(function pair(type,) {
    return [
      `${type.zone}\u0000${type.name}`,
      type,
    ] as const;
  },),);
  /**
   Display rows of every readable machine, with its offered size when known.
   */
  const rows: readonly VmInfo[] = machines.map(function toVmInfo(machine,): VmInfo {
    /**
     Offered type record of this machine's zone and type, when one was offered.
     */
    const type = typeByNameAndZone.get(`${machine.zone}\u0000${machine.machineType}`,);
    return {
      name: unprefixedName(machine,),
      region: machine.region,
      state: machine.status,
      ...((machine.terminatesAt === undefined) ? {} : { terminatesAt: machine.terminatesAt, }),
      ...((type === undefined) ? {} : {
        memoryGiB: type.memoryGiB,
        vcpus: type.vcpus,
      }),
    };
  },);
  if (onlyZonesUnread) {
    throw new UnreadPlacesListingError({
      machines: rows,
      // The zones the failures name, when every one names its zone.
      ...zonesNamedByFailures({
        failures: problems,
        zones,
      },),
      unavailable: INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
    },);
  }
  if (problems.length > 0) {
    throw new IncompleteListingError({
      machines: rows,
      unavailable: INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
    },);
  }
  await sweepGcloudFoldersOfGoneMachines({
    machines: rows.map(function nameOf(row,) {
      return row.name;
    },),
    project,
    rl,
    zones,
  },);
  return rows;
}

//endregion Listing
