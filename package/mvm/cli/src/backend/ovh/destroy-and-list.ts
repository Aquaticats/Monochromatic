/**
 Destroying and listing, on the OVHcloud backend: what a destroy ends at the
 provider and on this host, and what the project's listing says.

 A destroy returns only once two reads an interval apart find its machines gone
 from the project's listing and their own records, and it removes the folder this
 host kept under that name only when no listed machine holds the name any more,
 because a machine that is gone at the provider is what a folder left here names.
 A sweep deletes every mvm-owned instance, sweeps the snapshots an interrupted
 clone could have left, and removes the folders under names no instance carries
 any more.

 The one read of the project's listing that resolves the word a destroy was given
 goes through `./resolving-reads.ts`: a read the provider did not answer is sent
 again, three reads at most, and a bound every read failed at ends the destroy
 before any delete is sent, saying that no machine was touched.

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
import {
  endEveryMachine,
  standingMachinesSentence,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  deleteInstance,
  deleteSnapshot,
  listFlavors,
  listSnapshots,
} from './api-resources.ts';
import { validateOvhName, } from './config.ts';
import {
  type DeletedInstance,
  waitUntilDeleted,
} from './delete-wait.ts';
import {
  ovhDestroyTarget,
  type OvhDestroyTarget,
} from './destroy-target.ts';
import {
  incompleteInstanceListingError,
} from './instance-rows.ts';
import {
  listMvmInstances,
  mvmInstances,
  mvmNamedIn,
  readCompleteInstanceListing,
  readVerifiedInstanceListing,
} from './instances.ts';
import type {
  OvhFlavor,
  OvhInstance,
} from './types.ts';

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
 Destroys the machines one word names on OVHcloud. A stopped instance still bills,
 so this is the only operation that ends a machine's cost, and it returns only once
 two reads an interval apart find the machines gone from the project's listing and
 from their own records.

 The word is read once, against the project's listing: a name, which ends every
 machine the listing holds under it, or an identifier, which ends the one machine
 OVHcloud numbers that way (`./destroy-target.ts`). A machine the project no longer
 holds is not a reason to stop: the folder this host kept under that name is what
 is left of the machine, and this removes it. Only a name the project does not
 hold and this host has no folder for is refused, so a mistyped name still says so.

 The folder goes only when no listed machine holds its name any more, because the
 folder belongs to the name and not to one machine of it: ending one of two
 machines of a name leaves the folder where it stands.

 @param by - which reading of the word the caller asked for, absent when it named
 none

 @param word - the one word naming the machines: a name, or an identifier when `by`
 is `'id'`

 @throws Error when no instance and no folder has that name, when the word names a
 machine two ways and the caller asked for no reading, when the identifier reading
 names an identifier no machine the backend owns carries, when the folder holds a
 local machine's records, when the project's listing gave no answer to any read of
 it, or when the project still lists a deleted machine after
 {@link waitUntilDeleted}'s own bound (`DELETE_TIMEOUT_MS` in `./delete-wait.ts`)

 @example
 ```ts
 await ovhDestroy({ word: 'dev-01' });
 await ovhDestroy({ by: 'id', word: 'instance-dev' });
 ```
 */
