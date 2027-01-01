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

import { readyLine, } from '../../ready-line.ts';

import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import {
  describeFloors,
  memoryGiBArgument,
  overrideWords,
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
  refuseSpotOnOnDemandBackend,
  type RentalKind,
} from '../rental-kind.ts';
import {
  describeCandidate,
  planOfStep,
  refusedRegionLine,
  walkCreateRegions,
  type OvhRegionStep,
} from './create-plan.ts';
import {
  FLAVOR_ENV,
  flavorOverride,
  validateOvhName,
} from './config.ts';
import {
  provisionInstance,
  reachOrDiscard,
} from './provisioning.ts';

export { ovhClone, } from './lifecycle-clone.ts';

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
 
 @param needs - needs the job declared; an instance without a usable `/dev/kvm` is
 deleted again when the job needs KVM
 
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
  diskGiB,
  image,
  location,
  memoryGiB,
  name,
  needs,
  network,
  overrideFlag,
  rental,
  serverType,
  vcpus,
}: {
  readonly name: string;
  readonly rental?: RentalKind;
  readonly diskGiB?: number;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly network?: NetworkMode;
  readonly serverType?: string;
  readonly location?: string;
  readonly overrideFlag?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  // Refused before the name is read or a key is used, so a call that cannot be
  // honoured makes nothing that would bill for it.
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'ovh',
  },);
  refuseNetworkNoneOnRentedMachine({
    backend: 'ovh',
    ...(network === undefined ? {} : { network, }),
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'ovh',
      rental,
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
    currency,
    flavor,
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
    ...((needs === undefined) ? {} : { needs, }),
    rl,
  },);
  rl.info(readyLine({
    backend: 'ovh',
    ip: target.ip,
    name,
    rental: 'on-demand',
    user: target.user,
  },),);
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    rental: 'on-demand',
    size: {
      ...((flavor.price === undefined) || (currency === '')
        ? {}
        : { hourlyPrice: {
          amount: flavor.price,
          currency,
        }, }),
      memoryGiB: flavor.ram,
      name: flavor.name,
      vcpus: flavor.vcpus,
    },
    sizeLine,
  };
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
  diskGiB,
  image,
  location,
  memoryGiB,
  overrideFlag,
  rental,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'ovh',
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'ovh',
      rental,
    },);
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
