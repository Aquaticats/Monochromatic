/**
 Time for `check-in-on-pi-runs` to read a runs folder and the process table
 grows with what it reads, not with its square.

 The command finds the newest attempt of each run it describes by listing every
 entry of the runs folder, and it groups the processes of each run by walking
 the process table from the run's main process. Neither the number of run
 folders nor the number of processes is chosen by the command. Each timing
 compares one shape at two sizes in turns on this thread's processor time and
 checks the ratio of the two, never an absolute time. Work in proportion to
 what is read measures near 2 and work in proportion to its square near 4.

 @module
 */

import {
  mkdirSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectorySync,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectLinearTimeGrowth,
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  latestRunFolderOf,
  type ProcessUnderARun,
  processesUnder,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths.

 Five runs of this file on 2026-12-25 on a rented Google Cloud
 n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1) measured the newest run folder
 at 1.87 to 2.15 and the processes under one run at 2.28 to 2.71 after the
 process table's children were grouped once; before that mend the process
 walk measured 3.81 to 4.14, and the same five runs measured the newest
 folder at 1.94 to 2.05.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Disposable folder holding the runs folders of both sizes.
 */
using fixture = usingTempDirectorySync({ prefix: 'subagent-driver-growth-', },);

/**
 Name of the one run `check-in-on-pi-runs` describes in these timings.
 */
const RUN_NAME = 'copy-route';

/**
 Times one timing walks the process table.

 The measurement doubles its size until one timing takes a millisecond. One walk over 2,000 processes takes a tenth of
 that, so the table grew to 64,000 processes, which no longer fit into the processor's cache: on a GitHub machine that
 ran other tests beside it the same walk then measured 3.16 and 3.69 per doubling (run 52988567617), over the bound for a
 walk that takes each process once. Walking a small table often reaches the millisecond without growing it: seven runs on
 2026-12-31 measured 1.86 to 2.07, and a walk that searches the whole table for each parent 3.77 and 4.61.
 */
const WALKS_IN_ONE_TIMING = 40;

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of the two sizes
 */
function printMeasurement({
  shape,
  measurement,
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(measurement.base.size,)} best ${measurement.base.bestMs.toFixed(1,)} ms, size ${
      String(measurement.doubled.size,)
    } best ${measurement.doubled.bestMs.toFixed(1,)} ms, ratio ${measurement.ratio.toFixed(2,)}`,
  );
}

/**
 One chain of processes whose parent numbers form one line from the root.

 @param count - Processes in the table

 @returns The table, numbered from one, the first under root zero
 */
function processChain(count: number,): readonly ProcessUnderARun[] {
  return Array.from(
    { length: count, },
    function processAt(_unused, index,) {
      /**
       Process number, one more than the index.
       */
      const pid = index + 1;
      return {
        pid,
        parentPid: index,
        elapsedSeconds: 30,
        state: 'S',
        waitingIn: '-',
        command: `node worker ${String(pid,)}`,
      };
    },
  );
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: `finds the newest run folder in time that grows with the runs folder's entries`,
      fn: async () => {
        /**
         Runs folders already made, by size, so that making one lands on no
         timed call.
         */
        const made = new Map<number, Readonly<{
          folder: string;
          entries: number;
        }>>();
        /**
         Timings of the two sizes. Every entry of the runs folder is read once
         to find the highest attempt number; reading the entries again for each
         candidate entry would take the square of their number.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: function runsFolderOfSize(wanted: number,) {
            /**
             Folders of that size, made on the first round that asks.
             */
            const existing = made.get(wanted,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made runs folder for that size.
             */
            const folder = join(
              fixture.path,
              `runs-${String(wanted,)}`,
            );
            mkdirSync(
              folder,
              { recursive: true, },
            );
            for (let number = 1; number <= wanted; number += 1) {
              mkdirSync(join(
                folder,
                `${RUN_NAME}-${String(number,)}`,
              ),);
            }
            /**
             The folder and how many entries it holds.
             */
            const created = {
              folder,
              entries: wanted,
            };
            made.set(
              wanted,
              created,
            );
            return created;
          },
          run: async function newestRunFolder({
            folder,
            entries,
          }: Readonly<{
            folder: string;
            entries: number;
          }>,) {
            /**
             What the lookup answered.
             */
            const found = await latestRunFolderOf({
              runsFolder: folder,
              runName: RUN_NAME,
            },);
            expect(found,).toBe(join(
              folder,
              `${RUN_NAME}-${String(entries,)}`,
            ),);
          },
          size: 20_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'newest run folder',
          measurement,
        },);
      },
    },),
    it({
      name: 'collects a run\'s processes in time that grows with the process table',
      fn: async () => {
        /**
         Tables already made, by size, so that making one lands on no timed
         call.
         */
        const made = new Map<number, readonly ProcessUnderARun[]>();
        /**
         Timings of the two sizes. Every process is visited once from its
         parent; searching the whole table for each parent's children would
         take the square of their number.
         */
        const measurement = expectLinearTimeGrowth({
          grow: function tableOfSize(wanted: number,) {
            /**
             Table of that size, made on the first round that asks.
             */
            const existing = made.get(wanted,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made table for that size.
             */
            const table = processChain(wanted,);
            made.set(
              wanted,
              table,
            );
            return table;
          },
          run: (table,) => {
            for (let walk = 0; walk < WALKS_IN_ONE_TIMING; walk += 1) {
              expect(processesUnder({
                table,
                rootPid: 0,
              },),).toHaveLength(table.length,);
            }
          },
          size: 2_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'processes under one run',
          measurement,
        },);
      },
    },),
  ],
},);
