/**
 Says what on this computer is at or above the line of rule `LXO`, read with the readings `mvm` uses,
 so the line is written down once.

 The readings are taken one by one and not through `mvm`'s whole probe,
 because that brings the graphics card's program, `mvm`'s folders and its process starter
 into an extension that loads in every session, which it measurably slows.

 @module
 */

import {
  readdir,
  readFile,
  realpath,
  statfs,
} from 'node:fs/promises';
import { setTimeout, } from 'node:timers/promises';

import { readDiskBusy, } from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-disk-busy.ts';
import {
  readCpu,
  readDisk,
  readMemoryAndSwap,
} from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-readings.ts';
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
 Answers for the graphics card, which is left unread: asking for it starts a program (`nvidia-smi`)
 before every heavy command.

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
 Lists one folder's names.

 @param path - folder

 @returns the names
 */
async function listNames(path: string,): Promise<readonly string[]> {
  return await readdir(path,);
}

/**
 Milliseconds of a clock that only moves forward.

 @returns the milliseconds
 */
function readClock(): number {
  return performance.now();
}

/**
 Reads one text file.

 @param path - file

 @returns its text
 */
async function readText(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Follows every link of a path.

 @param path - path

 @returns the path without links
 */
async function followLinks(path: string,): Promise<string> {
  return await realpath(path,);
}

/**
 Reads how full one file system is.

 @param path - folder on it

 @returns its block counts
 */
async function readSpace(path: string,): ReturnType<LocalResourceSources['statfs']> {
  return await statfs(path,);
}

/**
 Pauses between two readings.

 @param milliseconds - how long
 */
async function pause(milliseconds: number,): Promise<void> {
  await setTimeout(milliseconds,);
}

/**
 The sources of the readings on this computer: its own files and clock.

 @returns sources the readings are taken from

 @example
 ```ts
 await busyParts({ sources: loadSourcesOfThisComputer(), folder: '/repo', home: '/home/me' });
 ```
 */
function loadSourcesOfThisComputer(): LocalResourceSources {
  return {
    gpu: noGraphicsCardAsked,
    listDirectory: listNames,
    now: readClock,
    platform: process.platform,
    readText,
    resolvePath: followLinks,
    statfs: readSpace,
    wait: pause,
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

 @param sources - probe sources

 @param folder - folder the work starts in

 @param home - home folder, below which build folders stand

 @returns one phrase per busy resource, none on an idle computer

 @example
 ```ts
 await busyParts({ sources, folder: '/repo', home: '/home/me' }); // ['processor 72% busy', 'disk sda 84% busy']
 ```
 */
async function busyParts({
  sources,
  folder,
  home,
}: {
  readonly sources: LocalResourceSources;
  readonly folder: string;
  readonly home: string;
},): Promise<readonly string[]> {
  /**
   Every reading, taken together so that the two pauses of the processor's and the disks' readings are one.
   */
  const [
    processor,
    memory,
    here,
    underHome,
    disks,
  ] = await Promise.all([
    readCpu(sources,),
    readMemoryAndSwap(sources,),
    readDisk({
      path: folder,
      resource: 'disk-worktree',
      sources,
    },),
    readDisk({
      path: home,
      resource: 'disk-data-dir',
      sources,
    },),
    readDiskBusy({
      folders: [
        {
          path: folder,
          resource: 'disk-busy-worktree',
        },
        {
          path: home,
          resource: 'disk-busy-data-dir',
        },
      ],
      sources,
    },),
  ],);
  /**
   The readings in the order the note names them.
   */
  const readings = [
    processor,
    ...memory,
    here,
    underHome,
    ...disks,
  ];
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
