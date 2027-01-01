#!/usr/bin/env node
/**
 `how-many-cut-rounds-to-resume-this-pass`: how many of the cut rounds one pass of the loop that starts cut rounds again may
 start, printed as the number and then one line that says why, and, given a batch list, the list kept to that many of its
 longest-waiting rounds. See `README.md` for the options and for what each number rests on.

 It starts nothing, resumes nothing and touches no unit: it answers a question a pass puts to it, and the only file it writes is
 the batch list it was given. Its first line is the answer and its second is the reason, which is what a pass reads: the answer
 alone would leave a launcher's log line saying nothing a person can act on.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  BatchFileError,
  batchEntriesOf,
  batchKeptLineOf,
  cutRoundsLineOf,
  RESUME_STEP_ROUNDS,
  RESUME_WINDOW_SECONDS,
  roundsKeptInBatch,
  roundsToStartAgain,
  waitedSecondsOfRounds,
  writeBatchFileWhole,
} from './how-many-cut-rounds-may-start-again.ts';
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
  cutsInWindow,
  roundsRunningNow,
  summariesInWindow,
} from './whether-a-held-batch-may-start-this-pass.ts';

/**
 The command's own name, which its one lines and its help name.
 */
const COMMAND = 'how-many-cut-rounds-to-resume-this-pass';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} [--runs-folder=<folder>] [--window-seconds=<n>] [--ceiling-rounds=<n>] [--step=<n>] [--batch-file=<file>]`;

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the window the pool's cuts are counted over.
 */
const WINDOW_OPTION = '--window-seconds=';

/**
 The option that names the count of rounds running at which no round starts.
 */
const CEILING_OPTION = '--ceiling-rounds=';

/**
 The option that names the most cut rounds one pass starts.
 */
const STEP_OPTION = '--step=';

/**
 The option that names the batch list this pass keeps to the answer.
 */
const BATCH_FILE_OPTION = '--batch-file=';

/**
 A command line this command cannot use.
 */
class CutRoundsOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'CutRoundsOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw cutRoundsOptionsErrorOf('--step must be a number above zero; it was "x".',);
 ```
 */
