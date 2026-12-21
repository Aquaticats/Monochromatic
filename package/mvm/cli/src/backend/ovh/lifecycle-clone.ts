/**
 Cloning an OVHcloud instance by snapshotting the running source, booting a new
 instance from that snapshot, and deleting the snapshot once the clone is made or
 has failed.

 `lifecycle.ts` re-exports this beside the create and the sizes listing.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readyLine, } from '../../ready-line.ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import {
  describeFloors,
  floorsInEffect,
  refuseNamedSizeOnClone,
} from '../size-request.ts';
import {
  createInstance,
  createSnapshot,
  listQuotas,
} from './api-resources.ts';
import { flavorMeetingFloors, } from './clone-size.ts';
import {
  flavorOverride,
  validateOvhName,
} from './config.ts';
import { safeDeleteSnapshot, } from './discarding.ts';
import {
  OVH_CLONE_OVERRIDE_OPTIONS,
  resolveFlavor,
} from './flavors.ts';
import {
  assertNameIsFree,
  findMvmInstance,
  waitForSnapshotReady,
} from './instances.ts';
import { reachClone, } from './provisioning.ts';
import {
  roomFor,
  roomsByRegion,
} from './room.ts';
import {
  describeFlavor,
  describeTwinClause,
} from './size-words.ts';
import { ensureSshKeyId, } from './ssh-key.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Clone

/**
 Clones an OVHcloud instance by snapshotting it and booting a new instance from
 that snapshot. The source keeps running; the snapshot is deleted once the clone
 is created, and a clone that fails deletes what it made.
 
 @param destination - destination VM name without the mvm- prefix
 
 @param network - whether the guest gets a network device; an OVHcloud instance is
 a machine the provider starts with a network interface, so `none` is refused here
 
 @param serverType - size a caller named outright for the clone, which a clone
 cannot be made at
 
 @param source - source VM name without the mvm- prefix
 
 @throws Error on an invalid name, a missing source, or a failed provision
 
 @example
 ```ts
 await ovhClone({ destination: 'dev-02', source: 'dev-01' });
 ```
 */
export async function ovhClone({
  destination,
  network,
  serverType,
  source,
}: {
  readonly destination: string;
  readonly network?: NetworkMode;
  readonly serverType?: string;
  readonly source: string;
},): Promise<void> {
  // Refused before the source is read, so a clone that cannot honour either the size
  // or the network choice never snapshots anything that would bill for it.
  refuseNetworkNoneOnRentedMachine({
    backend: 'ovh',
    ...(network === undefined ? {} : { network, }),
  },);
  // Refused before the source is read, so a clone that cannot honour a size never
  // snapshots anything that would bill for it.
  refuseNamedSizeOnClone({
    words: OVH_CLONE_OVERRIDE_OPTIONS,
    ...((serverType === undefined) ? {} : { serverType, }),
  },);
  validateOvhName(destination,);
  validateOvhName(source,);
  /**
   Logger scoped to this clone so steps are namespaced.
   */
  const rl = tagged({
    tag: ovhClone.name,
    l,
  },);
  await assertNameIsFree({ name: destination, },);
  /**
   Source instance, resolved prefix-scoped and exact so a foreign instance is never snapshotted.
   */
  const src = await findMvmInstance({ name: source, },);
  /**
   Size a person named for this clone, or `''` when mvm picks one.
   */
  const override = flavorOverride();
  /**
   The floors in effect for a clone: a clone takes no numbers of its own, so a
   clone that picks a size is given the default floors, and one that names a size
   is made as typed.
   */
  const floors = floorsInEffect({
    named: override !== '',
    request: {},
  },);
  /**
   Flavor for the clone, in the source's region, where the snapshot lives: the size
   a person named, or the smallest size of a kept family that meets the default
   floors, ordered by the numbers because a clone reads no hourly price.
   */
  const flavor = (override === '')
    ? await flavorMeetingFloors({
      floors,
      region: src.region,
    },)
    : await resolveFlavor({
      override,
      overrideOptions: OVH_CLONE_OVERRIDE_OPTIONS,
      region: src.region,
    },);
  rl.info(
    `cloning into ${destination} on ${describeFlavor(flavor,)}${describeTwinClause({
      flavor,
      named: override !== '',
    },)}${(override === '') ? `, chosen by ${describeFloors(floors,)}` : ''}`,
  );
  /**
   The source region's quota, which decides whether this clone can stand beside
   its source at all: a clone boots the snapshot the source's own region holds, so
   no other region can hold it.
   */
  const quotaOfSource = roomsByRegion({ quotas: await listQuotas(), },)
    .get(src.region,);
  /**
   Whether that quota can hold the clone, or the line naming what it is short of.
   */
  const room = roomFor({
    flavor,
    region: src.region,
    ...((quotaOfSource === undefined) ? {} : { quota: quotaOfSource, }),
  },);
  if (room.kind === 'short') {
    throw new Error(
      `${room.line}. A clone is made in the region its own snapshot lives in, so no other region can hold it, and copying a snapshot to another region is not something this build does; make the clone later, or name a smaller size with MVM_OVH_FLAVOR.`,
    );
  }
  rl.info(`snapshotting ${source} to clone into ${destination}`,);
  /**
   Snapshot of the source; its identifier is what the clone boots from.
   */
  const { snapshotId, } = await createSnapshot({
    instanceId: src.id,
    snapshotName: `${VM_PREFIX}clone-${source}-${destination}`,
  },);
  /**
   Guard deleting the snapshot when this scope exits, so it never outlives the clone.
   */
  await using _snapshotCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await safeDeleteSnapshot({
        imageId: snapshotId,
        rl,
      },);
    },
  };
  await waitForSnapshotReady({ imageId: snapshotId, },);
  /**
   The new instance, booted from the snapshot in the source's own region.
   */
  const created = await createInstance({
    flavorId: flavor.id,
    imageId: snapshotId,
    name: `${VM_PREFIX}${destination}`,
    region: src.region,
    sshKeyId: (await ensureSshKeyId()).id,
  },);
  /**
   Where the clone answers, reported to the operator.
   */
  const target = await reachClone({
    created,
    destination,
    rl,
    source: src,
  },);
  rl.info(readyLine({
    backend: 'ovh',
    clonedFrom: source,
    ip: target.ip,
    name: destination,
    user: target.user,
  },),);
}

//endregion Clone
