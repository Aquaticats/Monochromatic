/**
 Instance lifecycle on the OVHcloud backend: create, the sizes listing, and clone
 through a snapshot. Destroying and listing live in `./destroy-and-list.ts`.

 A create walks the region fallback list and creates in the first region whose
 quota can hold the size it picks and whose flavor list has something in stock; a
 region that gives neither is skipped before any request that would create
 something, and one whose create OVHcloud then refuses for its quota falls through
 to the next. Every failure after an instance exists deletes it, so a create that
 cannot finish leaves nothing billed, and a delete that itself fails names the one
 command that removes the instance.

 A clone snapshots the running source, waits for the snapshot to become usable,
 boots a new instance from it, and deletes the snapshot on scope exit, so a
 clone's snapshot never outlives the clone.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import {
  describeFloors,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseNamedSizeOnClone,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import {
  LISTED_SIZES,
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from '../sizes-listing.ts';
import type {
  CreatedMachine,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  describeCandidate,
  planOfStep,
  refusedRegionLine,
  walkCreateRegions,
  type OvhRegionStep,
} from './create-plan.ts';
import {
  createInstance,
  createSnapshot,
  listQuotas,
} from './api-resources.ts';
import {
  FLAVOR_ENV,
  flavorOverride,
  validateOvhName,
} from './config.ts';
import { safeDeleteSnapshot, } from './discarding.ts';
import {
  OVH_CLONE_OVERRIDE_OPTIONS,
  resolveFlavor,
} from './flavors.ts';
import { flavorMeetingFloors, } from './clone-size.ts';
import {
  roomFor,
  roomsByRegion,
} from './room.ts';
import {
  describeFlavor,
  describeTwinClause,
} from './size-words.ts';
import {
  assertNameIsFree,
  findMvmInstance,
  waitForSnapshotReady,
} from './instances.ts';
import {
  provisionInstance,
  reachClone,
  reachOrDiscard,
} from './provisioning.ts';
import { ensureSshKeyId, } from './ssh-key.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Create

/**
 Creates and starts an OVHcloud instance, waiting until SSH answers on it.
 
 @param image - image shorthand or literal catalogue name, defaults to `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series
 
 @param memoryGiB - least memory the machine may have, in gibibytes, or omitted
 
 @param name - VM name without the mvm- prefix
 
 @param network - whether the guest gets a network device; an OVHcloud instance is
 a machine the provider starts with a network interface, so `none` is refused here
 
 @param overrideFlag - the option the calling command parses to name a size
 outright, or omitted when it parses none
 
 @param serverType - per-invocation flavor name or identifier
 
 @param vcpus - fewest virtual CPUs the machine may have, or omitted
 
 @returns the line naming the size the machine was made with, in the words the create printed
 
 @throws Error on an invalid name, on no region with stock or with a size that fits, on a size named beside a floor, on a call that asked for a guest with no network device, which a rented instance cannot be, or when the instance never answers
 
 @example
 ```ts
 await ovhCreate({ name: 'dev-01' });
 await ovhCreate({ name: 'big', serverType: 'b3-16', location: 'bhs5' });
 await ovhCreate({ memoryGiB: 4, name: 'build', vcpus: 2 });
 ```
 */
