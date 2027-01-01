/**
 What a create on this machine would allocate, printed without creating anything.

 The local backend has no catalogue to choose from: a guest gets exactly the
 virtual CPUs and the memory it asks for, or the defaults when it asks for none,
 and the numbers come from {@link guestAllocation}, the same function a create
 reads before it defines its domain. So the listing and the create cannot state
 two different guests for one command line, and the listing touches nothing.

 @module
 */

import {
  diskGiBArgument,
  isEmptySizeRequest,
  NO_NUMBER,
  type SizeRequest,
} from './backend/size-request.ts';
import type {
  SizesAnswer,
  SizesRequest,
} from './backend/types.ts';
import { TAKEN_MARK, } from './backend/sizes-listing.ts';
import {
  DEFAULT_IMAGE,
  resolveImage,
} from './registry.ts';
import {
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
} from './guest-allocation.ts';

/**
 Prints what a create with the same arguments would allocate on this machine,
 which is one guest and no bill.
 
 @param image - image the create would boot, which decides the disk and its family
 
 @param memoryGiB - memory the guest gets, in gibibytes, or omitted for the default
 
 @param vcpus - virtual CPUs the guest gets, or omitted for the default
 
 @returns the lines the command prints
 
 @throws Error when the image names neither a registry image nor a custom template
 
 @example
 ```ts
 const answer = await sizes({ memoryGiB: 8, vcpus: 4 });
 ```
 */
export async function sizes({
  diskGiB,
  image,
  memoryGiB,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Disk size asked for, in gibibytes, or absent when none was asked.
   */
  const disk = diskGiBArgument(diskGiB,);
  /**
   The floors this listing asks about, read as a create reads them.
   */
  const request: SizeRequest = {
    ...((disk === NO_NUMBER) ? {} : { diskGiB: disk, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  };
  /**
   The guest configuration the image resolves to, which decides the disk.
   */
  const guest = guestOfImage({
    resolved: await resolveImage(image ?? DEFAULT_IMAGE,),
  },);
  /**
   The numbers and the disk a create with these arguments would allocate.
   */
  const allocation = guestAllocation({
    ...((disk === NO_NUMBER) ? {} : { diskGiB: disk, }),
    guest,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  return {
    lines: [
      `on this machine a create ${
        isEmptySizeRequest({ request, },)
          ? 'with no numbers gets the defaults, and bills nothing'
          : 'gets exactly what it asks for, and bills nothing'
      }, so there is one machine to take and no second size to compare:`,
      `* ${describeGuestAllocation({ allocation, },)}${TAKEN_MARK}`,
    ],
  };
}