export async function ovhDestroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'ovh', },);
  /**
   Logger scoped to this destroy so steps are namespaced.
   */
  const rl = tagged({
    tag: ovhDestroy.name,
    l,
  },);
  /**
   The project's listing, which is where both readings of the word are looked up.
   It is read through `./resolving-reads.ts`'s bound, so a listing the provider
   did not answer ends this destroy before any delete is sent, with the sentence
   that says no machine was touched and the command can be run again.
   */
  const listed = await readCompleteInstanceListing();
  /**
   The reading taken, the machines it ends and the name this host's folder carries.
   */
  const target = ovhDestroyTarget({
    ...(by === undefined ? {} : { by, }),
    instances: listed,
    word,
  },);
  /**
   How many machines the reading ends, which says whether anything was deleted at
   all and which sentence the logs carry.
   */
  const machineCount = target.instances
    .length;
  if (target.by === 'name') {
    validateOvhName(target.name,);
  }
  if (machineCount
    === 0) {
    rl.info(`no OVHcloud instance is named ${target.name} any more`,);
  }
  /**
   The project's listing once the deletes have gone through, which says whether a
   machine still holds the name this host's folder stands under.
   */
  const listing = (machineCount
    === 0)
    ? listed
    : await deleteAndWait({
      rl,
      target,
    },);
  /**
   The machines the listing still holds under that name.
   */
  const stillNamed = mvmNamedIn({
    instances: listing,
    name: target.name,
  },);
  if (stillNamed.length
    > 0) {
    rl.info(
      `this host keeps ${machineFolder({
        name: target.name,
      },)} because the project's listing still holds ${String(stillNamed.length,)} machine(s) named ${target.name}: the folder belongs to the name, so it goes when no machine holds that name any more`,
    );
    return;
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'ovh',
    name: target.name,
    rl,
  },);
  if ((machineCount
    === 0)
    && (!hadFolder)) {
    throw new Error(
      `no mvm-managed OVHcloud instance named ${target.name}, and this host keeps no folder for it either: ${machineFolder({
        name: target.name,
      },)} does not exist`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${target.name} is left`,);
}

/**
 Deletes every machine of a resolved target, then waits for the project's listing
 to let all of them go.

 Every delete is sent before any of them is waited on, so a name two machines hold
 deletes both without one read of the listing per machine.

 @param rl - tagged logger the steps are reported through

 @param target - the reading taken, the machines it ends and the name its messages use

 @returns every instance of the project, as the read that let the machines go found it

 @throws Error when the project still lists a deleted machine after
 {@link waitUntilDeleted}'s own bound (`DELETE_TIMEOUT_MS` in `./delete-wait.ts`)

 @example
 ```ts
 const listing = await deleteAndWait({ rl, target });
 ```
 */
async function deleteAndWait({
  rl,
  target,
}: {
  readonly rl: {
    readonly info: (message: string,) => void;
  };
  readonly target: OvhDestroyTarget;
},): Promise<readonly OvhInstance[]> {
  /**
   How many machines this delete ends, which decides the two sentences around it.
   */
  const machineCount = target.instances
    .length;
  /**
   The machines the wait reads the project's listing for, each under the name this
   destroy's messages use.
   */
  const deleted: DeletedInstance[] = [];
  for (const instance of target.instances) {
    rl.info(`destroying ${target.name} (id ${instance.id})`,);
    // oxlint-disable-next-line no-await-in-loop -- sequential so each line names the machine it deleted
    await deleteInstance({ instanceId: instance.id, },);
    deleted.push({
      id: instance.id,
      name: target.name,
    },);
  }
  rl.info(acceptedSentence({
    machineCount,
    name: target.name,
  },),);
  /**
   The listing that let the machines go.
   */
  const listing = await waitUntilDeleted({ instances: deleted, },);
  rl.info((machineCount
    === 1)
    ? `VM ${target.name} destroyed: the project's listing has let it go and its own record answers no machine`
    : `every VM named ${target.name} destroyed: the project's listing has let them go and their own records answer no machine`,);
  return listing;
}

/**
 Says what OVHcloud accepted, in the singular for one machine and the plural for
 several, so one line stands where a sweep of a shared name ends more than one.

 @param machineCount - how many machines the delete ends

 @param name - the name the machines carry, without the mvm- prefix

 @returns the sentence the destroy logs before it waits

 @example
 ```ts
 acceptedSentence({ machineCount: 2, name: 'dev' });
 ```
 */