export async function ovhCreate({
  image,
  location,
  memoryGiB,
  name,
  network,
  overrideFlag,
  serverType,
  vcpus,
}: {
  readonly name: string;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly serverType?: string;
  readonly location?: string;
  readonly overrideFlag?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  // Refused before the name is read or a key is used, so a call that cannot be
  // honoured makes nothing that would bill for it.
  refuseNetworkNoneOnRentedMachine({
    backend: 'ovh',
    ...(network === undefined ? {} : { network, }),
  },);
  validateOvhName(name,);
  /**
   Logger scoped to this create so steps are namespaced.
   */
  const rl = tagged({
    tag: ovhCreate.name,
    l,
  },);
  /**
   The floors this create wrote; empty when it wrote neither number, which the
   resolution fills with the default floors.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  // Refused here as well as in the resolution, so a create that names a size two
  // ways reads nothing and creates nothing at all.
  refuseSizeAndOverride({
    override: flavorOverride(serverType,),
    overrideOptions: overrideWords({
      environmentVariable: FLAVOR_ENV,
      ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
    },),
    request,
  },);
  /**
   Instance OVHcloud created, with the line naming the size it was made with and
   the image it asked OVHcloud to boot; from here on a failure has to delete it.
   */
  const {
    image: bootImage,
    instance,
    sizeLine,
  } = await provisionInstance({
    name,
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },);
  /**
   Where the finished instance answers, reported to the operator.
   */
  const target = await reachOrDiscard({
    image: bootImage,
    instance,
    name,
    rl,
  },);
  rl.info(
    `VM ${name} is ready at ${target.ip} as ${target.user}. Connect with: mvm --backend ovh shell ${name}`,
  );
  return { sizeLine, };
}

/**
 Prints what a create with the same arguments would take, on OVHcloud, without
 making anything, region by region: for every region of the list in the order a
 create tries them, the sizes that fit ordered cheapest first by the whole hour
 OVHcloud bills, and, in the first region whose quota holds one, the size a create
 would take marked.

 The resolution is {@link walkCreateRegions}, the same walk a create runs before it
 makes anything, so the marked size is the size a create takes for these
 arguments and the region it stands in is the region a create would use. A region
 is answered for even when a create would never reach it: one whose quota is short
 says so, and one whose sizes do not fit says which sizes come nearest. No
 instance, key or snapshot is created, changed or deleted.

 @param image - image the create would boot, which decides the sizes that can boot it
 
 @param location - region or comma-separated fallback series, or omitted for the project's own
 
 @param memoryGiB - least memory asked for, in gibibytes, or omitted
 
 @param overrideFlag - the option the calling command parses to name a size
 outright, or omitted when it parses none
 
 @param serverType - size named outright, or omitted to let the floors decide
 
 @param vcpus - fewest virtual CPUs asked for, or omitted
 
 @returns the lines the command prints
 
 @throws Error when a size is named beside a floor, or when a region's own list cannot be read
 
 @example
 ```ts
 const answer = await ovhSizes({ memoryGiB: 8, vcpus: 2 });
 ```
 */
export async function ovhSizes({
  image,
  location,
  memoryGiB,
  overrideFlag,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Logger scoped to this listing so the lines it shares with a create are
   namespaced the same way.
   */
  const rl = tagged({
    tag: ovhSizes.name,
    l,
  },);
  /**
   The floors this listing asks about, read exactly as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   One line per region, in the order a create tries them, with the marked size in
   the first region whose quota holds one.
   */
  const lines: string[] = [];
  /**
   Every region this walk has answered so far, in order, whose plan is the one a
   create would take and so the only one marked.
   */
  const seen: OvhRegionStep[] = [];
  /**
   Every region of this walk, read without making any of it.
   */
  for await (const step of walkCreateRegions({
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },)) {
    lines.push(...regionLines({
      marked: seen.some(function holdsAMachine(earlier,) {
        return earlier.kind === 'plan';
      },),
      step,
    },),);
    seen.push(step,);
  }
  if (lines.length === 0) {
    throw new Error('the region walk yielded no region to report, which this build does not expect',);
  }
  return { lines, };
}

/**
 The lines one region of a size listing prints: the sizes a create could take
 there, or what the region could not give.

 @param marked - whether an earlier region already showed the size a create would take
 
 @param step - one region's answer from the walk
 
 @returns the lines for that region, the first naming it
 
 @example
 ```ts
 regionLines({ marked: false, step });
 ```
 */
function regionLines({
  marked,
  step,
}: {
  readonly marked: boolean;
  readonly step: OvhRegionStep;
},): readonly string[] {
  /**
   Whether this is the region a create would use, which is the first that can hold
   the machine.
   */
  const taken = (step.kind === 'plan') && (!marked);
  if (step.kind === 'refused') {
    return [`- ${refusedRegionLine({ step, },)}`,];
  }
  /**
   Everything a create would make in this region.
   */
  const plan = planOfStep({ step, },);
  /**
   How many sizes a create could take, of which the listing prints the first
   {@link LISTED_SIZES}.
   */
  const fitting = plan.candidates
    .length;
  /**
   The rows this listing prints: the marked one first, then the cheapest of the
   rest.
   */
  const rows = plan.candidates
    .slice(
    0,
    LISTED_SIZES,
    );
  if (plan.kind === 'named') {
    return [
      `- region ${plan.region}: a create that names a size outright makes it exactly as typed:`,
      `${(taken ? '* ' : NOT_TAKEN_MARK)}${describeCandidate({
        candidate: plan.candidates[0],
        plan,
      },)}${(taken ? TAKEN_MARK : '')}`,
    ];
  }
  return [
    `- region ${plan.region}: ${String(fitting,)} ${
      (fitting === 1) ? 'size fits' : 'sizes fit'
    } ${
      describeFloors(plan.floors,)
    }, ordered ${
      (plan.order === 'price')
        ? 'cheapest first by the whole hour OVHcloud bills'
        : 'by their numbers, because no hourly price could be read'
    }; the first ${String(rows.length,)}:`,
    ...rows.map(function oneRow(
      candidate,
      index,
    ) {
      /**
       Whether this row is the size the create would take, which is the first of
       the first region that can hold one.
       */
      const rowTaken = taken && (index === 0);
      return `${(rowTaken ? '* ' : NOT_TAKEN_MARK)}${describeCandidate({
        candidate,
        plan,
      },)}${(rowTaken ? TAKEN_MARK : '')}`;
    },),
  ];
}

//endregion Create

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
  rl.info(
    `VM ${destination} is ready at ${target.ip} as ${target.user} (cloned from ${source}).`,
  );
}

//endregion Clone
