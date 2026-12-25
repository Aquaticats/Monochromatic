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
} from '@monochromatic-dev/test-harness-core-expect/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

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
 What to run and what its job needs.
 */
export type DiskWorkOfRunRequest = CountedRunRequest & Omit<DiskWorkRequest, 'work'>;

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
  expectDiskWorkWithin({
    what,
    work: counted,
    allowed,
    mustOpen,
    programs,
  },);
  return counted;
}
