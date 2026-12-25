/**
 Says what on this computer is at or above the line of rule `LXO`, read with the probe `mvm` uses,
 so the line is written down once.

 @module
 */

import {
  defaultLocalResourceSources,
  probeLocalResources,
} from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-gpu.ts';
import type {
  LocalResourceSources,
  ResourceReading,
} from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-types.ts';

//region Constants

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Start of the name the probe gives each disk's busy share.
 */
const DISK_BUSY_PREFIX = 'disk-busy-';

//endregion Constants

//region Load

/**
 Answers for the graphics card without asking it.

 @returns that there is none to read

 @example
 ```ts
 await noGraphicsCardAsked(); // { kind: 'absent' }
 ```
 */
async function noGraphicsCardAsked(): ReturnType<LocalResourceSources['gpu']> {
  return await Promise.resolve({ kind: 'absent', } as const,);
}

/**
 The sources of the probe for a note: this computer's own, without the graphics card.

 The graphics card is left out because asking for it starts a program (`nvidia-smi`) before every heavy command.

 @returns sources whose folders the caller sets

 @example
 ```ts
 await busyParts({ ...loadSourcesOfThisComputer(), worktreeDir: '/repo', dataDir: '/home/me' });
 ```
 */
function loadSourcesOfThisComputer(): LocalResourceSources {
  return {
    ...defaultLocalResourceSources(),
    gpu: noGraphicsCardAsked,
  };
}

/**
 Names one measured reading in plain words.

 @param reading - a measured reading

 @param percent - its share, in whole percent

 @returns the words, or empty text for a reading rule `LXO` does not name, such as swap

 @example
 ```ts
 partOf({ reading, percent: 72 }); // 'processor 72% busy'
 ```
 */
function partOf({
  reading,
  percent,
}: {
  readonly reading: ResourceReading;
  readonly percent: number;
},): string {
  /**
   Name the probe gives the reading.
   */
  const { resource, } = reading;
  if (resource === 'cpu')
    return `processor ${String(percent,)}% busy`;
  if (resource === 'memory')
    return `memory ${String(percent,)}% used`;
  if (resource === 'disk-worktree')
    return `disk space of this folder ${String(percent,)}% used`;
  if (resource === 'disk-data-dir')
    return `disk space of the home folder ${String(percent,)}% used`;
  if (resource.startsWith(DISK_BUSY_PREFIX,))
    return `disk ${resource.slice(DISK_BUSY_PREFIX.length,)} ${String(percent,)}% busy`;
  return '';
}

/**
 Reads the computer once and names everything at or above the line.

 @param sources - probe sources, whose `worktreeDir` is where the work starts and `dataDir` the home folder

 @returns one phrase per busy resource, none on an idle computer

 @example
 ```ts
 await busyParts(sources); // ['processor 72% busy', 'disk sda 84% busy']
 ```
 */
async function busyParts(sources: LocalResourceSources,): Promise<readonly string[]> {
  /**
   Everything the probe could read.
   */
  const { readings, } = await probeLocalResources(sources,);
  return readings.flatMap(function phrase(reading,): readonly string[] {
    if ((reading.status !== 'measured') || (!reading.atOrAboveThreshold))
      return [];
    /**
     Words naming this reading; rounded down, so no share below the line is shown as on it.
     */
    const part = partOf({
      reading,
      percent: Math.floor((reading.fraction ?? 0) * PERCENT,),
    },);
    return (part === '') ? [] : [part,];
  },);
}

//endregion Load

export {
  busyParts,
  loadSourcesOfThisComputer,
};
