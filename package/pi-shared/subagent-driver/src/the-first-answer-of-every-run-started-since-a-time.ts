#!/usr/bin/env node
/**
 `the-first-answer-of-every-run-started-since-a-time`: prints how long each Pi run started since a time took to give its first
 answer, marks the ones past the bound the search's criterion gives, and names the runs that gave none. See `README.md` for the
 options.

 Nothing here ends or signals a run, and nothing here reads a run's `summary.json` for what it says: it reads the feeds under the
 runs folder, and the summary's being there is how it tells a run that ended from one still going.

 The runs are printed oldest first by the creation time of their feeds, and two runs whose feeds were made in the same millisecond
 are printed by their names, so the order of a reading is decided by this command and never by the order the file system lists.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import {
  FIRST_ANSWER_BOUND_MILLISECONDS,
  firstAnswersOfRunsStartedSince,
} from './first-answers-of-runs-started-since.ts';
import { optionIn, } from './option-in.ts';
import {
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { timeIn, } from './runs-that-ended-since.ts';
import {
  firstAnswerLineOf,
  firstAnswersSummaryLineOf,
  leftOutLineOf,
  leftOutNameLinesOf,
  otherHalfLineOf,
} from './the-lines-the-first-answers-print.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE = 'the-first-answer-of-every-run-started-since-a-time --since=<ISO time> [--runs-folder=<folder>] '
  + '[--bound-milliseconds=<number>] [--print-every-left-out-name]';

/**
 The option that names the time to read from.
 */
const SINCE_OPTION = '--since=';

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the bound the criterion gives, for a caller whose search was judged by another.
 */
const BOUND_OPTION = '--bound-milliseconds=';

/**
 The word that asks for every name the reading left out, one to a line, where the count alone is what the command prints.
 */
const PRINT_LEFT_OUT_NAMES_OPTION = '--print-every-left-out-name';

/**
 A command line this command cannot use.
 */
export class FirstAnswersOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'FirstAnswersOptionsError';
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is
// mise's own flag, so this is the only place it can land.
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

/**
 The time the caller asked for.
 */
const asked = timeIn({
  written: requiredText({
    value: optionIn({
      commandLine: words,
      option: SINCE_OPTION,
    },),
    name: 'since',
    usage: USAGE,
    errorOf: function firstAnswersOptionsErrorOf(message,) {
      return new FirstAnswersOptionsError(message,);
    },
  },),
},);

if (asked.since === undefined) {
  throw new FirstAnswersOptionsError(
    `--since names no time a reader can follow, such as 2026-11-12T10:00:00-05:00.\nUsage: ${USAGE}`,
  );
}

/**
 The folder the runs live in.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 The bound a first answer is judged by, which the caller may pass for a search judged by another.
 */
const boundWritten = optionIn({
  commandLine: words,
  option: BOUND_OPTION,
},);

/**
 The bound, as the criterion gives it unless the caller names another.
 */
const boundMilliseconds = (boundWritten === '')
  ? FIRST_ANSWER_BOUND_MILLISECONDS
  : requiredPositiveNumber({
    value: boundWritten,
    name: 'bound-milliseconds',
    usage: USAGE,
    errorOf: function firstAnswersOptionsErrorOf(message,) {
      return new FirstAnswersOptionsError(message,);
    },
  },);

/**
 Every run started since then, and the names in the runs folder that are not runs.
 */
const read = await firstAnswersOfRunsStartedSince({
  runsFolder,
  since: asked.since,
  now: Date.now,
},);

for (const run of read.runs) {
  process.stdout
    .write(`${firstAnswerLineOf({
      run,
      boundMilliseconds,
    },)}\n`,);
}
/**
 Whether the caller asked for every name the reading left out, one to a line.
 */
const printLeftOutNames = words.includes(PRINT_LEFT_OUT_NAMES_OPTION,);

/**
 Every left-out name, one to a line, which is empty when the caller did not ask for them.
 */
const leftOutNames = printLeftOutNames ? leftOutNameLinesOf({ leftOut: read.leftOut, },) : '';
if (leftOutNames !== '') {
  process.stdout
    .write(`${leftOutNames}\n`,);
}
/**
 The lines counting what the reading left out, one per reason, which are empty when it left out nothing.
 */
const leftOut = leftOutLineOf({ leftOut: read.leftOut, },);
if (leftOut !== '') {
  process.stdout
    .write(`${leftOut}\n`,);
}
process.stdout
  .write(`${firstAnswersSummaryLineOf({
    read,
    since: asked.since,
    boundMilliseconds,
  },)}\n`,);
process.stdout
  .write(`${otherHalfLineOf()}\n`,);
