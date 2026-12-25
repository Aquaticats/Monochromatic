/**
 A computer's mount table, block devices and disk counters held in memory, so
 that a disk case reads nothing of the host and waits for no time.

 @module
 */

import {
  probeLocalResources,
  type GpuProbeAnswer,
  type LocalResourceProbe,
  type LocalResourceSources,
} from '../../dist/final/node/index.mjs';

/**
 One block device of the stand-in computer.
 */
export type StandInDevice = {
  readonly name: string;
  /**
   `major:minor` number.
   */
  readonly number: string;
  /**
   Disk this device is a partition of.
   */
  readonly partitionOf?: string;
  /**
   Devices a mapped device lies on.
   */
  readonly below?: readonly string[];
  /**
   Pool the udev database labels it a member of.
   */
  readonly pool?: string;
};

/**
 What the stand-in computer is made of.
 */
export type StandInComputer = {
  /**
   Lines of `/proc/self/mountinfo`.
   */
  readonly mounts: readonly string[];
  readonly devices?: readonly StandInDevice[];
  /**
   btrfs file systems, each the names of its devices.
   */
  readonly btrfs?: readonly (readonly string[])[];
  /**
   Paths that resolve to another path.
   */
  readonly links?: Readonly<Record<string, string>>;
  /**
   Paths that do not exist.
   */
  readonly missing?: readonly string[];
};

/**
 The error the operating system gives for a path that is not there.

 @param path - missing path

 @returns the error

 @example
 ```ts
 throw missing('/a');
 ```
 */
function missing(path: string,): Error & { code: string; } {
  return Object.assign(
    new Error(`ENOENT: no such file, ${path}`,),
    { code: 'ENOENT', },
  );
}

/**
 One mount table line.

 @param device - device number of the mounted file system

 @param fileSystem - type of the file system

 @param mountPoint - folder it is mounted on

 @param source - device or pool the mount names

 @returns the line

 @example
 ```ts
 mountLine({ fileSystem: 'zfs', mountPoint: '/', source: 'tank/root' });
 ```
 */
export function mountLine({
  device = '0:1',
  fileSystem,
  mountPoint,
  source,
}: {
  readonly device?: string;
  readonly fileSystem: string;
  readonly mountPoint: string;
  readonly source: string;
},): string {
  return `1 2 ${device} / ${mountPoint} rw,noatime shared:1 - ${fileSystem} ${source} rw`;
}

/**
 The text of `/proc/diskstats` with one busy counter per disk, padded with
 several spaces as Linux pads it.

 @param busy - busy milliseconds by disk name

 @returns file text

 @example
 ```ts
 diskstatsText({ sda: 10 });
 ```
 */
export function diskstatsText(busy: Readonly<Record<string, number>>,): string {
  return Object.entries(busy,)
    .map(function line(entry: readonly [string, number],) {
      /**
       Disk and its busy milliseconds.
       */
      const [
        name,
        milliseconds,
      ] = entry;
      return `   8       0 ${name} 1 0 8 0 1 0 8 0 0 ${String(milliseconds,)} 0 0 0 0 0 0 0\n`;
    },)
    .join('',);
}

/**
 No graphics processor, as a computer without `nvidia-smi` answers.

 @returns the answer

 @example
 ```ts
 await noGraphicsProcessor();
 ```
 */
function noGraphicsProcessor(): Promise<GpuProbeAnswer> {
  return Promise.resolve({ kind: 'absent', },);
}

/**
 No file system, for the disk readings, which ask for none.

 @param path - path asked about

 @returns a refusal

 @example
 ```ts
 await noFileSystem('/a');
 ```
 */
function noFileSystem(path: string,): Promise<never> {
  return Promise.reject(missing(path,),);
}

/**
 A wait that takes no time.

 @returns at once

 @example
 ```ts
 await noWait();
 ```
 */
function noWait(): Promise<void> {
  return Promise.resolve();
}

/**
 Sources that answer as the stand-in computer, for the disk readings.

 @param computer - mounts and devices

 @param counters - `/proc/diskstats` text of each read, in order

 @param elapsedMs - time the stand-in clock moves between two reads

 @returns the sources a disk reading uses

 @example
 ```ts
 const sources = standInSources({ computer, counters, elapsedMs: 1_000 });
 ```
 */
