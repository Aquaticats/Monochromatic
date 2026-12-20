#!/usr/bin/env node
/**
 `say-whether-a-held-batch-may-start-this-pass`: prints `yes` or `no`, then one line that says why, to the question a pass of the
 starter of held batches puts to the writer pools. See `README.md` for the options.

 It starts nothing and moves nothing. Its first line is the answer and its second is the reason, which is what a pass reads: the
 answer alone would leave a held batch's log line saying nothing a person can act on.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { errorCodeOf, } from './error-code-of.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  CEILING_ROUNDS,
  CUT_LINE_AGE_SECONDS,
  CUT_WINDOW_SECONDS,
  cutsInWindow,
  mayStartThisPass,
  resumeLoopIsActive,
  roundsRunningNow,
  summariesInWindow,
  waitingRoundsOf,
  whyLineOf,
} from './whether-a-held-batch-may-start-this-pass.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'say-whether-a-held-batch-may-start-this-pass --resume-log=<file> --resume-unit=<unit> [--runs-folder=<folder>] [--window-seconds=<n>] [--line-age-seconds=<n>] [--ceiling-rounds=<n>]';

/**
 The option that names the resume loop's log.
 */
const RESUME_LOG_OPTION = '--resume-log=';

/**
 The option that names the resume loop's unit.
 */
const RESUME_UNIT_OPTION = '--resume-unit=';

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the window the pool's cuts are counted over.
 */
const WINDOW_OPTION = '--window-seconds=';

/**
 The option that names how old the resume loop's line may be and still speak for its last pass.
 */
const LINE_AGE_OPTION = '--line-age-seconds=';

/**
 The option that names the count of rounds running at which no held batch may start.
 */
const CEILING_OPTION = '--ceiling-rounds=';

/**
 A command line this command cannot use.
 */
class HeldBatchGateOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'HeldBatchGateOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw heldBatchGateOptionsErrorOf('--resume-log is required.',);
 ```
 */
function heldBatchGateOptionsErrorOf(message: string,): Error {
  return new HeldBatchGateOptionsError(message,);
}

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
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'resume-log': { type: 'string', },
    'resume-unit': { type: 'string', },
    'runs-folder': { type: 'string', },
    'window-seconds': { type: 'string', },
    'line-age-seconds': { type: 'string', },
    'ceiling-rounds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: heldBatchGateOptionsErrorOf,
},);

/**
 The resume loop's log.
 */
const resumeLog = requiredText({
  value: optionIn({
    commandLine: words,
    option: RESUME_LOG_OPTION,
  },),
  name: 'resume-log',
  usage: USAGE,
  errorOf: heldBatchGateOptionsErrorOf,
},);

/**
 The resume loop's unit.
 */
const resumeUnit = requiredText({
  value: optionIn({
    commandLine: words,
    option: RESUME_UNIT_OPTION,
  },),
  name: 'resume-unit',
  usage: USAGE,
  errorOf: heldBatchGateOptionsErrorOf,
},);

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
 The window the pool's cuts are counted over, as the caller wrote it.
 */
const windowGiven = optionIn({
  commandLine: words,
  option: WINDOW_OPTION,
},);

/**
 How old the resume loop's line may be, as the caller wrote it.
 */
const lineAgeGiven = optionIn({
  commandLine: words,
  option: LINE_AGE_OPTION,
},);

/**
 The count of rounds running at which no held batch may start, as the caller wrote it.
 */
const ceilingGiven = optionIn({
  commandLine: words,
  option: CEILING_OPTION,
},);

/**
 Reads the resume loop's log, and answers empty text for a log that is not there: a log the loop has not written yet is silence,
 which is what the gate reads it as.

 @param file - the log's path

 @returns the log's lines, or empty text when it is not there

 @example
 ```ts
 const log = await resumeLogTextOf({ file: '/logs/resume.log' },);
 ```
 */
async function resumeLogTextOf({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readOrdinaryFile(file,);
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return '';
    }
    throw error;
  }
}

/**
 The clock this pass reads the window and the line's age from.
 */
const nowSeconds = Date.now() / MILLISECONDS_PER_SECOND;

/**
 The window the pool's cuts are counted over.
 */
const windowSeconds = (windowGiven === '')
  ? CUT_WINDOW_SECONDS
  : requiredPositiveNumber({
    value: windowGiven,
    name: 'window-seconds',
    usage: USAGE,
    errorOf: heldBatchGateOptionsErrorOf,
  },);

/**
 How old the resume loop's line may be and still speak for its last pass.
 */
const lineAgeSeconds = (lineAgeGiven === '')
  ? CUT_LINE_AGE_SECONDS
  : requiredPositiveNumber({
    value: lineAgeGiven,
    name: 'line-age-seconds',
    usage: USAGE,
    errorOf: heldBatchGateOptionsErrorOf,
  },);

/**
 The count of rounds running at which no held batch may start.
 */
const ceilingRounds = (ceilingGiven === '')
  ? CEILING_ROUNDS
  : requiredPositiveNumber({
    value: ceilingGiven,
    name: 'ceiling-rounds',
    usage: USAGE,
    errorOf: heldBatchGateOptionsErrorOf,
  },);

/**
 How many runs the pool cut inside the window.
 */
const cuts = cutsInWindow({
  summaries: await summariesInWindow({
    runsFolder,
    nowSeconds,
    windowSeconds,
  },),
  nowSeconds,
  windowSeconds,
},);

/**
 What the resume loop's last pass said about a cut round.
 */
const resumeLoop = waitingRoundsOf({
  lines: (await resumeLogTextOf({ file: resumeLog, },)).split('\n',),
  nowSeconds,
  lineAgeSeconds,
},);

/**
 Whether the resume loop's unit is active.
 */
const resumeLoopActive = await resumeLoopIsActive({
  run: runCommandWithChildProcess,
  resumeUnit,
},);

/**
 How many rounds are running now, or what the service manager answered instead of a count.
 */
const rounds = await roundsRunningNow({ run: runCommandWithChildProcess, },);

process.stdout
  .write(`${mayStartThisPass({
    cuts,
    waiting: resumeLoop.waiting,
    rounds,
    ceiling: ceilingRounds,
    resumeLoopActive,
  },)
    ? 'yes'
    : 'no'}\n`,);
process.stdout
  .write(`${whyLineOf({
    cuts,
    windowSeconds,
    said: resumeLoop.said,
    rounds,
    ceiling: ceilingRounds,
    resumeLoopActive,
  },)}\n`,);
