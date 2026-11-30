/**
 Whether a region's quota can hold the machine a create picked, read before
 anything is made.

 Each region carries its own quota of instances, cores and memory, and the project
 chose on 2026-11-29 that the provider's quota is the bound on how many machines
 run at once rather than a count of mvm's own
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The provider's quotas bound the rented machines alive at once"). So a create
 asks a region's quota first and passes a region that cannot hold the size it
 picked, naming which of the three numbers was short, instead of learning it from
 a refusal after a key and an instance request were sent.

 The three numbers come from `GET /cloud/project/{serviceName}/quota`, whose
 `cloud.quota.InstanceUsageQuotas` counts instances, cores and memory the project
 uses of what it may use. The memory figures are megabytes: the project's
 `BHS5` answered `maxRam` 44000 and `usedRAM` 32000 on 2026-11-29 while the
 owner's control-panel picture of that day read "32 GB of 44 GB", and a flavor's
 `ram` is stated in gibibytes, so a size is charged `ram` × 1024 MB here.

 @module
 */

import type {
  OvhFlavor,
  OvhInstanceQuota,
  OvhQuotas,
} from './types.ts';

//region Constants

/**
 Megabytes in one gibibyte, the factor between a flavor's `ram` and a quota's
 `maxRam`/`usedRAM`.
 */
const MEGABYTES_PER_GIBIBYTE = 1_024;

/**
 The number of instances one machine adds to a region's use.
 */
const INSTANCES_PER_MACHINE = 1;

//endregion Constants

//region Shapes

/**
 One of the three numbers a region's quota holds, and the room left in it.
 */
export type RoomNumber = 'cores' | 'instances' | 'memory';

/**
 Whether a region can hold one machine, and which of its three numbers says no.
 
 @example
 ```ts
 const verdict: RoomVerdict = { kind: 'room' };
 const short: RoomVerdict = { kind: 'short', missing: ['instances: 3 of 3 used'] };
 ```
 */
export type RoomVerdict =
  | {
    readonly kind: 'room';
  }
    | {
    /**
     The three numbers this size does not fit under, each written as what is
     used of what may be used, in instances, cores, memory order.
     */
      readonly missing: readonly string[];
    /**
     Why this size fits nowhere in the region, in one line beginning with the
     region's name.
     */
      readonly line: string;
      readonly kind: 'short';
    };

//endregion Shapes

//region Reading

/**
 The instance quota of every region the API reported, by region name. A region
 the answer does not carry is absent, which is a region nothing is known about
 rather than a region with no room.
 
 @param quotas - quota entries from `GET /cloud/project/{serviceName}/quota`
 
 @returns the instance quota per region name
 
 @example
 ```ts
 roomsByRegion({ quotas }); // Map { 'BHS5' => { maxInstances: 8, ... } }
 ```
 */
export function roomsByRegion({
  quotas,
}: {
  readonly quotas: readonly OvhQuotas[];
},): ReadonlyMap<string, OvhInstanceQuota> {
  /**
   Instance quota per region, keeping only the regions whose entry carries one.
   */
  const rooms = new Map<string, OvhInstanceQuota>();
  for (const entry of quotas) {
    if (entry.instance === undefined) {
      continue;
    }
    rooms.set(
      entry.region,
      entry.instance,
    );
  }
  return rooms;
}

/**
 Whether a region's quota holds one machine of this size, or which of its three
 numbers is short.

 The comparisons are inclusive of what is used: a size fits when what is used
 plus this machine stays within what may be used. Called before any size is
 picked, with no flavor, it asks only whether the region can hold one more
 instance, which saves reading a region's flavor and image lists for a count that
 already says no.
 
 @param flavor - the machine a create picked, already its flexible twin where the region has one, or `undefined` to ask only about the instance count
 
 @param quota - the region's instance quota, or `undefined` when the API reported none
 
 @param region - region name, the first word of the line
 
 @returns whether the region can hold the machine, or the line that says no
 
 @example
 ```ts
 roomFor({ flavor: c3_8, quota, region: 'BHS5' });
 // { kind: 'short', missing: ['cores: 6 of 6 used'], line: 'region BHS5 has no room ...' }
 ```
 */
export function roomFor({
  flavor,
  quota,
  region,
}: {
  readonly flavor: OvhFlavor | undefined;
  readonly quota: OvhInstanceQuota | undefined;
  readonly region: string;
},): RoomVerdict {
  if (quota === undefined) {
    return { kind: 'room', };
  }
  /**
   What this machine needs of each of the three numbers.
   */
  const needed = {
    cores: flavor?.vcpus ?? 0,
    instances: INSTANCES_PER_MACHINE,
    memory: (flavor?.ram ?? 0) * MEGABYTES_PER_GIBIBYTE,
  };
  /**
   What the region may use of each.
   */
  const most = {
    cores: quota.maxCores,
    instances: quota.maxInstances,
    memory: quota.maxRam,
  };
  /**
   What the region already uses of each.
   */
  const used = {
    cores: quota.usedCores,
    instances: quota.usedInstances,
    memory: quota.usedRAM,
  };
  /**
   The numbers this machine does not fit under, in a fixed order so two runs say
   the same thing.
   */
  const short: readonly RoomNumber[] = ([
    'instances',
    'cores',
    'memory',
  ] as const)
    .filter(function lacks(
      number: RoomNumber,
    ) {
      return (used[number] + needed[number]) > most[number];
    },);
  if (short.length === 0) {
    return { kind: 'room', };
  }
  /**
   Each short number as what is used of what may be used.
   */
  const missing = short.map(function said(number: RoomNumber,) {
    return `${number}: ${String(used[number],)} of ${String(most[number],)} used`;
  },);
  /**
   What the region was asked to hold: the machine itself, or one more instance.
   */
  const asked = (flavor === undefined)
    ? 'another instance'
    : `${flavor.name} (${String(flavor.vcpus,)} vCPUs, ${String(flavor.ram,)} GiB)`;
  return {
    kind: 'short',
    line: `region ${region} has no room for ${asked}: ${missing.join('; ',)}`,
    missing,
  };
}

//endregion Reading
