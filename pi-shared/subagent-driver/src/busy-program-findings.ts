/**
 The lines one look finds for programs under a single Pi run that have kept more processors busy than the bars allow.

 @module
 */

import {
  NO_BUSY_PROGRAM,
  busyProgramLineOf,
} from './busy-program-line.ts';
import type { BusyProcessBars, } from './busy-process-constants.ts';
import { programsUnderARun, } from './programs-under-a-pi-run.ts';
import type { ProcessUnderARun, } from './processes-under-a-pi-run.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';

/**
 The busy-program lines and the keys they answer.
 */
export type BusyProgramFindings = {
  /**
   The lines to act on.
   */
  readonly lines: readonly string[];

  /**
   The keys those lines answer.
   */
  readonly keys: readonly string[];
};

/**
 The masking a command line goes through when the caller names none.

 @param text - the command line

 @returns the text unchanged

 @example
 ```ts
 const same = noMasking('node a.ts',);
 ```
 */
function noMasking(text: string,): string {
  return text;
}

/**
 Reads the busy-program lines of one run.

 @param unit - the run going now

 @param runsFolder - folder the driver writes one run folder per run into

 @param processTable - the process table read once for every run

 @param processFolder - the folder holding the machine's process records, `/proc` here

 @param busyBars - the processor bars a program must pass

 @param maskText - the masking a printed command line goes through

 @param where - the folder text a line about this run ends with

 @param isDueFor - whether a finding is past the recheck interval

 @returns the lines and the keys they answer

 @example
 ```ts
 const found = await busyFindingsOfUnit({ unit, runsFolder: '/runs', processTable, busyBars, maskText: text => text, where: '/runs/a-1', isDueFor, });
 ```
 */
export async function busyFindingsOfUnit({
  unit,
  runsFolder,
  processTable,
  processFolder,
  busyBars,
  maskText,
  where,
  isDueFor,
}: {
  readonly unit: RunningPiUnit;
  readonly runsFolder: string;
  readonly processTable: readonly ProcessUnderARun[];
  readonly processFolder?: string;
  readonly busyBars: BusyProcessBars;
  readonly maskText?: (text: string) => string;
  readonly where: string;
  readonly isDueFor: (key: string) => boolean;
},): Promise<BusyProgramFindings> {
  /**
   Every program under the run, with its average processors.
   */
  const programs = await programsUnderARun({
    unit,
    table: processTable,
    runsFolder,
    ...(processFolder === undefined ? {} : { processFolder, }),
  },);
  /**
   The masking a command line goes through.
   */
  const masking = maskText ?? noMasking;
  /**
   The lines of programs past the bars and due.
   */
  const lines: string[] = [];
  /**
   The keys of those lines.
   */
  const keys: string[] = [];
  for (const program of programs) {
    /**
     The key this program is reported under.
     */
    const key = `busy:${unit.unitName}:${String(program.pid,)}`;
    if (!isDueFor(key,)) {
      continue;
    }
    /**
     The line this program answers with.
     */
    const line = busyProgramLineOf({
      unit,
      program,
      bars: busyBars,
      maskText: masking,
      where,
    },);
    if (line !== NO_BUSY_PROGRAM) {
      lines.push(line,);
      keys.push(key,);
    }
  }
  return {
    lines,
    keys,
  };
}
