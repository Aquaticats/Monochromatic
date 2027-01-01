/**
 What a libvirt guest is given, in one place, so the guest a create defines and the
 guest a listing describes cannot carry different numbers.

 The local backend is not a catalogue: a create gets exactly the virtual CPUs and
 the memory it asks for, or the defaults when it asks for none, and the disk comes
 from the image's own family, because a Windows guest needs a larger one. There is
 no price, no size to choose from and nothing to bill, so this module's whole job
 is to answer the two numbers and the disk a create allocates, and to say them in
 the words the create prints and a listing repeats.

 @module
 */

import {
  DEFAULT_DISK_SIZE,
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  MEBIBYTES_PER_GIBIBYTE,
  REACTOS_DISK_SIZE,
  REACTOS_MEMORY_MIB,
  WINDOWS_DISK_SIZE,
} from './config.ts';
import type { ReadonlyDeep, } from 'type-fest';

import {
  CUSTOM_GUEST_DEFAULTS,
  type GuestConfig,
  type OsFamily,
  type ResolvedImage,
} from './registry.ts';

//region Shapes

/**
 The numbers and the disk one libvirt guest is allocated.
 
 @example
 ```ts
 const allocation: GuestAllocation = { diskSize: '50G', memoryMiB: 8_192, vcpus: 4 };
 ```
 */
export type GuestAllocation = {
  /**
   Disk capacity the guest's image is created with, in `qemu-img`'s own spelling.
   */
  readonly diskSize: string;
  /**
   Memory the domain is defined with, in mebibytes.
   */
  readonly memoryMiB: number;
  /**
   Virtual CPUs the domain is defined with.
   */
  readonly vcpus: number;
};

//endregion Shapes

//region Allocating and describing

/**
 The guest configuration an image resolves to, which decides the disk a create
 gives it.

 A registry image carries its own configuration, and a custom template, whose
 operating system mvm cannot know, is treated as the Linux guest the defaults
 describe.
 
 @param resolved - the image as {@link resolveImage} answered it
 
 @returns the guest configuration a create and a listing both read
 
 @example
 ```ts
 const guest = guestOfImage({ resolved: { customTemplatePath: '/x.qcow2', kind: 'custom' } });
 ```
 */
export function guestOfImage({
  resolved,
}: {
  readonly resolved: ReadonlyDeep<ResolvedImage>;
},): GuestConfig {
  return (resolved.kind === 'registry') ? resolved.spec : CUSTOM_GUEST_DEFAULTS;
}

/**
 Disk a guest is given.

 @param guest - the guest's image configuration, which may name its own disk size

 @returns the disk size in the form `qemu-img` takes

 @example
 ```ts
diskSizeOf(CUSTOM_GUEST_DEFAULTS); // => '50G'
 ```
 */
function diskSizeOf(guest: GuestConfig,): string {
  if ((guest.osFamily === 'windows') && (guest.diskSize !== undefined))
    return guest.diskSize;
  return DISK_SIZE_OF_FAMILY[guest.osFamily];
}

/**
 The disk each family's guest gets.
 */
const DISK_SIZE_OF_FAMILY: Readonly<Record<OsFamily, string>> = {
  linux: DEFAULT_DISK_SIZE,
  reactos: REACTOS_DISK_SIZE,
  windows: WINDOWS_DISK_SIZE,
};

/**
 The memory each family's guest gets when its create names none.
 */
const DEFAULT_MEMORY_MIB_OF_FAMILY: Readonly<Record<OsFamily, number>> = {
  linux: DEFAULT_MEMORY_MIB,
  reactos: REACTOS_MEMORY_MIB,
  windows: DEFAULT_MEMORY_MIB,
};

