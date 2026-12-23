/**
 Listing mvm-owned Google Cloud machines with their state, size and region, and
 keeping verified rows beside any record that could not be read.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { sweepGcloudFoldersOfGoneMachines, } from './leftover-folders.ts';
import {
  INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
  listGcloudMachineTypes,
  readGcloudMachines,
} from './machine-presence.ts';
import { resolveGcloudProject, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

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
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for machines.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Readable machines and row failures of the listing.
   */
  const {
    machines,
    problems,
  } = await readGcloudMachines({
    project,
    zones,
  },);
  if ((problems.length > 0) && (machines.length === 0)) {
    /**
     First failing record when no owned machine was readable.
     */
    const [firstProblem,] = problems;
    if (firstProblem !== undefined)
      throw firstProblem;
  }
  /**
   Machine types offered in those zones, read best effort to show each machine's size.
   */
  const offered: Awaited<ReturnType<typeof listGcloudMachineTypes>> = await (async function readTypes(): Promise<Awaited<ReturnType<typeof listGcloudMachineTypes>>> {
    try {
      return await listGcloudMachineTypes({
        project,
        zones,
      },);
    }
    catch (error: unknown) {
      // A type listing this display read could not answer leaves the sizes unstated, not the listing failed.
      if (!(Error.isError(error,)))
        throw error;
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
  if (problems.length > 0) {
    throw new IncompleteListingError({
      machines: rows,
      unavailable: INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE,
    },);
  }
  /**
   Logger scoped to this listing so a folder sweep is attributable.
   */
  const rl = tagged({
    tag: gcloudList.name,
    l,
  },);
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
