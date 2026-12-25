/**
 How busy the disks below the data folder and the worktree are: the share of time
 a disk had work to do, which `iostat -x` calls `%util`.

 `/proc/diskstats` counts the milliseconds each disk had a request in flight;
 two reads an interval apart give the share. A disk that serves many requests at
 once reads 100% long before it is at its limit.

 @module
 */

import {
  disksBelow,
  type DisksBelowAPath,
} from './local-resources-disks-below-a-path.ts';
import {
  DISK_BUSY_SAMPLE_INTERVAL_MS,
  measuredReading,
  nonMeasuredReading,
  NOT_A_NUMBER,
  parseNumber,
  statusOfReadError,
  type LocalResourceSources,
  type ResourceReading,
} from './local-resources-types.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 File the kernel writes every disk's counters to.
 */
const DISKSTATS_PATH = '/proc/diskstats';

/**
 Position of the disk's name among the words of one line of the file.
 */
const NAME_FIELD_INDEX = 2;

/**
 Position of the milliseconds spent doing input and output, the tenth counter
 after the name.
 */
const BUSY_MILLISECONDS_FIELD_INDEX = 12;

//endregion Constants

//region Counters

/**
 One read of the counters and when it was taken.
 */
type BusySample = {
  readonly at: number;
  readonly busy: ReadonlyMap<string, number>;
};

/**
 Reads every disk's busy milliseconds once.

 @param sources - probe sources

 @returns the counters by disk name, with the time of the read

 @example
 ```ts
 await sampleBusy(sources);
 ```
 */
async function sampleBusy(sources: LocalResourceSources,): Promise<BusySample> {
  /**
   Text of the counters.
   */
  const text = await sources.readText(DISKSTATS_PATH,);
  /**
   When they were read: the interval is measured, since a loaded computer
   overshoots a wait.
   */
  const at = sources.now();
  /**
   Busy milliseconds by disk name.
   */
  const busy = new Map<string, number>();
  for (const line of text.split('\n',)) {
    /**
     Words of the line, which Linux pads with several spaces.
     */
    const words = line.split(' ',)
      .filter(function holdsText(word,) {
        return word !== '';
      },);
    /**
     The counter.
     */
    const value = parseNumber(words[BUSY_MILLISECONDS_FIELD_INDEX] ?? '',);
    if ((typeof value) !== 'symbol') {
      busy.set(
        words[NAME_FIELD_INDEX] ?? '',
        value,
      );
    }
  }
  return {
    at,
    busy,
  };
}

/**
 The reading of one disk from two samples.

 @param disk - disk name

 @param first - earlier sample

 @param second - later sample

 @returns the reading

 @example
 ```ts
 busyReading({ disk: 'sda', first, second });
 ```
 */
function busyReading({
  disk,
  first,
  second,
}: {
  readonly disk: string;
  readonly first: BusySample;
  readonly second: BusySample;
},): ResourceReading {
  /**
   Name of the reading, which names the disk.
   */
  const resource = `disk-busy-${disk}`;
  /**
   Counter at the start.
   */
  const before = first.busy
    .get(disk,);
  /**
   Counter at the end.
   */
  const after = second.busy
    .get(disk,);
  /**
   Whole milliseconds between the reads.
   */
  const elapsed = Math.round(second.at - first.at,);
  if ((before === undefined)
    || (after === undefined)
    || (after < before)
    || (elapsed <= 0)) {
    return nonMeasuredReading({
      detail: `no usable pair of counters for ${disk}`,
      resource,
      source: DISKSTATS_PATH,
      status: 'unknown',
    },);
  }
  return measuredReading({
    resource,
    source: DISKSTATS_PATH,
    total: elapsed,
    // The counter moves in whole ticks of the kernel's clock, so it can pass the measured interval.
    used: Math.min(
      elapsed,
      after - before,
    ),
  },);
}

/**
 One of the two folders with the disks below it.
 */
type FolderOnItsDisks = {
  readonly below: DisksBelowAPath;
  readonly path: string;
  readonly resource: string;
};

/**
 Reads how busy every disk below the data folder and the worktree is, over one
 interval for all of them.

 A folder whose disks cannot be told gets a reading that says why, which sends
 nothing away: taking every disk of the computer instead would let a backup to an
 unrelated drive send work away.

 @param folders - the two folders, each with the name its unknown reading gets

 @param sources - probe sources

 @returns one reading per disk, and one per folder whose disks are unknown

 @example
 ```ts
 await readDiskBusy({ folders: [{ path: '/data', resource: 'disk-busy-data-dir' }], sources });
 ```
 */
export async function readDiskBusy({
  folders,
  sources,
}: {
  readonly folders: readonly {
    readonly path: string;
    readonly resource: string;
  }[];
  readonly sources: LocalResourceSources;
},): Promise<readonly ResourceReading[]> {
  /**
   Disks of every folder.
   */
  const found = await Promise.all(folders.map(async function of(folder,): Promise<FolderOnItsDisks> {
    return {
      ...folder,
      below: await disksBelow({
        path: folder.path,
        sources,
      },),
    };
  },),);
  /**
   Readings of the folders whose disks are unknown.
   */
  const untold = found.flatMap(function unknownOf(folder: FolderOnItsDisks,): readonly ResourceReading[] {
    return ('unknown' in folder.below)
      ? [nonMeasuredReading({
        detail: folder.below
          .unknown,
        resource: folder.resource,
        source: '/proc/self/mountinfo',
        status: 'unknown',
      },),]
      : [];
  },);
  /**
   Every disk once.
   */
  const disks = [...new Set(found.flatMap(function disksOf(folder: FolderOnItsDisks,) {
    return ('disks' in folder.below)
      ? folder.below
        .disks
      : [];
  },),),];
  if (disks.length === 0)
    return untold;
  try {
    /**
     Counters at the start of the interval.
     */
    const first = await sampleBusy(sources,);
    await sources.wait(sources.diskBusySampleIntervalMs ?? DISK_BUSY_SAMPLE_INTERVAL_MS,);
    /**
     Counters at its end.
     */
    const second = await sampleBusy(sources,);
    return [
      ...disks.map(function readingOf(disk,) {
        return busyReading({
          disk,
          first,
          second,
        },);
      },),
      ...untold,
    ];
  }
  catch (error: unknown) {
    return [
      nonMeasuredReading({
        detail: caughtValueText(error,),
        resource: 'disk-busy',
        source: DISKSTATS_PATH,
        status: statusOfReadError(error,),
      },),
      ...untold,
    ];
  }
}

//endregion Counters
