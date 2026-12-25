/**
 Controls for the busy share of the disks below the data folder and the worktree:
 the way from a ZFS pool, a mapped device, a plain partition and btrfs to the
 disks, what is unknown, and the `LXO` threshold on the share.

 Every case reads a computer held in memory; none reads this host or waits.

 @module
 */

import { setImmediate as nextTurn, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  describeResourceReading,
  DISK_BUSY_SAMPLE_INTERVAL_MS,
  LXO_THRESHOLD_PERCENT,
  probeLocalResources,
  type LocalResourceSources,
  type ResourceReading,
} from '../../dist/final/node/index.mjs';
import {
  diskstatsText,
  mountLine,
  standInSources,
  type StandInComputer,
  type StandInDevice,
} from './fixture.disks-of-a-machine.ts';

//region Fixtures

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Milliseconds the stand-in clock moves between the two reads; a whole number of
 milliseconds per percent, so that a share just below the threshold is exact.
 */
const ELAPSED_MS = PERCENT * 10;

/**
 Busy milliseconds that are one percent of {@link ELAPSED_MS}.
 */
const MS_OF_ONE_PERCENT = ELAPSED_MS / PERCENT;

/**
 Data folder of the stand-in computer.
 */
const DATA_FOLDER = '/home/a/.local/share/mvm';

/**
 Worktree of the stand-in computer, on an encrypted second drive.
 */
const WORKTREE = '/mnt/second/work';

/**
 A pool drive, its neighbour of another pool, an encrypted drive and a plain one.
 */
const DEVICES: readonly StandInDevice[] = [
  { name: 'nvme0n1', number: '259:0', },
  { name: 'nvme0n1p2', number: '259:2', partitionOf: 'nvme0n1', pool: 'tank', },
  { name: 'nvme1n1', number: '259:3', },
  { name: 'nvme1n1p1', number: '259:4', partitionOf: 'nvme1n1', pool: 'other', },
  { name: 'sda', number: '8:0', },
  { name: 'dm-2', number: '252:2', below: ['sda',], },
  { name: 'sdb', number: '8:16', },
  { name: 'sdb1', number: '8:17', partitionOf: 'sdb', },
  { name: 'sdc', number: '8:32', },
];

/**
 The data folder on ZFS and the worktree on btrfs on a mapped device.
 */
const BOTH: StandInComputer = {
  devices: DEVICES,
  links: { '/dev/mapper/second': '/dev/dm-2', },
  mounts: [
    mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'tank/root', },),
    mountLine({ fileSystem: 'btrfs', mountPoint: '/mnt/second', source: '/dev/mapper/second', },),
  ],
};

/**
 Counters that leave every disk idle but for the ones given, as shares in percent.

 @param shares - busy percent by disk

 @returns the two reads

 @example
 ```ts
 countersOf({ sda: 10 });
 ```
 */
function countersOf(shares: Readonly<Record<string, number>>,): readonly string[] {
  /**
   Every disk of the fixture.
   */
  const disks = [
    'nvme0n1',
    'nvme1n1',
    'sda',
    'sdb',
    'sdc',
  ];
  /**
   Counter of each disk at the first read.
   */
  const atStart = disks.map(function start(disk,): readonly [string, number] {
    return [
      disk,
      0,
    ];
  },);
  /**
   Counter of each disk at the second read.
   */
  const atEnd = disks.map(function end(disk,): readonly [string, number] {
    return [
      disk,
      (shares[disk] ?? 0) * MS_OF_ONE_PERCENT,
    ];
  },);
  return [
    diskstatsText(Object.fromEntries(atStart,),),
    diskstatsText(Object.fromEntries(atEnd,),),
  ];
}

/**
 The disk readings of one probe of a stand-in computer.

 @param computer - mounts and devices

 @param counters - text of each read of the counters

 @param dataDir - data folder

 @param worktreeDir - worktree

 @param now - clock that replaces the stand-in's

 @param resolvePath - way of following links that replaces the stand-in's

 @returns the readings whose name starts with `disk-busy`, and the whole probe

 @example
 ```ts
 await busyOf({ computer: BOTH });
 ```
 */
