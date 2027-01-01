/**
 Cases for the local backend's size listing: what a create with the same
 arguments would allocate, printed without creating anything.

 Nothing here touches libvirt, a disk or a network: the numbers come from
 {@link guestAllocation}, which a create reads before it defines its domain, so
 these cases hold the words and the arithmetic of a create that bills nothing.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEFAULT_LINUX_DISK_GIB,
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  MEBIBYTES_PER_GIBIBYTE,
  sizes,
  TAKEN_MARK,
} from '../dist/final/node/index.mjs';

//region The numbers a create allocates

/**
 The numbers a case asks the host for, chosen away from the defaults so a listing
 that echoed the defaults instead of the ask would fail.
 */
const ASKED_VCPUS = 2;

/**
 The memory a case asks the host for, in gibibytes.
 */
const ASKED_MEMORY_GIB = 8;

//endregion The numbers a create allocates

await describe({
  name: sizes.name,
  children: [
    //region What it prints

    it({
      name: 'prints the numbers a create with no arguments allocates, and that they bill nothing',
      fn: async () => {
        const answer = await sizes({},);
        expect(answer.lines[0],).toContain('gets the defaults, and bills nothing',);
        expect(answer.lines[1],).toContain(`${String(DEFAULT_VCPUS,)} vCPUs`,);
        expect(answer.lines[1],).toContain(`${String(DEFAULT_MEMORY_MIB,)} MiB`,);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
        // The mark's two channels: a leading glyph and the words beside it.
        expect(answer.lines[1]?.startsWith('* ',),).toBe(true,);
        // Nothing is chosen here, so there is nothing to compare: one row.
        expect(answer.lines,).toHaveLength(2,);
      },
    },),
    it({
      name: 'prints exactly the numbers a create with the same arguments allocates',
      fn: async () => {
        const answer = await sizes({
          memoryGiB: ASKED_MEMORY_GIB,
          vcpus: ASKED_VCPUS,
        },);
        expect(answer.lines[0],).toContain('gets exactly what it asks for, and bills nothing',);
        expect(answer.lines[1],).toContain(`${String(ASKED_VCPUS,)} vCPUs`,);
        expect(answer.lines[1],).toContain(
          `${String(ASKED_MEMORY_GIB * MEBIBYTES_PER_GIBIBYTE,)} MiB`,
        );
        // The memory in gibibytes, to two decimals, is what the mebibytes come to.
        expect(answer.lines[1],).toContain(`${(ASKED_MEMORY_GIB).toFixed(2,)} GiB`,);
      },
    },),
    it({
      name: 'prints the larger disk a Windows guest is allocated',
      fn: async () => {
        /**
         What a Windows create would allocate.
         */
        const windows = await sizes({ image: 'windows', },);
        /**
         What a Linux create would allocate.
         */
        const linux = await sizes({ image: 'ubuntu', },);
        expect(windows.lines[1],).toContain('a 40G disk',);
        expect(linux.lines[1],).toContain(`a ${String(DEFAULT_LINUX_DISK_GIB,)}G disk`,);
      },
    },),

    //endregion What it prints
  ],
},);
