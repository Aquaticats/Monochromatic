/**
 What every Pi run going now holds open past the limit: the lines each run's own driver wrote into its run folder, read without a
 watch and without asking a run anything.

 Every runs folder here is one this test writes and throws away, and every unit is one it hands over, so no test needs a manager.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  OVERDUE_CALL_FILE_NAME,
  type RunningPiUnit,
  overdueCallLinesIn,
  overdueCallReportOf,
  overdueCallsOfRunningRuns,
  sayWhatEveryRunGoingNowHoldsOpen,
  standInRunsFolder,
} from '../dist/final/node/index.mjs';

/**
 The line a run's own driver writes when a call passes the limit, as the naming writes it.
 */
const NAMED_LINE = 'STUCK? bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; started 4 min into the run';

/**
 Reads one running unit.

 @param name - the run's name

 @returns the unit a reader is handed

 @example
 ```ts
 const unit = unitOf('alpha',);
 ```
 */
function unitOf(name: string,): RunningPiUnit {
  return {
    name,
    unitName: `pi-${name}.service`,
    elapsedMilliseconds: 10_000,
    mainPid: 4_242,
  };
}

await describe({
  name: overdueCallsOfRunningRuns.name,
  children: [
    it({
      name: 'names the call a run\'s own driver wrote, under the unit a reader acts on',
      fn: async () => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        await writeFile(
          join(
            runs.entryPathOf('alpha-1',),
            OVERDUE_CALL_FILE_NAME,
          ),
          `${NAMED_LINE}\n`,
        );
        /**
         What every run going now holds open.
         */
        const named = await overdueCallsOfRunningRuns({
          runsFolder: runs.path,
          units: [unitOf('alpha',),],
        },);
        expect(named,).toHaveLength(1,);
        expect(named[0]?.unitName,).toBe('pi-alpha.service',);
        expect(named[0]?.lines,).toEqual([NAMED_LINE,],);
      },
    },),
    it({
      name: 'names nothing for a run whose calls are all inside the limit',
      fn: async () => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        expect(await overdueCallsOfRunningRuns({
          runsFolder: runs.path,
          units: [unitOf('alpha',),],
        },),).toEqual([],);
      },
    },),
    it({
      name: 'names only the run that wrote a line, when two are going',
      fn: async () => {
        await using runs = await standInRunsFolder({
          runs: [
            { name: 'alpha-1', },
            { name: 'beta-1', },
          ],
        },);
        await writeFile(
          join(
            runs.entryPathOf('beta-1',),
            OVERDUE_CALL_FILE_NAME,
          ),
          `${NAMED_LINE}\n`,
        );
        /**
         What every run going now holds open.
         */
        const named = await overdueCallsOfRunningRuns({
          runsFolder: runs.path,
          units: [unitOf('alpha',), unitOf('beta',),],
        },);
        expect(named,).toHaveLength(1,);
        expect(named[0]?.unitName,).toBe('pi-beta.service',);
      },
    },),
    it({
      name: 'names nothing for a run whose folder is not there yet',
      fn: async () => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        expect(await overdueCallsOfRunningRuns({
          runsFolder: runs.path,
          units: [unitOf('gamma',),],
        },),).toEqual([],);
      },
    },),
    it({
      name: 'names nothing, and fails on nothing, when the runs folder is not there at all',
      fn: async () => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        expect(await overdueCallsOfRunningRuns({
          runsFolder: join(
            runs.path,
            'no-such-folder',
          ),
          units: [unitOf('alpha',),],
        },),).toEqual([],);
      },
    },),
    it({
      name: 'reads whole lines only, since the driver appends to the file while the run goes',
      fn: async () => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        await writeFile(
          join(
            runs.entryPathOf('alpha-1',),
            OVERDUE_CALL_FILE_NAME,
          ),
          `${NAMED_LINE}\nSTUCK? edit open 30 mi`,
        );
        /**
         The run folder's own path, read once so the call below is no invocation inside another.
         */
        const runFolder = runs.entryPathOf('alpha-1',);
        expect(await overdueCallLinesIn(runFolder,),).toEqual([NAMED_LINE,],);
      },
    },),
    it({
      name: 'prints each finding under the unit a reader acts on, and nothing for a run inside its limit',
      fn: async () => {
        expect(overdueCallReportOf([
          {
            unitName: 'pi-alpha.service',
            lines: [NAMED_LINE, 'STUCK? edit open 31 min, and 99.9% of 24,728 finished calls ended within 19 min; started 5 min into the run',],
          },
          {
            unitName: 'pi-beta.service',
            lines: [],
          },
        ],),).toEqual([
          `pi-alpha.service: ${NAMED_LINE}`,
          `pi-alpha.service: STUCK? edit open 31 min, and 99.9% of 24,728 finished calls ended within 19 min; started 5 min into the run`,
        ],);
      },
    },),
    it({
      name: 'prints what a start meets on its standard error, under the unit the finding belongs to',
      fn: async ctx => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        await writeFile(
          join(
            runs.entryPathOf('alpha-1',),
            OVERDUE_CALL_FILE_NAME,
          ),
          `${NAMED_LINE}\n`,
        );
        /**
         The lines the start printed, which are one per finding and nothing else.
         */
        const printed = ctx.sinon.stub(console, 'error',);
        await sayWhatEveryRunGoingNowHoldsOpen({
          runsFolder: runs.path,
          runName: 'this-run',
          run: async function aUnitListing() {
            return {
              status: 0,
              // The block `systemctl show` prints for one running unit of this run's name, as a real listing does.
              stdout: `Id=pi-alpha.service\nActiveState=active\nActiveEnterTimestampMonotonic=1000\nMainPID=4242\n\n`,
              stderr: '',
            };
          },
        },);
        expect(printed.calledOnceWithExactly(`pi-alpha.service: ${NAMED_LINE}`,),).toBe(true,);
      },
    },),
    it({
      name: 'says what it could not read, under the name of the run being started, rather than failing that start',
      fn: async ctx => {
        await using runs = await standInRunsFolder({ runs: [{ name: 'alpha-1', },], },);
        /**
         The lines the start printed, which are the only lines it prints about a read that failed.
         */
        const printed = ctx.sinon.stub(console, 'error',);
        await sayWhatEveryRunGoingNowHoldsOpen({
          runsFolder: runs.path,
          runName: 'this-run',
          run: async function noManager() {
            return {
              status: 1,
              stdout: '',
              stderr: 'Failed to connect to bus: No such file or directory',
            };
          },
        },);
        expect(printed.callCount,).toBe(1,);
        expect(String(printed.getCall(0)?.args[0],),).toContain('this-run: this start could not read the runs going now',);
      },
    },),
  ],
},);
