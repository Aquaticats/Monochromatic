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
 const allocation: GuestAllocation = { diskSize: '20G', memoryMiB: 8_192, vcpus: 4 };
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
 Disk a guest of one family is given.

 @param osFamily - the guest's family

 @returns the disk size in the form `qemu-img` takes

 @example
 ```ts
 diskSizeOf('windows'); // => '40G'
 ```
 */
function diskSizeOf(osFamily: OsFamily,): string {
  switch (osFamily) {
    case 'linux':
      return DEFAULT_DISK_SIZE;
    case 'reactos':
      return REACTOS_DISK_SIZE;
    case 'windows':
      return WINDOWS_DISK_SIZE;
    default:
      throw new Error(`no disk size is known for the guest family ${String(osFamily satisfies never,)}`,);
  }
}

/**
 Reads what a guest of this image is allocated for the numbers a caller asked for.
 
 @param guest - the image's own family, which decides the disk a Windows guest needs
 
 @param memoryGiB - memory the guest gets, in gibibytes, or omitted for the default
 
 @param vcpus - virtual CPUs the guest gets, or omitted for the default
 
 @returns the numbers and the disk a create defines its domain with
 
 @example
 ```ts
 guestAllocation({ guest: CUSTOM_GUEST_DEFAULTS }); // { diskSize: '20G', memoryMiB: 8_192, vcpus: 4 }
 ```
 */
export function guestAllocation({
  guest,
  memoryGiB,
  vcpus,
}: {
  readonly guest: GuestConfig;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): GuestAllocation {
  return {
    diskSize: diskSizeOf(guest.osFamily,),
    memoryMiB: (memoryGiB === undefined) ? DEFAULT_MEMORY_MIB : (memoryGiB * MEBIBYTES_PER_GIBIBYTE),
    vcpus: vcpus ?? DEFAULT_VCPUS,
  };
}

/**
 Says what one guest is allocated, in the words a create prints and a listing
 repeats, including that the machine bills nothing.
 
 @param allocation - the numbers and the disk a create defines its domain with
 
 @returns the guest's numbers, its disk, and that this machine bills nothing
 
 @example
 ```ts
 describeGuestAllocation({ allocation }); // '4 vCPUs, 8192 MiB (8.00 GiB) of memory, a 20G disk: this machine allocates it, which bills nothing'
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
