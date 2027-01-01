/**
 Checks the size a macOS or Windows for Arm machine on the Mac asks for against
 the Mac limits: at most four processors and six gibibytes.

 @module
 */

import type { MacGuestKind, } from './mac-guest-starter.ts';

//region Size

//region Constants

/**
 Most processors one macOS test machine may take on the Mac.
 */
export const MACOS_MAX_VCPUS = 4;

/**
 Most memory in gibibytes one macOS test machine may take on the Mac.
 */
export const MACOS_MAX_MEMORY_GIB = 6;

/**
 Most processors one Mac guest machine may take on the Mac.
 */
const MAC_GUEST_MAX_VCPUS = MACOS_MAX_VCPUS;

/**
 Most memory in gibibytes one Mac guest machine may take on the Mac.
 */
const MAC_GUEST_MAX_MEMORY_GIB = MACOS_MAX_MEMORY_GIB;

/**
 Processors a Mac guest machine gets when the create names none.
 */
const DEFAULT_MAC_GUEST_VCPUS = 2;

/**
 Memory in gibibytes a Mac guest machine gets when the create names none.
 */
const DEFAULT_MAC_GUEST_MEMORY_GIB = 4;

//endregion Constants

//region Folders and notes

/**
 Checks a create's size against the Mac's limits: at most four processors and
 six gibibytes.

 @param vcpus - processors asked, or absent

 @param memoryGiB - memory asked, or absent

 @param kind - guest kind for the refusal

 @returns the size to make

 @throws Error when the size is over the limit

 @example
 ```ts
 const size = macMachineSize({ memoryGiB: 4, vcpus: 2 });
 ```
 */
export function macMachineSize({
  kind = 'macos',
  memoryGiB,
  vcpus,
}: {
  readonly kind?: MacGuestKind;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryGiB: number;
  readonly vcpus: number
} {
  /**
   Memory the machine would take.
   */
  const memory = memoryGiB ?? DEFAULT_MAC_GUEST_MEMORY_GIB;
  /**
   Processors the machine would take.
   */
  const cpus = vcpus ?? DEFAULT_MAC_GUEST_VCPUS;
  if (cpus > MAC_GUEST_MAX_VCPUS) {
    throw new Error(`a ${kind} machine on the Mac takes at most ${String(MAC_GUEST_MAX_VCPUS,)} processors; ${String(cpus,)} was asked`,);
  }
  if (memory > MAC_GUEST_MAX_MEMORY_GIB) {
    throw new Error(`a ${kind} machine on the Mac takes at most ${String(MAC_GUEST_MAX_MEMORY_GIB,)} GiB of memory; ${String(memory,)} GiB was asked`,);
  }
  return {
    memoryGiB: memory,
    vcpus: cpus,
  };
}

/**
 Checks a macOS create's size against the Mac's limits.

 @param memoryGiB - memory asked, or absent

 @param vcpus - processors asked, or absent

 @returns the size to make

 @throws Error when the size is over the limit

 @example
 ```ts
 macosMachineSize({ memoryGiB: 4, vcpus: 2 });
 ```
 */
export function macosMachineSize({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryGiB: number;
  readonly vcpus: number
} {
  return macMachineSize({
    kind: 'macos',
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
}