function acceptedSentence({
  machineCount,
  name,
}: {
  readonly machineCount: number;
  readonly name: string;
},): string {
  if (machineCount === 1) {
    return `OVHcloud accepted the delete of ${name}; waiting for the project's listing to let it go`;
  }
  return `OVHcloud accepted the deletes of ${String(machineCount,)} machines named ${name}; waiting for the project's listing to let them go`;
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
  /**
   Machines whose delete OVHcloud accepted.
   */
  const deleted: OvhInstance[] = [];
  /**
   Why a delete did not get sent.
   */
  const deleteFailures: string[] = [];
  /**
   Why the wait did not confirm the accepted deletes, when it failed.
   */
  let waitFailure: unknown;
  if (instances.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(instances.length,)} VMs`,);
    deleteFailures.push(...await endEveryMachine({
      end: async function deleteOne(instance) {
        await deleteInstance({ instanceId: instance.id, },);
        deleted.push(instance,);
      },
      machines: instances,
      nameOf: function nameOf(instance,) {
        return instance.name
          .slice(VM_PREFIX.length,);
      },
    },),);
    if (deleteFailures.length === 0) {
      rl.info(
        `OVHcloud accepted every delete; waiting for the project's listing to let them go`,
      );
    }
    if (deleted.length > 0) {
      try {
        await waitUntilDeleted({
          instances: deleted.map(function awaitingDeletion(instance,) {
            return {
              id: instance.id,
              name: instance.name
                .slice(VM_PREFIX.length,),
            };
          },),
        },);
      }
      catch (error: unknown) {
        waitFailure = error;
      }
    }
  }
  /**
   Snapshots carrying the tool's prefix; swept so an interrupted clone cannot leak one.
   */
  const snapshots = await listSnapshots();
  const snapshotFailures = await endEveryMachine({
    end: async function deleteOne(snapshot) {
      await deleteSnapshot({ imageId: snapshot.id, },);
    },
    machines: snapshots.filter(function mvmSnapshot(snapshot,) {
      return snapshot.name
        .startsWith(VM_PREFIX,);
    },),
    nameOf: function nameOf(snapshot,) {
      return snapshot.name;
    },
  },);
  /**
   Names every listed machine carried, so no folder of one still standing is swept.
   */
  const listedNames = instances.map(function unprefixed(instance,) {
    return instance.name
      .slice(VM_PREFIX.length,);
  },);
  /**
   The machines whose delete this sweep confirmed gone.
   */
  const confirmed = (waitFailure === undefined)
    ? deleted.map(function unprefixed(instance,) {
      return instance.name
        .slice(VM_PREFIX.length,);
    },)
    : [];
  /**
   Folders this host kept under names no instance carries.
   */
  const leftovers = await cloudLeftoverNames({ machines: listedNames, },);
  await sweepCloudMachineFolders({
    names: [
      ...confirmed,
      ...leftovers,
    ],
    rl,
  },);
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
  const failures = [...deleteFailures, ...snapshotFailures,];
  if ((failures.length > 0) || (waitFailure !== undefined)) {
    throw new Error([
      ...((failures.length === 0) ? [] : [standingMachinesSentence(failures,),]),
      ...((waitFailure === undefined) ? [] : [caughtValueText(waitFailure,),]),
    ].join('. ',),);
  }
}

/**
 Whether a raw flavor row names the flavor an instance carries.

 @param candidate - row in a region's flavor list

 @param id - flavor identifier the instance names

 @returns whether the row is an object carrying that identifier

 @example
 ```ts
 hasFlavorId({ candidate: { id: 'd2-2' }, id: 'd2-2' }); // true
 ```
 */
function hasFlavorId({
  candidate,
  id,
}: {
  readonly candidate: unknown;
  readonly id: string;
},): boolean {
  if ((typeof candidate) !== 'object') {
    return false;
  }
  if (candidate === null) {
    return false;
  }
  if (!('id' in candidate)) {
    return false;
  }
  return candidate.id === id;
}

