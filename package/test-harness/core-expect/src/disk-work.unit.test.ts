/**
 The verdict on counted disk work: what is over its bound, what was never seen, and what could not fail.

 Every count here is a number the case chooses, so nothing is read from a drive.

 @module
 */

import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  type DiskWork,
  DiskWorkError,
  DiskWorkInputError,
  diskWorkLines,
  expectDiskWorkWithin,
  type WorkAllowed,
  type WorkOnAPath,
} from '@monochromatic-dev/test-harness-core-expect';

/**
 A path the job reads.
 */
const RULES = '/home/a/rules';

/**
 A path the job has no business with.
 */
const STRAY = '/home/a/stray';

/**
 Size the job's file has.
 */
const SIZE = 40;

/**
 No work at all, to build counts from.
 */
const NOTHING: WorkOnAPath = {
  opens: 0,
  failedOpens: 0,
  stats: 0,
  reads: 0,
  bytesRead: 0,
  listings: 0,
  maps: 0,
  writes: 0,
  syncs: 0,
  changes: 0,
};

/**
 One read of the file, whole.
 */
const ONE_READ: WorkOnAPath = {
  ...NOTHING,
  opens: 1,
  reads: 2,
  bytesRead: SIZE,
};

/**
 What the job needs done to each path: one whole read of its file, and nothing to any other.

 @param path - path asked about

 @returns the most allowed

 @example
 ```ts
 allowed(RULES,);
 ```
 */
function allowed(path: string,): WorkAllowed {
  return path === RULES ? ONE_READ : {};
}

/**
 A run that did the given work.

 @param paths - path and what was done to it

 @param programs - programs it started

 @returns the run

 @example
 ```ts
 runOf({ paths: [[RULES, ONE_READ,],], });
 ```
 */
function runOf(
  {
    paths,
    programs = [],
  }: {
    readonly paths: readonly (readonly [
      string,
      WorkOnAPath,
    ])[];
    readonly programs?: readonly string[];
  },
): DiskWork {
  return {
    paths: new Map(paths,),
    programs,
  };
}

/**
 The excesses a run is failed for.

 @param work - the run

 @param programs - programs the job has to start

 @returns each excess, none when the run passes

 @example
 ```ts
 excessesOf({ work, });
 ```
 */
function excessesOf(
  {
    work,
    programs = [],
  }: {
    readonly work: DiskWork;
    readonly programs?: readonly string[];
  },
): readonly string[] {
  try {
    expectDiskWorkWithin({
      what: 'the job',
      work,
      allowed,
      mustOpen: [RULES,],
      programs,
    },);
  }
  catch (error) {
    if (error instanceof DiskWorkError)
      return error.excesses;
    throw error;
  }
  return [];
}

await describe({
  name: expectDiskWorkWithin.name,
  children: [
    it({
      name: 'passes a run that did what its job needs',
      fn: async () => {
        verify(excessesOf({ work: runOf({ paths: [[
          RULES,
          ONE_READ,
        ],], },), },),)
          .toEqual([],);
      },
    },),
    it({
      name: 'fails a second read of a file, naming each kind that is over its bound',
      fn: async () => {
        verify(excessesOf({
          work: runOf({ paths: [[
            RULES,
            {
              ...ONE_READ,
              opens: 2,
              bytesRead: SIZE * 2,
            },
          ],], },),
        },),)
          .toEqual([
            `${RULES}: opens 2, at most 1 needed`,
            `${RULES}: bytesRead ${String(SIZE * 2,)}, at most ${String(SIZE,)} needed`,
          ],);
      },
    },),
    it({
      name: 'fails any work on a path the job needs nothing from',
      fn: async () => {
        verify(excessesOf({
          work: runOf({
            paths: [
              [
                RULES,
                ONE_READ,
              ],
              [
                STRAY,
                {
                  ...NOTHING,
                  stats: 1,
                  syncs: 1,
                },
              ],
            ],
          },),
        },),)
          .toEqual([
            `${STRAY}: stats 1, at most 0 needed`,
            `${STRAY}: syncs 1, at most 0 needed`,
          ],);
      },
    },),
    it({
      name: 'fails one started program more than the job needs, counting them one for one',
      fn: async () => {
        verify(excessesOf({
          work: runOf({
            paths: [[
              RULES,
              ONE_READ,
            ],],
            programs: [
              '/usr/bin/true',
              '/usr/bin/true',
            ],
          },),
          programs: ['/usr/bin/true',],
        },),)
          .toEqual(['started /usr/bin/true, which the job does not need',],);
      },
    },),
    it({
      name: 'fails when a program the job has to start never started',
      fn: async () => {
        verify(excessesOf({
          work: runOf({ paths: [[
            RULES,
            ONE_READ,
          ],], },),
          programs: ['/usr/bin/true',],
        },),)
          .toEqual(['never started /usr/bin/true, so the job was not done or the count did not see it',],);
      },
    },),
    it({
      name: 'fails a count that shows no open of a file the job cannot do without',
      fn: async () => {
        verify(excessesOf({ work: runOf({ paths: [], },), },),)
          .toEqual([`${RULES}: never opened, so the job was not done or the count did not see it`,],);
      },
    },),
    it({
      name: 'refuses a judgement that names no file the job has to open, since an empty count would pass it',
      fn: async () => {
        verify(() => {
          expectDiskWorkWithin({
            what: 'the job',
            work: runOf({ paths: [], },),
            allowed,
            mustOpen: [],
          },);
        },)
          .toThrow(DiskWorkInputError,);
      },
    },),
  ],
},);

await describe({
  name: diskWorkLines.name,
  children: [
    it({
      name: 'lists each path in order with what happened to it, then the programs',
      fn: async () => {
        const work = runOf({
          paths: [
            [
              STRAY,
              {
                ...NOTHING,
                failedOpens: 1,
              },
            ],
            [
              RULES,
              ONE_READ,
            ],
          ],
        },);
        verify(diskWorkLines(work,),)
          .toEqual([
            `${RULES}: opens 1, reads 2, bytesRead ${String(SIZE,)}`,
            `${STRAY}: failedOpens 1`,
            'programs started: none',
          ],);
      },
    },),
    it({
      name: 'names the programs a run started',
      fn: async () => {
        const work = runOf({
          paths: [],
          programs: [
            '/usr/bin/true',
            '/usr/bin/false',
          ],
        },);
        verify(diskWorkLines(work,),)
          .toEqual(['programs started: /usr/bin/true, /usr/bin/false',],);
      },
    },),
  ],
},);
