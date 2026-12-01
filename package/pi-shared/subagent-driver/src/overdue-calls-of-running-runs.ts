/**
 The calls a Pi run holds open past the limit the finished runs give, as the run's own driver wrote them into its run folder.

 The driver of a run names its own call while the run is stuck, so a reader needs no watch to be running for that run: a start of
 any run prints what every run going now holds open, `check-in-on-pi-runs` prints the lines of a run it describes, and a reader of
 a run folder meets them by the file's own name.

 Nothing here ends, signals or steers a run: it reads the runs folder the driver wrote into.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { OVERDUE_CALL_FILE_NAME, } from './naming-a-call-open-past-what-finished-calls-take.ts';
import {
  type RunCommand,
  runCommandWithChildProcess,
} from './run-command.ts';
import { latestRunFolderOf, } from './run-folder-of-a-unit.ts';
import {
  type RunningPiUnit,
  startRunningPiUnits,
} from './running-pi-units.ts';
import { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

/**
 The code the operating system gave a missing path.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What one running run holds open past the limit.
 */
export type OverdueCallsOfARun = {
  /**
   The unit's name as systemd prints it, which is what a reader acts on.
   */
  readonly unitName: string;

  /**
   One line per call that passed the limit, in the words the watch names a stuck call with.
   */
  readonly lines: readonly string[];
};

/**
 Reads the lines a run's own driver wrote, or nothing for a run holding no call past the limit.

 The file is appended to by the driver while the run goes, so its last line may be one the writer has not finished, which is no
 line yet and is left out.

 @param runFolder - the run's folder

 @returns the lines, in the order they were written

 @throws the error a read gave, other than a run folder that holds no such file

 @example
 ```ts
 const lines = await overdueCallLinesIn('/runs/a-1',);
 ```
 */
export async function overdueCallLinesIn(runFolder: string,): Promise<readonly string[]> {
  try {
    /**
     The file as it was read.
     */
    const shown = await readFile(
      join(
        runFolder,
        OVERDUE_CALL_FILE_NAME,
      ),
      { encoding: 'utf8', },
    );
    return wholeLinesOf({ shown, },)
      .filter(function isALine(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // A run that named no call, which is every run inside its limit, has no file to read.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the folder one running run writes into, or nothing when its runs folder holds no folder of that name yet.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param unit - the run going now

 @returns the folder, or nothing when no folder of that run's name is there

 @example
 ```ts
 const { folder } = await runFolderOfAUnit({ runsFolder: '/runs', unit, },);
 ```
 */
async function runFolderOfAUnit({
  runsFolder,
  unit,
}: {
  readonly runsFolder: string;
  readonly unit: RunningPiUnit;
},): Promise<{ readonly folder?: string }> {
  try {
    /**
     The highest-numbered attempt of that run's name.
     */
    const folder = await latestRunFolderOf({
      runsFolder,
      runName: unit.name,
    },);
    return ((typeof folder) === 'symbol') ? {} : { folder, };
  }
  catch (error) {
    // A runs folder that is not there holds no run folder, which is what a machine that has started no run yet looks like.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {};
    }
    throw error;
  }
}

/**
 Reads what every Pi run going now holds open past the limit.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param units - the Pi runs going now, as systemd lists them

 @returns one record per run that named a call, in the order the units came, and nothing for a run inside its limit

 @throws the error a read gave, other than a missing runs folder or run folder

 @example
 ```ts
 const named = await overdueCallsOfRunningRuns({ runsFolder: '/runs', units, },);
 ```
 */
export async function overdueCallsOfRunningRuns({
  runsFolder,
  units,
}: {
  readonly runsFolder: string;
  readonly units: readonly RunningPiUnit[];
},): Promise<readonly OverdueCallsOfARun[]> {
  /**
   What each run going now holds open.
   */
  const perUnit = await Promise.all(units.map(async function callsOfAUnit(unit: RunningPiUnit,): Promise<OverdueCallsOfARun> {
    /**
     The folder that run writes into, when the runs folder holds one.
     */
    const { folder, } = await runFolderOfAUnit({
      runsFolder,
      unit,
    },);
    return {
      unitName: unit.unitName,
      lines: (folder === undefined) ? [] : await overdueCallLinesIn(folder,),
    };
  },));
  return perUnit.filter(function namedACall({ lines, },) {
    return lines.length > 0;
  },);
}

/**
 Says what every Pi run going now holds open, one line per finding, each starting with the unit a reader acts on.

 This is the shape a start of a run prints, so a session that starts any run is told about a run that has not come back without
 having asked about it.

 @param named - what every run going now holds open

 @returns the lines to print, in the order the runs came

 @example
 ```ts
 const lines = overdueCallReportOf(named,);
 ```
 */
export function overdueCallReportOf(named: readonly OverdueCallsOfARun[],): readonly string[] {
  return named.flatMap(function linesOfARun({
    unitName,
    lines,
  }: OverdueCallsOfARun,) {
    return lines.map(function underItsUnit(line: string,) {
      return `${unitName}: ${line}`;
    },);
  },);
}

/**
 Says what every Pi run going now holds open past the limit, on this command's standard error, and says what it could not read.

 A start of a run calls this before its first refusal: naming another run is no part of the start that was asked for, so a read
 that fails is one line of its own and the start goes on. It prints to the standard error because a launcher's standard output is
 what its caller reads as the launcher's own answer.

 Nothing here ends, signals or steers a run.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param runName - the name of the run being started, which a read that failed names

 @param run - how a command is run, which a test replaces to hand over a unit listing of its own

 @example
 ```ts
 await sayWhatEveryRunGoingNowHoldsOpen({ runsFolder: '/runs', runName: 'copy-route', },);
 ```
 */
export async function sayWhatEveryRunGoingNowHoldsOpen({
  runsFolder,
  runName,
  run = runCommandWithChildProcess,
}: {
  readonly runsFolder: string;
  readonly runName: string;
  readonly run?: RunCommand;
},): Promise<void> {
  try {
    /**
     The Pi runs going now, as systemd lists them.
     */
    const units = await startRunningPiUnits({ run, },)();
    for (const line of overdueCallReportOf(await overdueCallsOfRunningRuns({
      runsFolder,
      units,
    },))) {
      console.error(line,);
    }
  }
  catch (error) {
    console.error(`${runName}: this start could not read the runs going now, so it names no call held past a limit: ${String(error,)}`,);
  }
}
