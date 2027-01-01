/**
 Time to find the disks below a path grows with the mount table and block
 device listing it reads, not with their square.

 A caller supplies the mount table text and the block device names the search
 reads, whose length the caller does not choose. Each timing runs one shape at
 two sizes in turns on this thread's processor time and checks the ratio of the
 two, never an absolute time. Work in proportion to the listing measures near 2
 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  disksBelow,
  type LocalResourceSources,
  mountLine,
  type StandInComputer,
  type StandInDevice,
  standInSources,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; Google Cloud runs on 2026-12-25 measured 1.90 and
 1.97 for the mount table, 2.03 and 2.36 for the device listing, and 3.80 to
 3.96 for the mapped chain before the mend and 2.10 after.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Mount table lines the smaller timed search reads.
 */
const MOUNT_TABLE_SIZE = 4_000;

/**
 Block devices the smaller timed search reads.
 */
const BLOCK_DEVICE_COUNT = 2_000;

/**
 Mapped devices in the smaller chain the timed search follows.
 */
const DEVICE_CHAIN_DEPTH = 1_000;

/**
 Time the stand-in clock moves between two reads. The search reads no clock,
 so this only satisfies the source shape.
 */
const STAND_IN_ELAPSED_MS = 1;

/**
 Device name of the disk at the bottom of a mapped device chain.
 */
const BOTTOM_DISK_NAME = 'sda';

/**
 Device number of the disk at the bottom of a mapped device chain.
 */
const BOTTOM_DISK_NUMBER = '8:0';

/**
 Device number of the first mapped device of a chain.
 */
const FIRST_MAPPED_DEVICE_NUMBER = '253:0';

//endregion Bound

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

/**
 One stand-in computer with a long stack of root mounts over one ZFS pool.

 @param mountCount - Mount table lines to put in the table

 @returns The computer
 */
function rootMountStack({ mountCount, }: { readonly mountCount: number; },): StandInComputer {
  return {
    devices: [{
      name: BOTTOM_DISK_NAME,
      number: BOTTOM_DISK_NUMBER,
      pool: 'tank',
    },],
    mounts: Array.from(
      { length: mountCount, },
      function rootMount() {
        return mountLine({
          fileSystem: 'zfs',
          mountPoint: '/',
          source: 'tank/root',
        },);
      },
    ),
  };
}

/**
 One stand-in computer with a long block device listing and one pool member.

 @param deviceCount - Block devices in `/sys/class/block`

 @returns The computer
 */
function blockDeviceListing({ deviceCount, }: { readonly deviceCount: number; },): StandInComputer {
  return {
    devices: Array.from(
      { length: deviceCount, },
      function deviceAt(_unused, index,): StandInDevice {
        return {
          name: `disk-${String(index,)}`,
          number: `8:${String(index,)}`,
          ...(index === 0 ? { pool: 'tank', } : {}),
        };
      },
    ),
    mounts: [mountLine({
      fileSystem: 'zfs',
      mountPoint: '/',
      source: 'tank/root',
    },),],
  };
}

/**
 One stand-in computer with a chain of mapped devices over one disk.

 @param depth - Mapped devices above the disk

 @returns The computer
 */
function mappedDeviceChain({ depth, }: { readonly depth: number; },): StandInComputer {
  return {
    devices: [
      ...Array.from(
        { length: depth, },
        function mappedAt(_unused, index,): StandInDevice {
          return {
            name: `dm-${String(index,)}`,
            number: `253:${String(index,)}`,
            below: index === (depth - 1)
              ? [BOTTOM_DISK_NAME,]
              : [`dm-${String(index + 1,)}`,],
          };
        },
      ),
      {
        name: BOTTOM_DISK_NAME,
        number: BOTTOM_DISK_NUMBER,
      },
    ],
    mounts: [mountLine({
      device: FIRST_MAPPED_DEVICE_NUMBER,
      fileSystem: 'ext4',
      mountPoint: '/',
      source: '/dev/dm-0',
    },),],
  };
}

/**
 Sources over one stand-in computer, with the counters unused by a search.

 @param computer - Stand-in computer to read

 @returns Probe sources
 */
function sourcesOf(computer: StandInComputer,): LocalResourceSources {
  return standInSources({
    computer,
    counters: [],
    elapsedMs: STAND_IN_ELAPSED_MS,
  },);
}

await describe({
  name: disksBelow.name,
  concurrency: 1,
  children: [
    it({
      name: 'reads a long mount table in time that grows with its entries',
      fn: async () => {
        /**
         Sources already made, by size.
         */
        const made = new Map<number, LocalResourceSources>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (mountCount,) => {
            /**
             Sources of this size, made on the first round that asks.
             */
            const existing = made.get(mountCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made sources for this size.
             */
            const created = sourcesOf(rootMountStack({ mountCount, },),);
            made.set(
              mountCount,
              created,
            );
            return created;
          },
          run: async (sources,) => {
            /**
             Disks found below the root mount.
             */
            const found = await disksBelow({
              path: '/',
              sources,
            },);
            expect(found,).toEqual({ disks: [BOTTOM_DISK_NAME,], },);
          },
          size: MOUNT_TABLE_SIZE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'mount table entries',
          measurement,
        },);
      },
    },),
    it({
      name: 'reads a long block device listing in time that grows with its devices',
      fn: async () => {
        /**
         Sources already made, by size.
         */
        const made = new Map<number, LocalResourceSources>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (deviceCount,) => {
            /**
             Sources of this size, made on the first round that asks.
             */
            const existing = made.get(deviceCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made sources for this size.
             */
            const created = sourcesOf(blockDeviceListing({ deviceCount, },),);
            made.set(
              deviceCount,
              created,
            );
            return created;
          },
          run: async (sources,) => {
            /**
             Disks found below the root mount.
             */
            const found = await disksBelow({
              path: '/',
              sources,
            },);
            expect(found,).toEqual({ disks: ['disk-0',], },);
          },
          size: BLOCK_DEVICE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'block device listing',
          measurement,
        },);
      },
    },),
    it({
      name: 'walks a long chain of mapped devices in time that grows with its devices',
      fn: async () => {
        /**
         Sources already made, by size.
         */
        const made = new Map<number, LocalResourceSources>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (depth,) => {
            /**
             Sources of this size, made on the first round that asks.
             */
            const existing = made.get(depth,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made sources for this size.
             */
            const created = sourcesOf(mappedDeviceChain({ depth, },),);
            made.set(
              depth,
              created,
            );
            return created;
          },
          run: async (sources,) => {
            /**
             Disks found below the mapped device mount.
             */
            const found = await disksBelow({
              path: '/mnt',
              sources,
            },);
            expect(found,).toEqual({ disks: [BOTTOM_DISK_NAME,], },);
          },
          size: DEVICE_CHAIN_DEPTH,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'mapped device chain',
          measurement,
        },);
      },
    },),
  ],
},);
