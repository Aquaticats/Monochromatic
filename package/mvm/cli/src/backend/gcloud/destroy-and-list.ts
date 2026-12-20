/**
 Destroying and listing on the Google Cloud backend.

 A destroy ends every instance of the name across the selected zones, returns
 only once two reads an interval apart find the instance and its boot disk gone
 from Google Cloud's listings, and says so and names the commands a person acts
 with when it cannot confirm that. The folder this host kept under a machine's
 name is removed only after the machine is gone, as the other cloud backends do.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  DELETE_TIMEOUT_MS,
  validateGcloudName,
} from './config.ts';
import {
  destroyNotConfirmedMessage,
  listGcloudMachines,
  listGcloudMachineTypes,
  waitUntilGcloudGone,
} from './machine-presence.ts';
import { maskGcloudText, } from './masking.ts';
import {
  resolveGcloudProject,
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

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
 Every mvm-owned machine the listing holds under one unprefixed name.

 @param machines - machines read from Google Cloud's listing

 @param name - unprefixed name to find

 @returns the matching machines, in the listing's order

 @example
 ```ts
 machinesNamed({ machines, name: 'dev-01' });
 ```
 */
function machinesNamed({
  machines,
  name,
}: {
  readonly machines: readonly GcloudMachine[];
  readonly name: string;
},): readonly GcloudMachine[] {
  /**
   Full name Google Cloud knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  return machines.filter(function sameName(machine,) {
    return machine.fullName === fullName;
  },);
}

/**
 Why one `gcloud compute instances delete` did not confirm the deletion, masked
 and named by what the command did.

 @param answer - what the delete command answered

 @param project - project id to mask in the command's words

 @returns a clause naming what the command did and its masked words

 @example
 ```ts
 const reason = deleteFailureOf({ answer, project });
 ```
 */
function deleteFailureOf({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
},): string {
  /**
   What the command printed, masked.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  /**
   How the command ended.
   */
  const how = answer.timedOut
    ? 'did not finish before its deadline'
    : ((answer.status === undefined)
      ? 'ended by a signal'
      : `exited ${String(answer.status,)}`);
  return `gcloud compute instances delete ${how}${(said === '') ? '' : `: ${said}`}`;
}

/**
 Deletes one instance of the full name in one zone, naming the zone and the
 quiet flag.

 @param project - the project the command runs in

 @param fullName - full machine name to delete

 @param zone - zone the instance stands in

 @returns what the delete command answered

 @example
 ```ts
 const answer = await deleteGcloudInstance({ fullName: 'mvm-dev', project, zone: 'us-central1-a' });
 ```
 */
export function deleteGcloudInstance({
  fullName,
  project,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zone: string;
},): Promise<GcloudAnswer> {
  return runGcloud({
    args: [
      'compute',
      'instances',
      'delete',
      fullName,
      `--zone=${zone}`,
      '--quiet',
      ...project.projectArgs,
    ],
    deadlineMs: DELETE_TIMEOUT_MS,
  },);
}

//endregion Helpers

//region Destroy and list

/**
 Destroys every Google Cloud instance one word names across the selected zones
 and returns only once Google Cloud's listings have let the instances and their
 boot disks go.

 The word is a name and nothing else here: this backend knows its machines by
 the name mvm gave them, so the identifier reading is refused with a sentence
 saying so, as the Beam and Hetzner backends refuse it.

 @param by - which reading of the word the caller asked for, absent when it
 named none

 @param word - the machine's name without the mvm- prefix

 @throws Error when the identifier reading was asked for, when Google Cloud's
 listing cannot be read, when `gcloud compute instances delete` fails, when two
 reads an interval apart do not find the machine and its boot disk gone, or when
 no machine and no folder stands under the name

 @example
 ```ts
 await gcloudDestroy({ word: 'dev-01' });
 ```
 */
export async function gcloudDestroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'id') {
    throw new Error(
      `the Google Cloud backend looks no machine up by an identifier: mvm ends a Google Cloud machine by the name this tool gave it, and only the OVHcloud backend reads an identifier, so --by id ends nothing here. Name the machine instead, as mvm --backend gcloud destroy <name>, and list the names with mvm --backend gcloud list.`,
    );
  }
  validateGcloudName(word,);
  /**
   Logger scoped to this destroy so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudDestroy.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for the name.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Machines Google Cloud's listing holds now.
   */
  const machines = await listGcloudMachines({
    project,
    zones,
  },);
  /**
   Machines the listing holds under this name, one per zone that holds it.
   */
  const found = machinesNamed({
    machines,
    name: word,
  },);
  /**
   Full name Google Cloud knows the machine by.
   */
  const fullName = `${VM_PREFIX}${word}`;
  if (found.length === 0) {
    rl.info(`no Google Cloud machine is named ${fullName} any more`,);
  }
  else {
    for (const machine of found) {
      rl.info(`destroying ${fullName} in ${machine.zone}`,);
      /**
       What `gcloud compute instances delete` answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one zone's delete at a time, so a failure names its zone
      const answer = await deleteGcloudInstance({
        fullName,
        project,
        zone: machine.zone,
      },);
      if (answer.timedOut || (answer.status !== 0)) {
        throw new Error(destroyNotConfirmedMessage({
          name: word,
          reason: deleteFailureOf({
            answer,
            project,
          },),
        },),);
      }
    }
    await waitUntilGcloudGone({
      name: word,
      project,
      rl,
      zones,
    },);
    rl.info(
      `ended ${String(found.length,)} Google Cloud instance${(found.length === 1) ? '' : 's'} named ${fullName}`,
    );
    rl.info(`VM ${word} destroyed: Google Cloud's listing no longer names ${fullName}`,);
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'gcloud',
    name: word,
    rl,
  },);
  if ((found.length === 0) && (!hadFolder)) {
    throw new Error(
      `no mvm-managed Google Cloud machine named ${word}, and this host keeps no folder for it either: ${machineFolder({
        name: word,
      },)} does not exist`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${word} is left`,);
}

/**
 Destroys every mvm-owned Google Cloud machine across the selected zones and
 sweeps the folders this host kept under cloud names no machine carries any
 more.

 Every machine is removed by its full name and zone, and the listings are read
 until every one of them and its boot disk are gone. A machine whose removal
 could not be confirmed does not stop the others: its name is recorded and the
 error at the end names it with the command that ends it.

 @throws Error when any machine's removal could not be confirmed, naming each

 @example
 ```ts
 await gcloudDestroyAll();
 ```
 */
export async function gcloudDestroyAll(): Promise<void> {
  /**
   Logger scoped to this sweep so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudDestroyAll.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for every machine.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Every mvm-owned machine the listing holds.
   */
  const machines = await listGcloudMachines({
    project,
    zones,
  },);
  if (machines.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(machines.length,)} VMs`,);
  }
  /**
   Unprefixed names whose deletes were accepted, each once.
   */
  const ended: string[] = [];
  /**
   Names already added to {@link ended}.
   */
  const endedSeen = new Set<string>();
  /**
   Machines whose removal or confirmation failed, each with what was said.
   */
  const failures: {
    readonly name: string;
    readonly failure: string;
  }[] = [];
  for (const machine of machines) {
    /**
     Unprefixed name of this machine.
     */
    const name = unprefixedName(machine,);
    rl.info(`destroying ${machine.fullName} in ${machine.zone}`,);
    /**
     What `gcloud compute instances delete` answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own machine
    const answer = await deleteGcloudInstance({
      fullName: machine.fullName,
      project,
      zone: machine.zone,
    },);
    if (answer.timedOut || (answer.status !== 0)) {
      failures.push({
        failure: deleteFailureOf({
          answer,
          project,
        },),
        name,
      },);
      continue;
    }
    if (!endedSeen.has(name,)) {
      endedSeen.add(name,);
      ended.push(name,);
    }
  }
  for (const name of ended) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one name at a time, each wait bounded
      await waitUntilGcloudGone({
        name,
        project,
        rl,
        zones,
      },);
    }
    catch (error: unknown) {
      failures.push({
        failure: caughtValueText(error,),
        name,
      },);
    }
  }
  /**
   The machines the listing read before the deletes held, for the folder sweep.
   */
  const names = machines.map(function unmvm(machine,) {
    return unprefixedName(machine,);
  },);
  /**
   Folders this host kept under names no Google Cloud machine carries.
   */
  const leftovers = await cloudLeftoverNames({ machines: names, },);
  await sweepCloudMachineFolders({
    names: [
      ...names,
      ...leftovers,
    ],
    rl,
  },);
  if (failures.length > 0) {
    throw new Error(
      failures.map(function oneFailure(entry,) {
        return `the destroy of ${VM_PREFIX}${entry.name} did not confirm it gone: ${entry.failure}. It may still stand and bill; end it with: mvm --backend gcloud destroy ${entry.name}`;
      },)
        .join('\n',),
    );
  }
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
}

/**
 Lists mvm-owned Google Cloud machines with their state, size and region.

 @returns VM entries with the unprefixed name, the state Compute Engine reports
 lower-cased, the region the machine stands in, and the vCPUs and memory the
 offered machine type states when the listing offers it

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
   Machines the project lists in those zones.
   */
  const machines = await listGcloudMachines({
    project,
    zones,
  },);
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
  return machines.map(function toVmInfo(machine,) {
    /**
     Offered type record of this machine's zone and type, when one was offered.
     */
    const type = typeByNameAndZone.get(`${machine.zone}\u0000${machine.machineType}`,);
    return {
      name: unprefixedName(machine,),
      region: machine.region,
      state: machine.status,
      ...((type === undefined) ? {} : {
        memoryGiB: type.memoryGiB,
        vcpus: type.vcpus,
      }),
    };
  },);
}

/**
 Names the folders under this host's `vms` directory that no Google Cloud machine
 is behind, and removes nothing.

 @returns the folder names, in the order the directory holds them

 @example
 ```ts
 const leftovers = await gcloudLeftovers();
 ```
 */
export async function gcloudLeftovers(): Promise<readonly string[]> {
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for machines.
   */
  const zones = await resolveGcloudZones({ project, },);
  return cloudLeftoverNames({
    machines: (await listGcloudMachines({
      project,
      zones,
    },)).map(function unprefixed(machine,) {
      return unprefixedName(machine,);
    },),
  },);
}

//endregion Destroy and list
