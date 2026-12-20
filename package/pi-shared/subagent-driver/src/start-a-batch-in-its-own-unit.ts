#!/usr/bin/env node
/**
 `start-a-batch-in-its-own-unit`: starts a batch list through `start-pi-runs-from-a-batch-list` in a systemd user unit of its own,
 so the batch, its retries and every launcher it starts outlive the process that asked for them. See `README.md` for the options.

 The unit is named `launch-<the list's name>`, never `pi-*`: the slot count reads every `pi-*` unit as a run. Its output goes to a
 file beside the list, and nowhere else: a unit has no terminal.

 @module
 */

import {
  argv,
  env,
  stdout,
} from 'node:process';
import {
  BATCH_DEFAULT_DEADLINE_SECONDS,
} from './batch-list.ts';
import { bringTheDriversBuiltFilesUpToDate, } from './bringing-the-drivers-built-files-up-to-date.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  batchOutputFileOf,
  batchUnitCommandOf,
  batchUnitNameOf,
  startedLineOf,
} from './batch-run-as-a-unit.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { POOL_LIMITS_VARIABLE, } from './pool-limits.ts';
import {
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { sessionPathOfAStart, } from './the-session-path-of-a-start.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'start-a-batch-in-its-own-unit --batch-file=<file> [--deadline-seconds=<n>] [--output-file=<file>]';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option or
// touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the only place
// it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The option that names the batch list.
 */
const BATCH_FILE_OPTION = '--batch-file=';

/**
 The option that names how long the batch keeps asking for a slot.
 */
const DEADLINE_OPTION = '--deadline-seconds=';

/**
 The option that names where the unit writes its output.
 */
const OUTPUT_FILE_OPTION = '--output-file=';

/**
 A command line the command cannot use.
 */
class BatchUnitOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BatchUnitOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw batchUnitOptionsErrorOf('--batch-file is required.',);
 ```
 */
function batchUnitOptionsErrorOf(message: string,): Error {
  return new BatchUnitOptionsError(message,);
}

/**
 The words the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'batch-file': { type: 'string', },
    'deadline-seconds': { type: 'string', },
    'output-file': { type: 'string', },
  },
  usage: USAGE,
  errorOf: batchUnitOptionsErrorOf,
},);

/**
 The batch list the unit starts runs from.
 */
const batchFile = requiredText({
  value: optionIn({
    commandLine: words,
    option: BATCH_FILE_OPTION,
  },),
  name: 'batch-file',
  usage: USAGE,
  errorOf: batchUnitOptionsErrorOf,
},);

/**
 The deadline, as the caller wrote it.
 */
const deadlineGiven = optionIn({
  commandLine: words,
  option: DEADLINE_OPTION,
},);

/**
 The output file, as the caller wrote it.
 */
const outputGiven = optionIn({
  commandLine: words,
  option: OUTPUT_FILE_OPTION,
},);

/**
 The unit's name, which every line about it names.
 */
const unit = batchUnitNameOf({ batchFile, },);

/**
 The checkout this command was run in, whose driver the batch's rounds run: a launcher started outside a checkout cannot read where a
 run's worktree belongs.
 */
const checkoutFolder = await checkoutFolderOf({ from: process.cwd(), },);

// The driver's own built files are what the batch's rounds run, and a merge rebuilds nothing
// (`./bringing-the-drivers-built-files-up-to-date.ts`). The build is asked before the unit is started, so a change that merged since the
// last batch is what this one runs, and the claim it takes is held until this start has returned, so no rebuild lands while the launcher
// of that build is starting.
/**
 The driver's built files, brought up to the checkout's commit and held until this start has returned.
 */
await using driverBuild = await bringTheDriversBuiltFilesUpToDate({
  checkoutFolder,
  run: runCommandWithChildProcess,
},);
for (const line of driverBuild.lines) {
  stdout.write(`${line}\n`,);
}

// A build that answered its failure, or one that stopped, starts nothing here: the line it answered with names why and what mends it,
// and the batch list is left exactly as it was for the start after this one.
if (driverBuild.stop === undefined) {
  /**
   The command that starts the batch's unit.
   */
  const command = batchUnitCommandOf({
    batchFile,
    deadlineSeconds: (deadlineGiven === '')
      ? BATCH_DEFAULT_DEADLINE_SECONDS
      : requiredPositiveNumber({
        value: deadlineGiven,
        name: 'deadline-seconds',
        usage: USAGE,
        errorOf: batchUnitOptionsErrorOf,
      },),
    outputFile: (outputGiven === '') ? batchOutputFileOf({ batchFile, },) : outputGiven,
    pathOfSession: await sessionPathOfAStart({
      run: runCommandWithChildProcess,
      checkoutFolder,
    },),
    home: env.HOME ?? '',
    // The unit inherits nothing, and the gate it starts counts the pools: a pool this command reopened, or closed, is only that for
    // the batch when the unit is given the same setting.
    ...((env[POOL_LIMITS_VARIABLE] === undefined) ? {} : { poolLimits: env[POOL_LIMITS_VARIABLE] }),
    node: process.execPath,
    batchEntry: await siblingCommandEntry({
      folder: import.meta.dirname,
      command: 'start-pi-runs-from-a-batch-list',
    },),
    checkoutFolder,
  },);

  /**
   What systemd-run answered.
   */
  const started = await runCommandWithChildProcess({
    command: command.command,
    words: command.words,
  },);

  stdout.write(`${startedLineOf({
    unit,
    outputFile: optionIn({
      commandLine: command.words,
      option: '--property=StandardOutput=append:',
    },),
    status: started.status,
    problem: started.problem
      ?? started.stderr
        .trim(),
  },)}\n`,);
  process.exitCode = (started.status === 0) ? 0 : 1;
}
else {
  // A build that ran and failed, or one that stopped, starts nothing: the line the build answered with names why and what mends it, and
  // the batch list is left exactly as it was for the start after this one.
  stdout.write(`${driverBuild.stop}\n`,);
  process.exitCode = 1;
}
