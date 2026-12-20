#!/usr/bin/env node
/**
 `start-pi-runs-from-a-batch-list`: starts every entry of a batch list through the retrying start, one after another, so each waits
 for a slot that frees as the runs before it end. See `README.md` for the list's fields.

 Both of a start's streams are kept: a start that printed why it could not run on standard output and nothing else once left a
 batch's failures unexplained. An entry's line says the reason its start printed, and the whole of what it printed is appended to a
 file beside the runs that the line names.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  BatchListError,
  batchEntriesIn,
  startBatch,
} from './batch-list.ts';
import {
  keepFailedOutput,
  reportOnStandardError,
} from './kept-start-failure.ts';
import {
  BATCH_USAGE,
  parseBatchOptions,
} from './parse-batch-options.ts';
import {
  retryingStartEntry,
  startThroughTheRetryingStart,
} from './start-through-the-retrying-start.ts';
import { reportOnStandardOutput, } from './standard-output-of-a-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: BATCH_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 What this run of the command was asked for.
 */
const options = parseBatchOptions(argv.slice(2,),);


/**
 The retrying start this package ships beside this command.
 */
const retryingStart = await retryingStartEntry();

/**
 Reads the entries of a batch list, printing a refused list as its own sentence rather than as a stack through the built file.

 @param batchFile - the list's path

 @returns the entries the list holds
 */
async function entriesInBatchList({ batchFile, }: { readonly batchFile: string },): Promise<Awaited<ReturnType<typeof batchEntriesIn>>> {
  try {
    return batchEntriesIn({
      shown: await readFile(
        batchFile,
        'utf8',
      ),
      listFile: batchFile,
    },);
  }
  catch (error) {
    if (error instanceof BatchListError) {
      console.error(error.message,);
      process.exit(1,);
    }
    throw error;
  }
}

/**
 The list of runs to start.
 */
const entries = await entriesInBatchList({ batchFile: options.batchFile, },);

/**
 The line each entry ended with, and the entries that did not start.
 */
const {
  lines,
  failed,
} = await startBatch({
  entries,
  runsFolder: options.runsFolder,
  deadlineSeconds: options.deadlineSeconds,
  start: function startOne({ words, },) {
    return startThroughTheRetryingStart({
      entry: retryingStart,
      words,
      environment: env,
      report: reportOnStandardOutput,
    },);
  },
  wait,
  keepFailure: function keepFailure({
    name,
    output,
  },) {
    return keepFailedOutput({
      runsFolder: options.runsFolder,
      name,
      output,
      report: reportOnStandardError,
    },);
  },
},);

for (const line of lines) {
  process.stdout
    .write(`${line}\n`,);
}

// A batch that printed a failure and exited 0 told its caller nothing: a unit that ran it reads 0 as every entry started, and a
// coordinator reading that unit cannot tell this batch from one whose entries all started. The lines above say which entry
// failed and why, so the status only has to say that one did.
if (failed.length > 0) {
  process.stderr
    .write(`${String(failed.length,)} of ${String(entries.length,)} entries failed: ${failed.join(', ')}\n`,);
  process.exitCode = 1;
}