async function busyOf({
  computer,
  counters = countersOf({},),
  dataDir = DATA_FOLDER,
  worktreeDir = WORKTREE,
  now,
  resolvePath,
}: {
  readonly computer: StandInComputer;
  readonly counters?: readonly string[];
  readonly dataDir?: string;
  readonly worktreeDir?: string;
  readonly now?: LocalResourceSources['now'];
  readonly resolvePath?: LocalResourceSources['resolvePath'];
},) {
  /**
   What the probe answered.
   */
  const probe = await probeLocalResources({
    ...standInSources({
      computer,
      counters,
      elapsedMs: ELAPSED_MS,
    },),
    dataDir,
    worktreeDir,
    ...((now === undefined) ? {} : { now, }),
    ...((resolvePath === undefined) ? {} : { resolvePath, }),
  },);
  return {
    busy: probe.readings.filter(function isBusy(reading,) {
      return reading.resource.startsWith('disk-busy',);
    },),
    probe,
  };
}

/**
 Names of readings, sorted.

 @param readings - readings

 @returns their resource names

 @example
 ```ts
 namesOf(busy); // ['disk-busy-sda']
 ```
 */
function namesOf(readings: readonly ResourceReading[],): readonly string[] {
  return readings.map(function name(reading,) {
    return reading.resource;
  },).toSorted();
}

/**
 One computer whose whole tree is one mount.

 @param fileSystem - type of the mounted file system

 @param source - its source

 @param device - its device number

 @returns the computer

 @example
 ```ts
 oneMount({ fileSystem: 'ext4', source: '/dev/sdb1', device: '8:17' });
 ```
 */
function oneMount({
  fileSystem,
  source,
  device = '0:1',
}: {
  readonly fileSystem: string;
  readonly source: string;
  readonly device?: string;
},): StandInComputer {
  return {
    devices: DEVICES,
    mounts: [mountLine({ device, fileSystem, mountPoint: '/', source, },),],
  };
}

//endregion Fixtures

