/**
 The measured times of the heavy Linux jobs: every check of them has one, and no job's checks add up to more than the
 longest leg a sharded check aims for.

 The heavy checks ran in one job until it took 38 to 61 minutes in ten runs of main while every other job was done after
 about 30, so they are split into jobs by hand, where the other long checks split themselves into shards from times like
 these. A check added to one of these jobs needs a measured time, and a job that outgrows the limit is split or a check of
 it is moved. A check that only got slower is noticed when somebody measures it again.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  CLOSURE_SHARD_TARGET_MILLISECONDS,
  HEAVY_LINUX_CHECK_MILLISECONDS,
  HEAVY_LINUX_JOBS,
  HEAVY_LINUX_SETUP_MILLISECONDS,
  RUST_LINT_SHARD_TARGET_MILLISECONDS,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The limit and the checks it covers

/**
 The longest a heavy Linux job's measured time may be: the longest leg any sharded check aims for, so none of these jobs
 is planned to outlast what the sharded checks are planned to take.
 */
const LONGEST_LEG_MILLISECONDS = Math.max(
  CLOSURE_SHARD_TARGET_MILLISECONDS,
  RUST_LINT_SHARD_TARGET_MILLISECONDS,
);

/**
 Every check of the catalogue that runs in one job.

 @param job - the job's id

 @returns the checks' ids

 @example
 ```ts
 checkIdsOfJob({ job: 'heavy-linux' });
 ```
 */
function checkIdsOfJob({ job, }: { readonly job: string; },): readonly string[] {
  return CHECK_CATALOGUE.filter(function isOfJob(check,): boolean {
    return check.job === job;
  },)
    .map(function idOf(check,): string {
      return check.id;
    },);
}

//endregion The limit and the checks it covers

await describe({
  name: 'the measured times of the heavy Linux jobs',
  children: [
    it({
      name: 'holds a time for every check of every heavy Linux job, and for no other check',
      fn: async () => {
        /**
         Every check of the heavy Linux jobs.
         */
        const needed = HEAVY_LINUX_JOBS.flatMap(function idsOfJob(job: string,): readonly string[] {
          return checkIdsOfJob({ job, },);
        },);
        expect(needed.length,).toBeGreaterThan(HEAVY_LINUX_JOBS.length,);
        expect(Object.keys(HEAVY_LINUX_CHECK_MILLISECONDS,)
          .toSorted(),).toStrictEqual([...needed,].toSorted(),);
      },
    },),
    ...HEAVY_LINUX_JOBS.map(function limitOfJob(job: string,) {
      return it({
        name: `keeps the job ${job} within the longest leg a sharded check aims for`,
        fn: async () => {
          /**
           What the job's setup and checks take, one after another.
           */
          const milliseconds = checkIdsOfJob({ job, },)
            .reduce(
              function addCheck(
                total: number,
                id: string,
              ): number {
                return total + (HEAVY_LINUX_CHECK_MILLISECONDS[id] ?? Number.POSITIVE_INFINITY);
              },
              HEAVY_LINUX_SETUP_MILLISECONDS,
            );
          expect(milliseconds,).toBeLessThanOrEqual(LONGEST_LEG_MILLISECONDS,);
        },
      },);
    },),
  ],
},);