/**
 Lists the instances mvm owns with their state and the size they run.
 
 The size is read from the flavor each instance names, in that instance's own
 region, because a flavor identifier means nothing in another region. One flavor
 list is read per region in play, never one per instance.
 
 Every entry carries OVHcloud's identifier for the instance, because a listing with
 two rows of one name is the one listing where a person has to tell the rows apart;
 `mvm list` prints it on exactly those rows.

 A row this backend cannot read, or a region whose flavor list read fails, leaves
 every verified machine row in {@link IncompleteListingError} with the sizes its
 regions could still supply, and never discards the other rows or regions.

 @returns VM entries with the unprefixed name, the identifier OVHcloud gave it, the
 region each stands in, the lower-cased OVHcloud status, and the flavor's virtual
 CPUs and memory where the region still lists it

 @throws {@link IncompleteListingError} when an unreadable row or a failed region
 flavor read leaves the listing incomplete
 
 @example
 ```ts
 const vms = await ovhList();
 ```
 */
export async function ovhList(): Promise<readonly VmInfo[]> {
  /**
   Logger scoped to this listing so a failed region read is attributable.
   */
  const rl = tagged({
    tag: ovhList.name,
    l,
  },);
  /**
   Verified raw rows and how many rows could not be read.
   */
  const listing = await readVerifiedInstanceListing();
  /**
   Instances mvm owns, of the verified rows the project holds.
   */
  const owned = mvmInstances({ instances: listing.readable, },);
  /**
   Regions the listed instances run in, each read once.
   */
  const regions = [...new Set(owned.map(function regionOf(instance,) {
    return instance.region;
  },),),];
  /**
   Each region's flavor answer, kept apart so one refusal leaves the other regions
   and every machine row standing.
   */
  const flavorReads = await Promise.all(regions.map(async function readRegion(region,) {
    try {
      /**
       Flavor list as the provider answered this region.
       */
      const flavors = await listFlavors({ region, },);
      if (!Array.isArray(flavors,)) {
        rl.warn(`the flavor list for region ${region} was not a list; that region's sizes are unavailable`,);
        return {
          region,
          status: 'failed' as const,
        };
      }
      return {
        flavors,
        region,
        status: 'ok' as const,
      };
    }
    catch (error: unknown) {
      rl.warn(`could not read the flavor list for region ${region}; that region's sizes are unavailable: ${caughtValueText(error,)}`,);
      return {
        region,
        status: 'failed' as const,
      };
    }
  },),);
  /**
   Readable flavor lists by region name, so an instance's flavor id resolves.
   */
  const flavorsByRegion = new Map<string, readonly OvhFlavor[]>();
  /**
   Regions whose flavor list could not be read.
   */
  let failedFlavorRegionCount = 0;
  for (const read of flavorReads) {
    if (read.status === 'failed') {
      failedFlavorRegionCount += 1;
      continue;
    }
    flavorsByRegion.set(
      read.region,
      read.flavors,
    );
  }
  /**
   Display rows built from every verified machine, sized where its region answered.
   */
  const vms = owned.map(function toVmInfo(instance,) {
    /**
     Flavor the instance names, when its region answered with it.
     */
    const flavor = flavorsByRegion.get(instance.region,)
      ?.find(function sameId(candidate,) {
        return hasFlavorId({
          candidate,
          id: instance.flavorId,
        },);
      },);
    return {
      identifier: instance.id,
      name: instance.name
        .slice(VM_PREFIX.length,),
      region: instance.region,
      state: instance.status
        .toLowerCase(),
      ...((flavor === undefined) ? {} : { memoryGiB: flavor.ram, }),
      ...((flavor === undefined) ? {} : { vcpus: flavor.vcpus, }),
    };
  },);
  if ((listing.unreadableCount > 0) || (failedFlavorRegionCount > 0)) {
    throw incompleteInstanceListingError({
      failedFlavorRegionCount,
      machines: vms,
      unreadableRowCount: listing.unreadableCount,
    },);
  }
  return vms;
}

//endregion Destroy and list
