/**
 Cases for what a libvirt guest is allocated, which is the one place the guest a
 create defines and the guest a listing describes take their numbers from.

 This backend has no catalogue to choose from: a domain is defined with both
 numbers, so a create that wrote one of them is given the other from the local
 default, and a create that wrote neither is given both. The two defaults are the
 floors every backend gives a caller who wrote neither number, which the cases
 below hold beside the shared constants so the two cannot drift apart.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
  DEFAULT_LINUX_DISK_GIB,
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
  MEBIBYTES_PER_GIBIBYTE,
  REACTOS_IMAGE,
  REACTOS_MEMORY_MIB,
  reactosMemoryNotes,
} from '../dist/final/node/index.mjs';

/**
 The guest family a custom template resolves to, which is the Linux guest the
 defaults describe and the one a create that names no image family allocates.
 */
const LINUX_GUEST = guestOfImage({
  resolved: {
    customTemplatePath: '/nonexistent/stand-in.qcow2',
    kind: 'custom',
  },
},);

await describe({
  name: guestAllocation.name,
  children: [
    //region A create that wrote neither number

    it({
      name: 'gives a guest that wrote neither number four vCPUs and 8,192 MiB',
      fn: async () => {
        /**
         The numbers and the disk a numberless create defines its domain with.
         */
        const allocation = guestAllocation({ guest: LINUX_GUEST, },);
        expect(allocation.vcpus,).toBe(4,);
        expect(allocation.memoryMiB,).toBe(8_192,);
        expect(allocation.diskSize,).toBe(`${String(DEFAULT_LINUX_DISK_GIB,)}G`,);
        expect(describeGuestAllocation({ allocation, },),).toContain('4 vCPUs, 8192 MiB',);
      },
    },),
    it({
      name: 'keeps the local default equal to the floors every backend gives a numberless create',
      fn: async () => {
        // The one place the two floors live is the size request both a create and
        // its listing read; the local backend's own constants name the same two
        // numbers in the units a domain takes, so a change to either would show
        // here rather than as two backends that quietly disagree.
        expect(DEFAULT_VCPUS,).toBe(DEFAULT_FLOOR_VCPUS,);
        expect(DEFAULT_MEMORY_MIB,).toBe(DEFAULT_FLOOR_MEMORY_GIB * MEBIBYTES_PER_GIBIBYTE,);
      },
    },),

    //endregion A create that wrote neither number

    //region A create that wrote one number

    it({
      name: 'gives a guest that wrote one number that number and the local default for the other',
      fn: async () => {
        /**
         The allocation of a create that asked for two vCPUs and no memory.
         */
        const allocation = guestAllocation({
          guest: LINUX_GUEST,
          vcpus: 2,
        },);
        // A domain is defined with both numbers, so the one the caller left out
        // comes from the local default rather than from a catalogue's size.
        expect(allocation.vcpus,).toBe(2,);
        expect(allocation.memoryMiB,).toBe(8_192,);
      },
    },),
    it({
      name: 'gives a guest that wrote both numbers exactly those',
      fn: async () => {
        /**
         The allocation of a create that asked for six vCPUs and 16 GiB.
         */
        const allocation = guestAllocation({
          guest: LINUX_GUEST,
          memoryGiB: 16,
          vcpus: 6,
        },);
        expect(allocation.vcpus,).toBe(6,);
        expect(allocation.memoryMiB,).toBe(16 * MEBIBYTES_PER_GIBIBYTE,);
      },
    },),

    //endregion A create that wrote one number

    //region A ReactOS guest

    it({
      name: 'gives a ReactOS guest that wrote no memory 3 GiB, the most its devices reach',
      fn: async () => {
        const allocation = guestAllocation({ guest: REACTOS_IMAGE, },);
        expect(allocation.memoryMiB,).toBe(REACTOS_MEMORY_MIB,);
        expect(allocation.memoryMiB,).toBe(3 * MEBIBYTES_PER_GIBIBYTE,);
        expect(reactosMemoryNotes({ allocation, osFamily: 'reactos', },),).toEqual([],);
      },
    },),
    it({
      name: 'gives a ReactOS guest the memory it asked for, and says above 3 GiB that its network will not work',
      fn: async () => {
        const allocation = guestAllocation({ guest: REACTOS_IMAGE, memoryGiB: 8, },);
        expect(allocation.memoryMiB,).toBe(8 * MEBIBYTES_PER_GIBIBYTE,);
        const [note,] = reactosMemoryNotes({ allocation, osFamily: 'reactos', },);
        expect(note ?? '',).toContain('its network and USB devices will not work',);
        expect(reactosMemoryNotes({ allocation, osFamily: 'linux', },),).toEqual([],);
      },
    },),

    //endregion A ReactOS guest
  ],
},);
