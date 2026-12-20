#!/usr/bin/env node
/**
 `list-launchers-whose-unit-has-ended`: names every launcher that is still running although the unit it started has ended, or
 although the run that unit was started for has ended, with which of the two it outlived, the unit's state, how long the launcher has
 been up and the processes it started. With `--stop` it ends each of them, children first. See `README.md` for the options.

 A launcher that outlives its unit makes the pool gate answer `ALREADY RUNNING` for that run's name and holds that run's slot, and
 it waited on a waiter that never heard the unit end, so this is the line a coordinator acts on.

 A launcher whose run has ended is the same refusal from the other side: the run's summary is written and its unit is gone, and the
 launcher goes on holding the round's name. On 2026-12-08 a launcher of one round waited the run's own wall clock, thirty-one hours
 and twenty minutes of it, for a process a test of that round had left in its worktree, and this listing named nothing for the first
 hour, because a launcher younger than the age it asks for is read by its run's own record instead.

 It never ends a launcher whose unit's state could not be read, and never one whose unit reads as running.

 @module
 */

import {
  argv,
  env,
  stdout,
} from 'node:process';
import {
  LAUNCHER_ENTRY_NAMES,
  REPLACED_LAUNCHER_ENTRY_NAMES,
} from './going-runs.ts';
import {
  LAUNCHER_MINIMUM_AGE_SECONDS,
  NO_RUN_RECORD,
  childrenOf,
  launcherLineOf,
  launchersIn,
  launchersPastTheirUnits,
  stopLaunchers,
} from './launchers-whose-unit-has-ended.ts';
import { join, } from 'node:path';
import { stat, } from 'node:fs/promises';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NO_FINISHED_RUN_OF_THAT_NAME,
  SUMMARY_FILE_NAME,
  attemptsOfARun,
  isThere,
  newestFinishedRunOf,
} from './newest-finished-run-of-a-name.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { startProcessTable, } from './processes-under-a-pi-run.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  unitStateIsRunning,
  unitStateOf,
} from './wait-for-a-unit-to-end.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'list-launchers-whose-unit-has-ended [--launcher-entry=<basename>]... [--minimum-age-seconds=<n>] [--runs-folder=<folder>] [--stop]';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The option that names the basename a launcher is run as.
 */
const LAUNCHER_ENTRY_OPTION = '--launcher-entry=';

/**
 The option that names how long a launcher must have been running.
 */
const MINIMUM_AGE_OPTION = '--minimum-age-seconds=';

/**
 The option that names the folder the runs live in, whose newest finished run of a launcher's name is the record that its run ended.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The option that asks for each launcher it names to be ended.
 */
const STOP_OPTION = '--stop';

/**
 A command line the command cannot use.
 */
class LauncherListOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'LauncherListOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw launcherListOptionsErrorOf('--minimum-age-seconds must be above zero.',);
 ```
 */
function launcherListOptionsErrorOf(message: string,): Error {
  return new LauncherListOptionsError(message,);
}

/**
 Ends one process with the polite signal, which is the only place this command signals anything.

 @param pid - the process number

 @param signal - the signal's name

 @example
 ```ts
 signalProcess({ pid: 12, signal: STOP_SIGNAL, });
 ```
 */
function signalProcess({
  pid,
  signal,
}: {
  readonly pid: number;
  readonly signal: string;
},): void {
  process.kill(
    pid,
    signal,
  );
}

/**
 The words the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'launcher-entry': {
      type: 'string',
      multiple: true,
    },
    'minimum-age-seconds': { type: 'string', },
    'runs-folder': { type: 'string', },
    stop: { type: 'boolean', },
  },
  usage: USAGE,
  errorOf: launcherListOptionsErrorOf,
},);

/**
 The basenames the caller named a launcher by.
 */
const entriesGiven = words.filter(function namesAnEntry(word,) {
  return word.startsWith(LAUNCHER_ENTRY_OPTION,);
},)
  .map(function entryOf(word,) {
    return word.slice(LAUNCHER_ENTRY_OPTION.length,);
  },);

/**
 The basenames a launcher is run as: the caller's own, or this package's launcher and the scratch one it replaced.
 */
const launcherEntryNames = (entriesGiven.length === 0)
  ? [
    ...LAUNCHER_ENTRY_NAMES,
    ...REPLACED_LAUNCHER_ENTRY_NAMES,
  ]
  : entriesGiven;

/**
 The age a launcher must have reached, as it was written.
 */
const minimumAgeGiven = optionIn({
  commandLine: words,
  option: MINIMUM_AGE_OPTION,
},);

/**
 The folder the runs live in: the caller's own, or the folder every command of this package writes runs into.
 */
const runsFolderGiven = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},);
/**
 The folder the runs live in: the caller's own, or the folder every command of this package writes runs into.
 */
const runsFolder = (runsFolderGiven === '')
  ? join(
    env.HOME ?? '',
    ...DEFAULT_RUNS_FOLDER_IN_HOME,
  )
  : runsFolderGiven;

/**
 What this run of the command was asked for.
 */
const options = {
  launcherEntryNames,
  minimumAgeSeconds: (minimumAgeGiven === '')
    ? LAUNCHER_MINIMUM_AGE_SECONDS
    : requiredPositiveNumber({
      value: minimumAgeGiven,
      name: 'minimum-age-seconds',
      usage: USAGE,
      errorOf: launcherListOptionsErrorOf,
    },),
  stop: words.includes(STOP_OPTION,),
};

/**
 The process table, read once so every launcher is described at the same moment.
 */
const table = await startProcessTable({ run: runCommandWithChildProcess, },)();

/**
 The launchers that outlived their units.
 */
const past = await launchersPastTheirUnits({
  launchers: launchersIn({
    table,
    launcherEntryNames: options.launcherEntryNames,
  },),
  minimumAgeSeconds: options.minimumAgeSeconds,
  unitStateOf: async function stateOf(unitName,) {
    return await unitStateOf({
      run: runCommandWithChildProcess,
      unitName,
    },);
  },
  stateIsRunning: function isRunning(state,) {
    return unitStateIsRunning({ state, },);
  },
  childrenOfParent: function childrenOfLauncher(pid,) {
    return childrenOf({
      table,
      parentPid: pid,
    },);
  },
  // The run's own record, for a launcher too young for its own silence about its unit to be read as an end: the newest run folder of
  // that name that holds a summary, and how long ago that summary was written. A folder read that fails is no record, so a launcher
  // is named by its unit alone rather than on a guess.
  readSummaryOfTheNewestFinishedRun: async function summaryOfTheRun(launcher,) {
    /**
     Every attempt of this launcher's name the runs folder holds, newest first.
     */
    const attempts = await attemptsOfARun({
      runsFolder,
      runName: launcher.name,
    },);
    // A newer attempt than the one that holds a summary is a run that is going: its launcher is no launcher that outlived its run, and
    // ending it would take that run's launcher from under it. The record of an attempt that ended says nothing about an attempt that
    // started after it.
    /**
     The newest attempt's own summary, which a run that is going has not written yet.
     */
    /**
     The newest attempt of this name, which is the one a run that is going would have written.
     */
    const [newestAttempt,] = attempts;
    /**
     The newest attempt's own folder, which a runs folder that holds an attempt of this name always has.
     */
    const newestAttemptFolder = newestAttempt?.folder ?? '';
    /**
     The path that summary would be at.
     */
    const newestSummary = join(
      runsFolder,
      newestAttemptFolder,
      SUMMARY_FILE_NAME,
    );
    /**
     Whether that summary is there, which it is not while the attempt that would write it is going.
     */
    const newestAttemptEnded = await isThere(newestSummary,);
    if (!newestAttemptEnded) {
      return NO_RUN_RECORD;
    }
    /**
     The newest finished run of this launcher's name, as the runs folder names it.
     */
    const runFolder = await newestFinishedRunOf({
      runsFolder,
      runName: launcher.name,
    },);
    if (runFolder === NO_FINISHED_RUN_OF_THAT_NAME) {
      return NO_RUN_RECORD;
    }
    try {
      /**
       What the summary's own entry says about when the run ended.
       */
      const shown = await stat(join(
        runsFolder,
        runFolder,
        SUMMARY_FILE_NAME,
      ),);
      return {
        runFolder,
        summaryAgeSeconds: (Date.now() - shown.mtimeMs) / MILLISECONDS_PER_SECOND,
      };
    }
    catch (error) {
      // A summary removed between the folder's read and this one is no record of an end, and the launcher is named by its unit
      // alone; any other refusal is the operating system's and the caller reads it.
      if (errorCodeOf(error,) === MISSING_PATH_CODE) {
        return NO_RUN_RECORD;
      }
      throw error;
    }
  },
},);

/**
 The lines to print: one per launcher, then what could not be signalled.
 */
const printed: string[] = [];
if (past.length === 0) {
  /**
   How many entries were looked for, so a caller can tell no launcher from no entry.
   */
  const looked = String(
    options.launcherEntryNames
      .length,
  );
  printed.push(`no launcher outlived its unit or its run (${looked} entries looked for)`,);
}
else {
  printed.push(...past.map(function lineOf(launcher,) {
    return launcherLineOf(launcher,);
  },),);
}
if (options.stop && (past.length > 0)) {
  /**
   What could not be signalled, which the caller's status reports.
   */
  const failures = stopLaunchers({
    past,
    signal: signalProcess,
  },);
  printed.push(...failures,);
  if (failures.length > 0) {
    process.exitCode = 1;
  }
}
stdout.write(`${printed.join('\n',)}\n`,);
