/**
 Time to compare a hook run's processes with their previous reading grows with
 the number of processes, not with its square.

 A watcher pass compares the process set of every hook run with the set it read
 one interval before, and the number of processes under a session is not chosen
 by the watcher. Each timing compares one set at two sizes in turns on this
 thread's processor time and checks the ratio of the two, never an absolute
 time. Work in proportion to the processes measures near 2 and work in
 proportion to their square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  type HookRunMember,
  movedSince,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths.

 Five runs of this file on 2026-12-25 on a rented Google Cloud
 n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1) measured 2.35 to 2.51 after
 the previous members were kept in a map keyed by process number and start
 time; the same shape measured 3.52 to 4.19 while each member searched the
 whole previous set.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 One reading of a run whose processes are numbered from one.

 @param count - Processes in the set

 @returns The members, with unchanged counters
 */
function membersOf(count: number,): readonly HookRunMember[] {
  return Array.from(
    { length: count, },
    function memberAt(_unused, index,) {
      return {
        pid: index + 1,
        startTicks: 918_273,
        program: 'node',
        bytes: 336_810,
        cpuTicks: 2,
      };
    },
  );
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param measurement - Timings of the two sizes
 */
function printMeasurement(measurement: TwoSizeMeasurement,): void {
  console.log(
    `hook run comparison: size ${String(measurement.base.size,)} best ${
      measurement.base.bestMs.toFixed(1,)
    } ms, size ${String(measurement.doubled.size,)} best ${
      measurement.doubled.bestMs.toFixed(1,)
    } ms, ratio ${measurement.ratio.toFixed(2,)}`,
  );
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'compares a hook run\'s processes in time that grows with their number',
      fn: async () => {
        /**
         Readings of both sizes, made once so that making a set lands on no
         timed call.
         */
        const made = new Map<number, Readonly<{
          previous: readonly HookRunMember[];
          current: readonly HookRunMember[];
        }>>();
        /**
         Timings of the two sizes. Every process of the previous reading is
         matched by its number and start time; searching the whole previous set
         for each process would take the square of their number.
         */
        const measurement = expectLinearTimeGrowth({
          grow: function readingsOfSize(wanted: number,) {
            /**
             Readings of that size, made on the first round that asks.
             */
            const existing = made.get(wanted,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made readings for that size.
             */
            const created = {
              previous: membersOf(wanted,),
              current: membersOf(wanted,),
            };
            made.set(
              wanted,
              created,
            );
            return created;
          },
          run: ({
            previous,
            current,
          },) => {
            expect(movedSince({
              previous,
              current,
            },),).toBe(false,);
          },
          size: 2_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement(measurement,);
      },
    },),
  ],
},);
