/**
 Reads every local resource reading and says whether any measured one reaches
 the `LXO` threshold, and describes those readings.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readDiskBusy, } from './read-disk-busy.ts';
import { gpuReadings, } from './read-gpu.ts';
import {
  readCpu,
  readDisk,
  readMemoryAndSwap,
} from './read-load-readings.ts';
import {
  LXO_THRESHOLD_PERCENT,
  type LocalResourceProbe,
  type LocalResourceSources,
  type ResourceReading,
} from './reading-types.ts';

//region Logger

/**
 Logger root of the readings.
 */
const l = tagged({ tag: 'computer-load', },);

//endregion Logger

/**
 Reads the local resources and says whether any measured one reaches the `LXO`
 threshold.

 @param sources - sources to read

 @returns every reading and the first resource at or above the threshold

 @example
 ```ts
 const probe = await probeLocalResources(sources);
 if (probe.atOrAboveThreshold) console.error(probe.thresholdResource?.resource);
 ```
 */
export async function probeLocalResources(
  sources: LocalResourceSources,
): Promise<LocalResourceProbe> {
  /**
   Folder of the guests' files.
   */
  const dataDir = sources.dataDir ?? process.cwd();
  /**
   Folder the command was started in.
   */
  const worktreeDir = sources.worktreeDir ?? process.cwd();
  /**
   How busy the disks below the two folders are, read while the other resources
   are, so that its interval adds no time.
   */
  const [
    others,
    busy,
  ] = await Promise.all([
    (async function readOthers(): Promise<readonly ResourceReading[]> {
      return [
        await readCpu(sources,),
        ...await readMemoryAndSwap(sources,),
        await readDisk({
          path: dataDir,
          resource: 'disk-data-dir',
          sources,
        },),
        await readDisk({
          path: worktreeDir,
          resource: 'disk-worktree',
          sources,
        },),
        ...gpuReadings(await sources.gpu(),),
      ];
    })(),
    readDiskBusy({
      folders: [
        {
          path: dataDir,
          resource: 'disk-busy-data-dir',
        },
        {
          path: worktreeDir,
          resource: 'disk-busy-worktree',
        },
      ],
      sources,
    },),
  ],);
  /**
   Readings of every resource this host can report.
   */
  const readings: readonly ResourceReading[] = [
    ...others,
    ...busy,
  ];
  /**
   First measured reading at or above the threshold.
   */
  const thresholdResource = readings.find(function atThreshold(reading,) {
    return (reading.status === 'measured') && reading.atOrAboveThreshold;
  },);
  return {
    atOrAboveThreshold: thresholdResource !== undefined,
    readings,
    ...(thresholdResource === undefined ? {} : { thresholdResource, }),
  };
}

//endregion Probe

//region Describing readings

/**
 Formats one reading into a log line naming its resource, values, fraction and
 source.

 @param reading - reading to describe

 @returns one sentence

 @example
 ```ts
 describeResourceReading(reading);
 ```
 */
export function describeResourceReading(reading: ResourceReading,): string {
  if (reading.status !== 'measured') {
    return `${reading.resource}: ${reading.status}${(reading.detail === undefined) ? '' : ` (${reading.detail})`} from ${reading.source}`;
  }
  return `${reading.resource}: ${String(reading.used,)} of ${String(reading.total,)} (${String(reading.fraction ?? 0,)}), ${reading.atOrAboveThreshold ? 'at or above' : 'below'} the ${String(LXO_THRESHOLD_PERCENT,)}% LXO threshold, read from ${reading.source}`;
}

/**
 Logs every reading of a local probe so a person can see why the work did or did
 not stay local.

 @param probe - probe answer

 @example
 ```ts
 logLocalResourceReadings(probe);
 ```
 */
export function logLocalResourceReadings(probe: LocalResourceProbe,): void {
  /**
   Logger scoped to the probe log.
   */
  const rl = tagged({
    tag: logLocalResourceReadings.name,
    l,
  },);
  for (const reading of probe.readings) {
    rl.info(describeResourceReading(reading,),);
  }
}

//endregion Describing readings
