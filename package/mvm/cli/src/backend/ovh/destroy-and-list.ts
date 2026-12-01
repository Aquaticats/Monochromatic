/**
 Destroying and listing, on the OVHcloud backend: what a destroy ends at the
 provider and on this host, and what the project's listing says.

 A destroy returns only once the project's listing has let its machine go and the
 machine's own record answers no machine, which takes two reads an interval
 apart, and it removes the folder this host kept under that name, because a
 machine that is gone at the provider is what a folder left here names. A sweep
 deletes every mvm-owned instance, sweeps the snapshots an interrupted clone
 could have left, and removes the folders under names no instance carries any
 more.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import {
  deleteInstance,
  deleteSnapshot,
  listFlavors,
  listSnapshots,
} from './api-resources.ts';
import { validateOvhName, } from './config.ts';
import { waitUntilDeleted, } from './delete-wait.ts';
import {
  listMvmInstances,
  mvmInstancesNamed,
} from './instances.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Destroy and list

/**
 Destroys one mvm-owned instance by name. A stopped instance still bills, so this
 is the only operation that ends a machine's cost, and it returns only once the
 project's listing has let the machine go and the machine's own record answers no
 machine, on two reads an interval apart.

 An instance the project no longer holds is not a reason to stop: the folder this
 host kept under that name is what is left of the machine, and this removes it.
 Only a name the project does not hold and this host has no folder for is
 refused, so a mistyped name still says so.
 
 @param name - VM name without the mvm- prefix
 
 @throws Error when no instance and no folder has that name, when the folder holds
 a local machine's records, or when the project still lists the instance after
 {@link waitUntilDeleted}'s own bound (`DELETE_TIMEOUT_MS` in `./delete-wait.ts`)
 
 @example
 ```ts
 await ovhDestroy({ name: 'dev-01' });
 ```
 */
export async function ovhDestroy({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  validateOvhName(name,);
  /**
   Logger scoped to this destroy so steps are namespaced.
   */
  const rl = tagged({
    tag: ovhDestroy.name,
    l,
  },);
  /**
   Target instance, resolved prefix-scoped and exact, or none when the project no
   longer holds a machine of that name.
   */
  const [instance,] = await mvmInstancesNamed({ name, },);
  if (instance === undefined) {
    rl.info(`no OVHcloud instance is named ${name} any more`,);
  }
  else {
    rl.info(`destroying ${name} (id ${instance.id})`,);
    await deleteInstance({ instanceId: instance.id, },);
    rl.info(
      `OVHcloud accepted the delete of ${name}; waiting for the project's listing to let it go`,
    );
    await waitUntilDeleted({
      instances: [
        {
          id: instance.id,
          name,
        },
      ],
    },);
    rl.info(`VM ${name} destroyed: the project's listing has let it go and its own record answers no machine`,);
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'ovh',
    name,
    rl,
  },);
  if ((instance === undefined) && (!hadFolder)) {
    throw new Error(
      `no mvm-managed OVHcloud instance named ${name}, and this host keeps no folder for it either`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${name} is left`,);
}

/**
 Destroys every mvm-owned instance, then every snapshot whose name carries the
 tool's prefix, so an interrupted clone cannot leave one billing per GB per month.
 Both passes are scoped by the name prefix, never by region.

 Every delete is sent before any of them is waited on, so the machines delete
 in parallel and the wait reads the project's listing once per interval rather
 than once per machine.
 
 @throws Error when a delete fails, or when the project still lists a deleted
 machine after {@link waitUntilDeleted}'s own bound (`DELETE_TIMEOUT_MS` in
 `./delete-wait.ts`)
 
 @example
 ```ts
 await ovhDestroyAll();
 ```
 */
export async function ovhDestroyAll(): Promise<void> {
  /**
   Logger scoped to this bulk destroy so steps are namespaced.
   */
  const rl = tagged({
    tag: ovhDestroyAll.name,
    l,
  },);
  /**
   Every instance mvm owns, the only deletion scope.
   */
  const instances = await listMvmInstances();
  if (instances.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(instances.length,)} VMs`,);
    for (const instance of instances) {
      // oxlint-disable-next-line no-await-in-loop -- sequential to avoid hammering the API
      await deleteInstance({ instanceId: instance.id, },);
    }
    rl.info(
      `OVHcloud accepted every delete; waiting for the project's listing to let them go`,
    );
    await waitUntilDeleted({
      instances: instances.map(function awaitingDeletion(instance,) {
        return {
          id: instance.id,
          name: instance.name
            .slice(VM_PREFIX.length,),
        };
      },),
    },);
  }
  /**
   Snapshots carrying the tool's prefix; swept so an interrupted clone cannot leak one.
   */
  const snapshots = await listSnapshots();
  for (const snapshot of snapshots) {
    if (!snapshot.name
      .startsWith(VM_PREFIX,)) {
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- sequential to avoid hammering the API
    await deleteSnapshot({ imageId: snapshot.id, },);
  }
  /**
   The listing this sweep read, which decides which folders it may remove: the
   machines it deleted, and the names no instance carried before the deletes.
   */
  const machines = instances.map(function unprefixed(instance,) {
    return instance.name
      .slice(VM_PREFIX.length,);
  },);
  /**
   Folders this host kept under names no instance carries.
   */
  const leftovers = await cloudLeftoverNames({ machines, },);
  await sweepCloudMachineFolders({
    names: [
      ...machines,
      ...leftovers,
    ],
    rl,
  },);
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
}

/**
 Lists the instances mvm owns with their state and the size they run.
 
 The size is read from the flavor each instance names, in that instance's own
 region, because a flavor identifier means nothing in another region. One flavor
 list is read per region in play, never one per instance.
 
 @returns VM entries with the unprefixed name, the region each stands in, the
 lower-cased OVHcloud status, and the flavor's virtual CPUs and memory where the
 region still lists it
 
 @example
 ```ts
 const vms = await ovhList();
 ```
 */
export async function ovhList(): Promise<readonly VmInfo[]> {
  /**
   Instances mvm owns, of those the project holds.
   */
  const owned = await listMvmInstances();
  /**
   Regions the listed instances run in, each read once.
   */
  const regions = [...new Set(owned.map(function regionOf(instance,) {
    return instance.region;
  },),),];
  /**
   Each region's flavors, by region name, so an instance's flavor id resolves.
   */
  const flavorsByRegion = new Map(
    await Promise.all(regions.map(async function readRegion(region,) {
      return [
        region,
        await listFlavors({ region, },),
      ] as const;
    },),),
  );
  return owned.map(function toVmInfo(instance,) {
    /**
     Flavor the instance names, when its region still lists it.
     */
    const flavor = flavorsByRegion.get(instance.region,)
      ?.find(function sameId(candidate,) {
        return candidate.id === instance.flavorId;
      },);
    return {
      name: instance.name
        .slice(VM_PREFIX.length,),
      region: instance.region,
      state: instance.status
        .toLowerCase(),
      ...((flavor === undefined) ? {} : { memoryGiB: flavor.ram, }),
      ...((flavor === undefined) ? {} : { vcpus: flavor.vcpus, }),
    };
  },);
}

//endregion Destroy and list