/**
 Reads what a guest of this image is allocated for the numbers a caller asked for.
 
 @param guest - the image's own family, which decides the disk a Windows guest needs
 
 @param memoryGiB - memory the guest gets, in gibibytes, or omitted for the default
 
 @param vcpus - virtual CPUs the guest gets, or omitted for the default
 
 @returns the numbers and the disk a create defines its domain with
 
 @example
 ```ts
 guestAllocation({ guest: CUSTOM_GUEST_DEFAULTS }); // { diskSize: '50G', memoryMiB: 8_192, vcpus: 4 }
 ```
 */
export function guestAllocation({
  diskGiB,
  guest,
  memoryGiB,
  vcpus,
}: {
  readonly diskGiB?: number;
  readonly guest: GuestConfig;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): GuestAllocation {
  /**
   Disk the guest's image needs, in `qemu-img`'s spelling.
   */
  const neededDisk = diskSizeOf(guest,);
  /**
   Disk size without its trailing `G` unit.
   */
  const diskDigits = neededDisk.slice(
    0,
    -1,
  );
  /**
   Disk in gibibytes the image needs.
   */
  const neededGiB = Math.trunc(Number(diskDigits,),);
  if ((diskGiB !== undefined) && (diskGiB < neededGiB)) {
    throw new Error(`this ${guest.osFamily} image needs a ${String(neededGiB,)} GiB disk and ${String(diskGiB,)} GiB was asked`,);
  }
  return {
    diskSize: (diskGiB === undefined) ? neededDisk : `${String(diskGiB,)}G`,
    memoryMiB: (memoryGiB === undefined) ? DEFAULT_MEMORY_MIB_OF_FAMILY[guest.osFamily] : (memoryGiB * MEBIBYTES_PER_GIBIBYTE),
    vcpus: vcpus ?? DEFAULT_VCPUS,
  };
}

/**
 What a create says about a ReactOS guest's memory: nothing at
 `REACTOS_MEMORY_MIB` or less, and that its network and USB devices will not
 work above it, because ReactOS then hands them buffers above 4 GiB.

 @param allocation - what the guest is allocated

 @param osFamily - the guest's family

 @returns the sentences to print, none for another family or a small enough guest

 @example
 ```ts
 reactosMemoryNotes({ allocation: { diskSize: '20G', memoryMiB: 8_192, vcpus: 4 }, osFamily: 'reactos' }); // => ['this ReactOS guest has 8192 MiB, ...']
 ```
 */
export function reactosMemoryNotes({
  allocation,
  osFamily,
}: {
  readonly allocation: GuestAllocation;
  readonly osFamily: OsFamily;
},): readonly string[] {
  if ((osFamily !== 'reactos') || (allocation.memoryMiB <= REACTOS_MEMORY_MIB))
    return [];
  return [
    `this ReactOS guest has ${String(allocation.memoryMiB,)} MiB, so its network and USB devices will not work: above ${String(REACTOS_MEMORY_MIB,)} MiB ReactOS hands them buffers above 4 GiB they cannot reach (doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md); make it without --memory, or with --memory 3 or less, for a working network`,
  ];
}

/**
 Says what one guest is allocated, in the words a create prints and a listing
 repeats, including that the machine bills nothing.
 
 @param allocation - the numbers and the disk a create defines its domain with
 
 @returns the guest's numbers, its disk, and that this machine bills nothing
 
 @example
 ```ts
 describeGuestAllocation({ allocation }); // '4 vCPUs, 8192 MiB (8.00 GiB) of memory, a 50G disk: this machine allocates it, which bills nothing'
 ```
 */
export function describeGuestAllocation({
  allocation,
}: {
  readonly allocation: GuestAllocation;
},): string {
  /**
   The guest's memory in gibibytes, to two decimals, the way the catalogue
   numbers of a cloud backend are stated.
   */
  const gibibytes = (allocation.memoryMiB / MEBIBYTES_PER_GIBIBYTE)
    .toFixed(2,);
  return `${String(allocation.vcpus,)} vCPUs, ${String(allocation.memoryMiB,)} MiB (${gibibytes} GiB) of memory, a ${
    allocation.diskSize
  } disk: this machine allocates it, which bills nothing`;
}

//endregion Allocating and describing
