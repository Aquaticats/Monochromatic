/**
 A disk no machine uses yet is told apart from one a run left: the run that made
 it still holds its lock on this computer. Runs against the built package with a
 lock folder of its own; no provider command is run.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  acquireRunCommitLock,
  isDiskOfALivingRun,
  RUN_COMMIT_HOST_LABEL,
  RUN_COMMIT_RUN_LABEL,
} from '../../../dist/final/node/index.mjs';

import { createSandbox, } from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';

/**
 Run whose disk the cases read.
 */
const RUN_NAME = 'wt-living-run';

/**
 Mark of this data folder in the cases.
 */
const HOST_MARK = 'mark-of-this-folder';

/**
 A boot disk nothing uses yet, as a run creates it before its machine.

 @param hostMark - mark of the data folder that made it

 @returns the disk as a listing gives it
 */
function unusedDisk(hostMark: string,): Parameters<typeof isDiskOfALivingRun>[0]['disk'] {
  return {
    labels: {
      mvm: 'true',
      [RUN_COMMIT_HOST_LABEL]: hostMark,
      [RUN_COMMIT_RUN_LABEL]: RUN_NAME,
    },
    name: `mvm-${RUN_NAME}`,
    region: 'us-central1',
    status: 'READY',
    type: 'pd-balanced',
    usedBy: [],
    zone: 'us-central1-a',
  };
}

await describe({
  name: 'a disk no machine uses yet',
  children: [
    it({
      name: 'belongs to a living run while that run holds its lock, and to none once the lock is gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder of this case alone.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
        );
        {
          await using _lock = await acquireRunCommitLock({
            lockDirectory,
            name: RUN_NAME,
          },);
          expect(await isDiskOfALivingRun({
            disk: unusedDisk(HOST_MARK,),
            hostMark: HOST_MARK,
            lockDirectory,
          },),).toBe(true,);
        }
        expect(await isDiskOfALivingRun({
          disk: unusedDisk(HOST_MARK,),
          hostMark: HOST_MARK,
          lockDirectory,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'of another computer is never one of a living run here, even under the same run name',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Lock folder of this case alone.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
        );
        await using _lock = await acquireRunCommitLock({
          lockDirectory,
          name: RUN_NAME,
        },);
        expect(await isDiskOfALivingRun({
          disk: unusedDisk('mark-of-another-folder',),
          hostMark: HOST_MARK,
          lockDirectory,
        },),).toBe(false,);
      },
    },),
  ],
},);