await describe({
  name: 'busy share of the disks under the LXO threshold',
  children: [
    it({
      name: 'finds the drive of a ZFS pool and the drive under a mapped device, and no other drive',
      fn: async () => {
        const { busy, } = await busyOf({ computer: BOTH, },);
        expect(namesOf(busy,),).toEqual([
          'disk-busy-nvme0n1',
          'disk-busy-sda',
        ],);
      },
    },),
    it({
      name: 'counts a plain partition as its disk, told from the device number',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: oneMount({ device: '8:17', fileSystem: 'ext4', source: '/dev/root', },),
        },);
        expect(namesOf(busy,),).toEqual(['disk-busy-sdb',],);
      },
    },),
    it({
      name: 'counts every device of a btrfs file system over several',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            ...oneMount({ fileSystem: 'btrfs', source: '/dev/sdb1', },),
            btrfs: [
              ['sdc',],
              [
                'sdb1',
                'dm-2',
              ],
            ],
          },
        },);
        expect(namesOf(busy,),).toEqual([
          'disk-busy-sda',
          'disk-busy-sdb',
        ],);
      },
    },),
    it({
      name: 'takes the deepest mount above a folder, and reads a mount point written with an escape',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            devices: DEVICES,
            // The deeper mount stands before the shallower one, so that the order of the table does not decide.
            mounts: [
              mountLine({ fileSystem: 'zfs', mountPoint: '/home/a', source: 'tank/home', },),
              mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'other/root', },),
              mountLine({ device: '8:0', fileSystem: 'ext4', mountPoint: String.raw`/mnt/a\040disk`, source: '/dev/sda', },),
            ],
          },
          dataDir: '/home/a/x',
          worktreeDir: '/mnt/a disk/work',
        },);
        expect(namesOf(busy,),).toEqual([
          'disk-busy-nvme0n1',
          'disk-busy-sda',
        ],);
      },
    },),
    it({
      name: 'takes no mount whose name only starts like the name of a folder on the way',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            devices: DEVICES,
            mounts: [
              mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'other/root', },),
              mountLine({ fileSystem: 'zfs', mountPoint: '/home/a', source: 'tank/home', },),
            ],
          },
          dataDir: '/home/ab/x',
          worktreeDir: '/home/ab',
        },);
        expect(namesOf(busy,),).toEqual(['disk-busy-nvme1n1',],);
      },
    },),
    it({
      name: 'takes the mount that lies over another at the same point',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            devices: DEVICES,
            mounts: [
              mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'other/root', },),
              mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'tank/root', },),
            ],
          },
        },);
        expect(namesOf(busy,),).toEqual(['disk-busy-nvme0n1',],);
      },
    },),
    it({
      name: 'asks about the folder above a data folder that is not there yet',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            ...BOTH,
            missing: [DATA_FOLDER,],
          },
        },);
        expect(namesOf(busy,),).toContain('disk-busy-nvme0n1',);
      },
    },),
    ...([
      { fileSystem: 'fuse.sshfs', source: 'host:/srv', },
      { fileSystem: 'overlay', source: 'overlay', },
      { fileSystem: 'zfs', source: 'absent-pool/data', },
    ]).map(function buildUnknown(testCase,): ReturnType<typeof it> {
      return it({
        name: `says unknown, and sends nothing away, for ${testCase.fileSystem} from ${testCase.source}`,
        fn: async () => {
          const { busy, probe, } = await busyOf({
            computer: oneMount(testCase,),
            counters: countersOf({ nvme0n1: PERCENT, sda: PERCENT, },),
          },);
          expect(namesOf(busy,),).toEqual([
            'disk-busy-data-dir',
            'disk-busy-worktree',
          ],);
          for (const reading of busy) {
            expect(reading.status,).toBe('unknown',);
            expect(reading.detail,).toContain(testCase.source,);
          }
          expect(probe.atOrAboveThreshold,).toBe(false,);
        },
      },);
    },),
    it({
      name: 'keeps the disks it can tell beside a folder whose disks it cannot',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: {
            ...BOTH,
            mounts: [
              mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'tank/root', },),
              mountLine({ fileSystem: 'tmpfs', mountPoint: '/mnt/second', source: 'tmpfs', },),
            ],
          },
        },);
        expect(namesOf(busy,),).toEqual([
          'disk-busy-nvme0n1',
          'disk-busy-worktree',
        ],);
      },
    },),
    it({
      name: 'says unknown when the mount table cannot be read or names no mount above',
      fn: async () => {
        /**
         A table with a line that is no mount and one mount elsewhere.
         */
        const elsewhere = await busyOf({
          computer: {
            mounts: [
              'not a mount',
              mountLine({ fileSystem: 'ext4', mountPoint: '/srv', source: '/dev/sda', },),
            ],
          },
        },);
        /**
         A folder that neither it nor any folder above it resolves.
         */
        const unresolved = await busyOf({
          computer: BOTH,
          resolvePath: async function refuse(path: string,): Promise<string> {
            throw new Error(`EACCES ${path}`,);
          },
        },);
        for (const { busy, } of [
          elsewhere,
          unresolved,
        ]) {
          expect(namesOf(busy,),).toEqual([
            'disk-busy-data-dir',
            'disk-busy-worktree',
          ],);
          expect(busy[0]?.status,).toBe('unknown',);
        }
      },
    },),
    it({
      name: 'says unknown for a disk the counters do not name, or whose counter went back',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: BOTH,
          counters: [
            diskstatsText({ nvme0n1: ELAPSED_MS, },),
            diskstatsText({ nvme0n1: 0, },),
          ],
        },);
        for (const reading of busy)
          expect(reading.status,).toBe('unknown',);
        expect(busy,).toHaveLength(2,);
      },
    },),
    it({
      name: 'says unknown when no time passed between the reads',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: BOTH,
          now: function frozen() {
            return 0;
          },
        },);
        for (const reading of busy)
          expect(reading.status,).toBe('unknown',);
      },
    },),
    it({
      name: 'says unknown, once, when the counters cannot be read',
      fn: async () => {
        const { busy, probe, } = await busyOf({
          computer: BOTH,
          counters: [],
        },);
        expect(namesOf(busy,),).toEqual(['disk-busy',],);
        expect(busy[0]?.status,).toBe('absent',);
        expect(probe.atOrAboveThreshold,).toBe(false,);
      },
    },),
    ...([
      { sends: false, share: LXO_THRESHOLD_PERCENT - 1, },
      { sends: true, share: LXO_THRESHOLD_PERCENT, },
      { sends: true, share: LXO_THRESHOLD_PERCENT + 1, },
    ]).map(function buildThreshold({ sends, share, },): ReturnType<typeof it> {
      return it({
        name: `a disk busy ${String(share,)}% of the time ${sends ? 'sends the work away' : 'keeps the work'}`,
        fn: async () => {
          const { probe, } = await busyOf({
            computer: BOTH,
            counters: countersOf({ sda: share, },),
          },);
          expect(probe.atOrAboveThreshold,).toBe(sends,);
          expect(probe.thresholdResource?.resource,).toBe(sends ? 'disk-busy-sda' : undefined,);
        },
      },);
    },),
    it({
      name: 'names the disk and its share in the line that says why',
      fn: async () => {
        const { probe, } = await busyOf({
          computer: BOTH,
          counters: countersOf({ sda: LXO_THRESHOLD_PERCENT, },),
        },);
        /**
         The reading that sent the work away.
         */
        const reading = probe.thresholdResource;
        if (reading === undefined)
          throw new Error('no disk sent the work away',);
        expect(describeResourceReading(reading,),).toContain(
          `disk-busy-sda: ${String(LXO_THRESHOLD_PERCENT * MS_OF_ONE_PERCENT,)} of ${String(ELAPSED_MS,)} (${String(LXO_THRESHOLD_PERCENT / PERCENT,)})`,
        );
      },
    },),
    it({
      name: 'never reads above the whole interval, although the counter can pass it by a tick',
      fn: async () => {
        const { busy, } = await busyOf({
          computer: BOTH,
          counters: countersOf({ sda: PERCENT + 1, },),
        },);
        expect(busy.find(function isSda(reading,) {
          return reading.resource === 'disk-busy-sda';
        },)?.fraction,).toBe(1,);
      },
    },),
    it({
      name: 'reads the disks while the processor is sampled, so that their interval adds no time',
      fn: async () => {
        /**
         Waits under way now, and the most that ever were at once.
         */
        const waits = {
          most: 0,
          now: 0,
        };
        /**
         The computer, whose waits last until the next turn of the event loop.
         */
        const sources = standInSources({ computer: BOTH, counters: countersOf({},), elapsedMs: ELAPSED_MS, },);
        await probeLocalResources({
          ...sources,
          dataDir: DATA_FOLDER,
          readText: async function read(path: string,): Promise<string> {
            return (path === '/proc/stat') ? 'cpu  0 0 0 1 0 0 0 0 0 0\n' : await sources.readText(path,);
          },
          wait: async function counted(): Promise<void> {
            waits.now += 1;
            waits.most = Math.max(
              waits.most,
              waits.now,
            );
            await nextTurn();
            waits.now -= 1;
          },
          worktreeDir: WORKTREE,
        },);
        // The processor's interval and the disks', both at once.
        expect(waits.most,).toBe(2,);
      },
    },),
    it({
      name: 'reads the counters twice, the sample interval apart',
      fn: async () => {
        /**
         Waits the probe asked for.
         */
        const waits: number[] = [];
        /**
         Sources without an interval of their own.
         */
        const sources = {
          ...standInSources({ computer: BOTH, counters: countersOf({},), elapsedMs: ELAPSED_MS, },),
          dataDir: DATA_FOLDER,
          wait: async function record(milliseconds: number,): Promise<void> {
            waits.push(milliseconds,);
          },
          worktreeDir: WORKTREE,
        };
        delete (sources as { diskBusySampleIntervalMs?: number; }).diskBusySampleIntervalMs;
        await probeLocalResources(sources,);
        expect(waits,).toEqual([DISK_BUSY_SAMPLE_INTERVAL_MS,],);
      },
    },),
  ],
},);
