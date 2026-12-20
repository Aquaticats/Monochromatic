#!/usr/bin/env node
/**
 `rewrite-batch-lists-from-cpu-to-cpu-percent`: rewrites one batch list, named with `--batch-file`, or every batch list under a
 folder, named with `--runs-folder`, from the old field `cpu` to `cpuPercent`.

 Each changed file is replaced whole by a rename. One line is printed per file changed and one per file left with why.

 @module
 */

import {
  argv,
  stdout,
} from 'node:process';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  rewriteBatchListAt,
  rewriteBatchListsInFolder,
} from './rewriting-batch-lists-from-cpu-to-cpu-percent.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the help names.
 */
const COMMAND = 'rewrite-batch-lists-from-cpu-to-cpu-percent';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} (--batch-file=<file> | --runs-folder=<folder>)`;

/**
 The option that names one batch list.
 */
const BATCH_FILE_OPTION = '--batch-file=';

/**
 The option that names the folder of batch lists.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 A command line this command cannot use.
 */
class RewriteBatchListsOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RewriteBatchListsOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw rewriteBatchListsOptionsErrorOf('--batch-file is required.',);
 ```
 */
function rewriteBatchListsOptionsErrorOf(message: string,): Error {
  return new RewriteBatchListsOptionsError(message,);
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option or touches
// anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'batch-file': { type: 'string', },
    'runs-folder': { type: 'string', },
  },
  usage: USAGE,
  errorOf: rewriteBatchListsOptionsErrorOf,
},);

/**
 The one batch list the caller named, or empty text when it named none.
 */
const batchFile = optionIn({
  commandLine: words,
  option: BATCH_FILE_OPTION,
},);

/**
 The folder of batch lists the caller named, or empty text when it named none.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},);

/**
 Every option word the caller gave that this command does not read.
 */
const foreign = words.filter(function isForeign(word,) {
  return (!word.startsWith(BATCH_FILE_OPTION,)) && (!word.startsWith(RUNS_FOLDER_OPTION,));
},);

if (foreign.length > 0) {
  throw rewriteBatchListsOptionsErrorOf(`${COMMAND} reads --batch-file and --runs-folder and nothing else, and it was given ${foreign.join(' ',)}.\nUsage: ${USAGE}`);
}
if ((batchFile === '') === (runsFolder === '')) {
  throw rewriteBatchListsOptionsErrorOf(`name one batch list with --batch-file or one folder of them with --runs-folder.\nUsage: ${USAGE}`);
}

/**
 The lines about every file the command handled.
 */
const results = (batchFile !== '')
  ? [await rewriteBatchListAt({ file: batchFile, },),]
  : await rewriteBatchListsInFolder({ folder: runsFolder, },);

for (const result of results) {
  stdout.write(`${result.line}\n`,);
}
