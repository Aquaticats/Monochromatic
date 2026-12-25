/**
 Runs a command, counts what it did to the files under named folders and what it started,
 writes the counts to the log, and fails when they are more than the job needs.

 This is the disk work counterpart of `expectWithinTimesOfControl`:
 a fast drive hides disk work, so the work is counted and the bound comes from the input the test gave the program.
 For a comparison with a control, count the control with `countDiskWork` and allow what it did.

 Node-only and for tests, so the package entry does not export it;
 import it by its own subpath, `@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts`.

 @module
 */

import {
  diskWorkLines,
  type DiskWorkRequest,
  expectDiskWorkWithin,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core-expect/ts/disk-work.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { stat, } from 'node:fs/promises';
import { isAbsolute, } from 'node:path';

import {
  type CountedRun,
  type CountedRunRequest,
  countDiskWork,
} from './count-disk-work-of-a-run.ts';

/**
 Logger of the counts.
 */
const loggerForDiskWork = tagged({ tag: 'disk work', },);

/**
 Calls that read a small file whole: the one that delivers it and the one that learns it has ended.
 */
const PIECE_AND_END = 2;

/**
 Calls that list a small folder whole: the one that delivers its entries and the one that learns there are no more.
 */
const ENTRIES_AND_END = 2;

/**
 What to run and what its job needs.
 */
export type DiskWorkOfRunRequest = CountedRunRequest
  & Omit<DiskWorkRequest, 'work' | 'allowed'>
  & {
    /**
     The most the job needs done to each path the run touched, asked after the run.
     */
    readonly allowed: (path: string,) => WorkAllowed | Promise<WorkAllowed>;
  };

/**
 What a job needs that reads each file it needs once, whole: one open, one look, the reads of one piece and of the end,
 and no more bytes than the file holds; of a folder, one open, one look and one listing.
 The bound comes from what is on the drive after the run, so it follows the input the test wrote.
 A path that is not there, or that names no file, is allowed nothing.

 @param path - path the run worked on

 @returns the most that job does to it

 @example
 ```ts
 await expectDiskWorkOfRunWithin({ what, command, env, cwd, folders, mustOpen, allowed: readingEachFileOnce, });
 ```
 */
export async function readingEachFileOnce(path: string,): Promise<WorkAllowed> {
  if (!isAbsolute(path,))
    return {};
  try {
    /**
     What stands at the path.
     */
    const found = await stat(path,);
    return found.isDirectory()
      ? {
        opens: 1,
        stats: 1,
        listings: ENTRIES_AND_END,
      }
      : {
        opens: 1,
        stats: 1,
        reads: PIECE_AND_END,
        bytesRead: found.size,
      };
  }
  catch (error) {
    if (!(isNodeError(error,) && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))))
      throw error;
    loggerForDiskWork.debug(`nothing is at ${path}, so nothing is allowed for it: ${error.message}`,);
    return {};
  }
}

/**
 Whether a caught value is a file system error with a code.

 @param error - caught value

 @returns whether it has one

 @example
 ```ts
 isNodeError(error,);
 ```
 */
function isNodeError(error: unknown,): error is NodeJS.ErrnoException {
  return Error.isError(error,) && ('code' in error);
}

/**
 Counts one run and judges it against what its job needs.
 Every other property says what to run and which folders to count, as `countDiskWork` takes them.

 @param what - what is run, in words that begin the message of a failure

 @param allowed - most the job needs done to each path

 @param mustOpen - paths the job cannot be done without

 @param programs - programs the job has to start


 @returns the counts and both output streams, when nothing is over its bound

 @throws DiskWorkError naming everything over its bound

 @throws CannotCountDiskWorkError when the run cannot be counted

 @example
 ```ts
 await expectDiskWorkOfRunWithin({
   what: 'one check', command, env, cwd, folders: [home,], allowed, mustOpen: ruleFiles,
 });
 ```
 */
export async function expectDiskWorkOfRunWithin(
  {
    what,
    allowed,
    mustOpen,
    programs = [],
    ...run
  }: DiskWorkOfRunRequest,
): Promise<CountedRun> {
  /**
   What the run did.
   */
  const counted = await countDiskWork(run,);
  /**
   The counts, one path on a line.
   */
  const lines = diskWorkLines(counted,)
    .join('\n  ',);
  loggerForDiskWork.info(`${what}:\n  ${lines}`,);
  /**
   Every path the run touched.
   */
  const touched = [...counted.paths
    .keys(),];
  /**
   Each of them with the most the job needs done to it.
   */
  const perPath = await Promise.all(touched.map(async function limitOf(path: string,): Promise<[
    string,
    WorkAllowed,
  ]> {
    return [
      path,
      await allowed(path,),
    ];
  },),);
  /**
   The same, to be asked by path.
   */
  const limits = new Map(perPath,);
  expectDiskWorkWithin({
    what,
    work: counted,
    allowed: function allowedOf(path: string,): WorkAllowed {
      return limits.get(path,) ?? {};
    },
    mustOpen,
    programs,
  },);
  return counted;
}