function cutRoundsOptionsErrorOf(message: string,): Error {
  return new CutRoundsOptionsError(message,);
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
 What this run of the command was asked for.
 */
type CutRoundsOptions = {
  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The window the pool's cuts are counted over, in seconds.
   */
  readonly windowSeconds: number;

  /**
   The count of rounds running at which no round starts.
   */
  readonly ceilingRounds: number;

  /**
   The most cut rounds one pass starts, when the ceiling leaves room for them.
   */
  readonly step: number;

  /**
   The batch list this pass keeps to the answer, when the caller named one.
   */
  readonly batchFile?: string;
};

/**
 Reads what the command line asked for, and ends the command in one line when it names an option this command cannot read: a value
 it cannot read is the caller's own mistake, and the status says so rather than a stack printed out of a parser.

 @param commandLine - the words after the command's own name

 @returns what the command was asked for

 @example
 ```ts
 const options = optionsTheCallerNamed({ commandLine: ['--step=6',], },);
 ```
 */
function optionsTheCallerNamed({ commandLine, }: { readonly commandLine: readonly string[] },): CutRoundsOptions {
  try {
    parseCommandLine({
      commandLine,
      options: {
        'runs-folder': { type: 'string', },
        'window-seconds': { type: 'string', },
        'ceiling-rounds': { type: 'string', },
        step: { type: 'string', },
        'batch-file': { type: 'string', },
      },
      usage: USAGE,
      errorOf: cutRoundsOptionsErrorOf,
    },);
    /**
     The window the pool's cuts are counted over, as the caller wrote it.
     */
    const windowGiven = optionIn({
      commandLine,
      option: WINDOW_OPTION,
    },);
    /**
     The count of rounds running at which no round starts, as the caller wrote it.
     */
    const ceilingGiven = optionIn({
      commandLine,
      option: CEILING_OPTION,
    },);
    /**
     The most cut rounds one pass starts, as the caller wrote it.
     */
    const stepGiven = optionIn({
      commandLine,
      option: STEP_OPTION,
    },);
    /**
     The batch list's path, as the caller wrote it, and empty when the line does not carry the option.
     */
    const batchGiven = optionIn({
      commandLine,
      option: BATCH_FILE_OPTION,
    },);
    return {
      runsFolder: optionIn({
        commandLine,
        option: RUNS_FOLDER_OPTION,
      },) || join(
        homedir(),
        ...DEFAULT_RUNS_FOLDER_IN_HOME,
      ),
      windowSeconds: (windowGiven === '')
        ? RESUME_WINDOW_SECONDS
        : requiredPositiveNumber({
          value: windowGiven,
          name: 'window-seconds',
          usage: USAGE,
          errorOf: cutRoundsOptionsErrorOf,
        },),
      ceilingRounds: (ceilingGiven === '')
        ? CEILING_ROUNDS
        : requiredPositiveNumber({
          value: ceilingGiven,
          name: 'ceiling-rounds',
          usage: USAGE,
          errorOf: cutRoundsOptionsErrorOf,
        },),
      step: (stepGiven === '')
        ? RESUME_STEP_ROUNDS
        : requiredPositiveNumber({
          value: stepGiven,
          name: 'step',
          usage: USAGE,
          errorOf: cutRoundsOptionsErrorOf,
        },),
      ...(commandLine.some(function namesABatch(argument,) {
        return argument.startsWith(BATCH_FILE_OPTION,);
      },)
        ? {
          batchFile: requiredText({
            value: batchGiven,
            name: 'batch-file',
            usage: USAGE,
            errorOf: cutRoundsOptionsErrorOf,
          },),
        }
        : {}),
    };
  }
  catch (error) {
    if (!(error instanceof CutRoundsOptionsError)) {
      throw error;
    }
    console.error(error.message,);
    return process.exit(1,);
  }
}

/**
 What this run of the command was asked for.
 */
const options = optionsTheCallerNamed({ commandLine: argv.slice(2,), },);

/**
 Reads the text of a file, in one line naming it when it cannot be read.

 An operating system's answer for a file that is not there and for one that may not be read are told apart by the code it gives,
 and both are the same one line here: no round of a list nobody can read is kept.

 @param file - the file's path

 @returns the file's text

 @throws BatchFileError when the file cannot be read, with the file's path and the operating system's own words

 @example
 ```ts
 const shown = await textOfBatchFile({ file: '/runs/batch.json' },);
 ```
 */
async function textOfBatchFile({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readOrdinaryFile(file,);
  }
  catch (error) {
    throw new BatchFileError(`${file} could not be read (${caughtValueText(error,)}), so no round of it is kept.`,);
  }
}

/**
 Keeps the batch list this pass was given to the rounds it may start, and answers the line about what it holds now.

 Nothing of the file is written before the whole of it is read, so a list this command cannot read leaves the one it read before in
 place rather than half of a new one, and a pass that may start none leaves the list whole for the pass after it.

 @param file - the batch list's path

 @param mostRoundsToStart - how many cut rounds this pass may start again

 @returns the line about the list

 @example
 ```ts
 const line = await keptBatchLineOf({ file: '/runs/batch.json', mostRoundsToStart: 6 },);
 ```
 */
async function keptBatchLineOf({
  file,
  mostRoundsToStart,
}: {
  readonly file: string;
  readonly mostRoundsToStart: number;
},): Promise<string> {
  try {
    /**
     The list as it was written.
     */
    const entries = batchEntriesOf({
      shown: await textOfBatchFile({ file, },),
      file,
    },);
    /**
     The entries the list holds after this pass: the longest-waiting rounds the pass may start, or the whole list when it may start
     none.
     */
    const kept = roundsKeptInBatch({
      entries,
      answer: mostRoundsToStart,
      waitedSeconds: await waitedSecondsOfRounds({
        runsFolder: options.runsFolder,
        names: entries.map(function nameOf(entry,) {
          return entry.name;
        },),
      },),
    },);
    if (mostRoundsToStart > 0) {
      await writeBatchFileWhole({
        file,
        entries: kept,
      },);
    }
    return batchKeptLineOf({
      file,
      kept,
      ofRounds: entries.length,
      answer: mostRoundsToStart,
    },);
  }
  catch (error) {
    if (!(error instanceof BatchFileError)) {
      throw error;
    }
    console.error(error.message,);
    return process.exit(1,);
  }
}

/**
 The clock the window is read from.
 */
const nowSeconds = Date.now() / MILLISECONDS_PER_SECOND;

/**
 How many runs the pool cut inside the window, counted by the two texts the gate counts them by.
 */
const cuts = cutsInWindow({
  summaries: await summariesInWindow({
    runsFolder: options.runsFolder,
    nowSeconds,
    windowSeconds: options.windowSeconds,
  },),
  nowSeconds,
  windowSeconds: options.windowSeconds,
},);

/**
 How many rounds are running now, or what the service manager answered instead of a count.
 */
const rounds = await roundsRunningNow({ run: runCommandWithChildProcess, },);

// A manager that did not answer is no answer at all, and never no cut round: the counts this command prints are read out of what
// the manager listed, so its silence leaves nothing to answer with and the status says so.
if (!('running' in rounds)) {
  console.error(`the rounds running could not be read (${rounds.said}), so this pass is answered nothing rather than none`,);
  process.exit(1,);
}

/**
 How many cut rounds this pass may start again.
 */
const answer = roundsToStartAgain({
  cuts,
  rounds: rounds.running,
  ceiling: options.ceilingRounds,
  step: options.step,
},);

/**
 The line about the batch list this pass kept, when the caller named one.
 */
const batchLine = (options.batchFile === undefined)
  ? undefined
  : await keptBatchLineOf({
    file: options.batchFile,
    mostRoundsToStart: answer,
  },);

process.stdout
  .write(`${String(answer,)}\n`,);
process.stdout
  .write(`${cutRoundsLineOf({
    cuts,
    windowSeconds: options.windowSeconds,
    rounds: rounds.running,
    ceiling: options.ceilingRounds,
    step: options.step,
    answer,
  },)}\n`,);
if (batchLine !== undefined) {
  process.stdout
    .write(`${batchLine}\n`,);
}