export function standInSources({
  computer,
  counters,
  elapsedMs,
}: {
  readonly computer: StandInComputer;
  readonly counters: readonly string[];
  readonly elapsedMs: number;
},): LocalResourceSources {
  /**
   Files of the stand-in computer.
   */
  const files = new Map<string, string>([
    [
      '/proc/self/mountinfo',
      `${computer.mounts
        .join('\n',)}\n`,
    ],
  ],);
  /**
   Folders of the stand-in computer.
   */
  const folders = new Map<string, string[]>([
    [
      '/sys/class/block',
      [],
    ],
    [
      '/sys/fs/btrfs',
      ['features',],
    ],
  ],);
  /**
   Paths that resolve to another one.
   */
  const links = new Map<string, string>(Object.entries(computer.links ?? {},),);
  for (const device of computer.devices ?? []) {
    folders.get('/sys/class/block',)
      ?.push(device.name,);
    folders.set(
      `/sys/class/block/${device.name}`,
      (device.partitionOf === undefined) ? ['dev',] : [
        'dev',
        'partition',
      ],
    );
    folders.set(
      `/sys/class/block/${device.name}/slaves`,
      [...device.below ?? [],],
    );
    files.set(
      `/sys/class/block/${device.name}/dev`,
      `${device.number}\n`,
    );
    files.set(
      `/run/udev/data/b${device.number}`,
      (device.pool === undefined) ? 'E:ID_FS_TYPE=ext4\n' : `E:ID_FS_LABEL=${device.pool}\nE:ID_FS_TYPE=zfs_member\n`,
    );
    /**
     The device's folder among the computer's buses, below its disk's for a partition.
     */
    const place = (device.partitionOf === undefined)
      ? `/sys/devices/${device.name}`
      : `/sys/devices/${device.partitionOf}/${device.name}`;
    links.set(
      `/sys/class/block/${device.name}`,
      place,
    );
    links.set(
      `/sys/dev/block/${device.number}`,
      place,
    );
  }
  for (const [
    index,
    devices,
  ] of (computer.btrfs ?? []).entries()) {
    folders.get('/sys/fs/btrfs',)
      ?.push(`id-${String(index,)}`,);
    folders.set(
      `/sys/fs/btrfs/id-${String(index,)}/devices`,
      [...devices,],
    );
  }
  /**
   How many times the counters and the clock were read.
   */
  const reads = {
    clock: 0,
    counters: 0,
  };
  return {
    diskBusySampleIntervalMs: 1,
    gpu: noGraphicsProcessor,
    listDirectory: function list(path: string,): Promise<readonly string[]> {
      /**
       Names in the folder.
       */
      const names = folders.get(path,);
      return (names === undefined) ? noFileSystem(path,) : Promise.resolve(names,);
    },
    now: function clock(): number {
      reads.clock += 1;
      return (reads.clock - 1) * elapsedMs;
    },
    readText: function read(path: string,): Promise<string> {
      if (path === '/proc/diskstats') {
        /**
         Counters of this read.
         */
        const counted = counters[reads.counters];
        reads.counters += 1;
        return (counted === undefined) ? noFileSystem(path,) : Promise.resolve(counted,);
      }
      /**
       Text of the file.
       */
      const text = files.get(path,);
      return (text === undefined) ? noFileSystem(path,) : Promise.resolve(text,);
    },
    resolvePath: function resolve(path: string,): Promise<string> {
      if (computer.missing
        ?.includes(path,)
        === true)
        return noFileSystem(path,);
      return Promise.resolve(links.get(path,) ?? path,);
    },
    statfs: noFileSystem,
    wait: noWait,
  };
}

/**
 Percent in a whole.
 */
const PERCENT = 100;

/**
 Kibibytes per gibibyte, the unit `/proc/meminfo` counts in.
 */
const KIBIBYTES_PER_GIBIBYTE = 1_048_576;

/**
 Milliseconds between the two reads of the counters in
 {@link probeWithOnlyTheDiskBusy}: a whole number of them for each percent.
 */
const PROBE_ELAPSED_MS = PERCENT * 10;

/**
 What the probe answers on a computer whose processor and memory are idle, whose
 file systems are empty, and whose one drive, below both folders, is busy for the
 given share of the time.

 It has a processor and a gibibyte of memory for each percent, so that no job of
 the usual size comes near the line for what a job asks: the drive alone decides.

 @param busyPercent - share of the time the drive had work to do

 @returns the probe's answer

 @example
 ```ts
 const probe = await probeWithOnlyTheDiskBusy(LXO_THRESHOLD_PERCENT,);
 ```
 */
export async function probeWithOnlyTheDiskBusy(busyPercent: number,): Promise<LocalResourceProbe> {
  /**
   The drive, its pool and the counters of its two reads.
   */
  const sources = standInSources({
    computer: {
      devices: [
        {
          name: 'nvme0n1',
          number: '259:0',
        },
        {
          name: 'nvme0n1p2',
          number: '259:2',
          partitionOf: 'nvme0n1',
          pool: 'tank',
        },
      ],
      mounts: [mountLine({
        fileSystem: 'zfs',
        mountPoint: '/',
        source: 'tank/root',
      },),],
    },
    counters: [
      diskstatsText({ nvme0n1: 0, },),
      diskstatsText({ nvme0n1: (PROBE_ELAPSED_MS / PERCENT) * busyPercent, },),
    ],
    elapsedMs: PROBE_ELAPSED_MS,
  },);
  /**
   How often `/proc/stat` was read.
   */
  const processor = { reads: 0, };
  return await probeLocalResources({
    ...sources,
    cpuSampleIntervalMs: 1,
    dataDir: '/home/a/.local/share/mvm',
    readText: async function read(path: string,): Promise<string> {
      if (path === '/proc/stat') {
        processor.reads += 1;
        // Only idle time passes between the two reads.
        return `cpu  0 0 0 ${String(PERCENT * processor.reads,)} 0 0 0 0 0 0\n${
          Array.from(
            { length: PERCENT, },
            function oneProcessor(
              _nothing,
              index,
            ) {
              return `cpu${String(index,)} 0 0 0 0 0 0 0 0 0 0\n`;
            },
          )
            .join('',)
        }`;
      }
      if (path === '/proc/meminfo') {
        /**
         All of the memory, all of it available.
         */
        const total = PERCENT * KIBIBYTES_PER_GIBIBYTE;
        return `MemTotal: ${String(total,)} kB\nMemAvailable: ${String(total,)} kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n`;
      }
      return await sources.readText(path,);
    },
    statfs: function emptyFileSystem() {
      return Promise.resolve({
        bavail: PERCENT,
        bfree: PERCENT,
        blocks: PERCENT,
        bsize: 4_096,
      },);
    },
    worktreeDir: '/home/a/work',
  },);
}
