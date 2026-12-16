#!/usr/bin/env node
/**
 `hold-the-write-and-sync-probe`: holds the search's disk probe, taking one reading a minute of a 4 KiB write-and-sync on each of
 the two datasets with a no-sync arm beside it, and ends with status 3 when a dataset's sync takes over the bound twice in a row.
 `--print-the-start-line` prints the one command a session runs to hold it as its own unit instead.

 The loop itself is `a-reading-a-minute-of-a-four-kibibyte-write-and-sync.ts`, which is also where the page's own usage line is
 read from; this file is the command around it: it reads the words, asks the machine what each dataset's folder stands on, and
 turns a failure into one line and a status.

 @module
 */

import {
  argv,
  execPath,
  stderr,
  stdout,
} from 'node:process';
import {
  appendToFile,
  makeFolder,
  readTextFile,
  startLineOf,
  startTheReadingMinute,
  waitMilliseconds,
} from './a-reading-a-minute-of-a-four-kibibyte-write-and-sync.ts';
import { AReadingFailedError, } from './a-round-of-the-write-and-sync-probe.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';
import {
  parseTheReadingOptions,
  ReadingOptionsError,
  USAGE,
} from './the-options-a-reading-takes.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  DatasetUnreadableError,
  datasetsAsFoundAtRunTime,
  datasetsLineOf,
  datasetsOfTheReading,
} from './the-two-datasets-a-reading-is-taken-on.ts';
import { PiUnitsUnreadableError, } from './running-pi-units.ts';

/**
 The status a run that could not take its readings ends with, which is neither the fail rule's nor a hold that ran out.
 */
const CANNOT_READ_EXIT_STATUS = 1;

/**
 The status a command line this command cannot use ends with, which says nothing was measured.
 */
const BAD_OPTIONS_EXIT_STATUS = 2;

/**
 The clock, which the hold reads once a round.

 @returns the moment the reading is taken at

 @example
 ```ts
 const moment = theClock();
 ```
 */
function theClock(): Date {
  return new Date();
}

/**
 Prints one reading line as it is written, so a unit's journal holds the same readings as the file.

 @param line - the line one round wrote

 @example
 ```ts
 printTheReading('{"round":1}');
 ```
 */
function printTheReading(line: string,): void {
  stdout.write(`${line}\n`,);
}

/**
 What this run was asked for.
 */
const options = parseTheReadingOptions({ argv: argv.slice(2,), },);

/**
 The command's own file, which the start line names so a unit runs this same command.
 */
const commandPath = argv[1] ?? USAGE;

if (options.printTheStartLine) {
  stdout.write(`${startLineOf({
    options,
    commandPath,
    nodePath: execPath,
    now: new Date(),
  },)}\n`,);
}
else {
  try {
    /**
     The two datasets, as the machine answers for each folder at this moment.
     */
    const datasets = await datasetsAsFoundAtRunTime({
      datasets: datasetsOfTheReading({ homeFolder: options.homeFolder, },),
      run: runCommandWithChildProcess,
    },);
    stdout.write(`${datasetsLineOf(datasets,)}\n`,);
    stdout.write(`level ${options.level} is held from ${isoSecondsOf(new Date(),)}: `
      + `a reading every ${String(options.periodSeconds,)} s, `
      + `failing on a sync over ${String(options.boundMilliseconds,)} ms twice in a row\n`,);
    /**
     The status the hold ended with, which is the fail rule's own when it fired.
     */
    const status = await startTheReadingMinute({
      options,
      datasets,
      run: runCommandWithChildProcess,
      readText: readTextFile,
      appendText: appendToFile,
      makeFolder,
      wait: waitMilliseconds,
      now: theClock,
      print: printTheReading,
    },);
    if (status !== 0) {
      stderr.write(`the level failed: a dataset's sync took over ${String(options.boundMilliseconds,)} ms twice in a row\n`,);
    }
    process.exitCode = status;
  }
  catch (caught) {
    if (
      (caught instanceof ReadingOptionsError)
        || (caught instanceof DatasetUnreadableError)
        || (caught instanceof AReadingFailedError)
        || (caught instanceof PiUnitsUnreadableError)
    ) {
      stderr.write(`${caught.message}\n`,);
      process.exitCode = (caught instanceof ReadingOptionsError)
        ? BAD_OPTIONS_EXIT_STATUS
        : CANNOT_READ_EXIT_STATUS;
    }
    else {
      throw caught;
    }
  }
}
