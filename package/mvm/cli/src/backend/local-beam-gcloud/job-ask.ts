/**
 What a job would take from this workstation: the numbers the local routes give
 a guest or a container, read where those routes read them.

 @module
 */

import { guestAllocation, } from '../../guest-allocation.ts';
import {
  CUSTOM_GUEST_DEFAULTS,
  IMAGES,
} from '../../registry.ts';
import type { JobAsk, } from '../local-resources.ts';
import type { MachineKind, } from '../machine-kind.ts';
import { podmanAllocation, } from '../podman/create.ts';

/**
 The processors and memory one job asks for.

 @param kind - whether it runs in a container or a guest

 @param image - image the caller named, when one

 @param memoryGiB - memory the caller wrote, when any

 @param vcpus - processors the caller wrote, when any

 @returns what the local route would give it

 @example
 ```ts
 jobAsk({ kind: 'virtual-machine', vcpus: 8 }); // { memoryMiB: 8_192, processors: 8 }
 ```
 */
export function jobAsk({
  image,
  kind,
  memoryGiB,
  vcpus,
}: {
  readonly kind: MachineKind;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): JobAsk {
  /**
   The numbers the caller wrote.
   */
  const written = {
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  };
  if (kind === 'container')
    return podmanAllocation(written,);
  /**
   What a guest of this image is allocated.
   */
  const allocation = guestAllocation({
    ...written,
    guest: ((image !== undefined) && Object.hasOwn(
      IMAGES,
      image,
    ))
      ? IMAGES[image] ?? CUSTOM_GUEST_DEFAULTS
      : CUSTOM_GUEST_DEFAULTS,
  },);
  return {
    memoryMiB: allocation.memoryMiB,
    processors: allocation.vcpus,
  };
}
