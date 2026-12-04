#!/usr/bin/env node
/**
 `list-rented-machines-by-prefix-against-running-rounds`: counts the machines a listing of rented machines holds, by the
 two-letter prefix of each machine's name, and names each prefix that stands while no running round's prompt names it. See
 `README.md` for the options.

 A rented machine bills by the second until it is destroyed, so a session counts what stands. The listing is read from the
 program the caller names, through the package's own seam for running a program, so a test hands the command a stand-in and
 this file asks no provider anything; the rounds going are read from the service manager, and each round's prefix from the
 prompt its launcher handed it.

 It names no machine, no address, no identifier, no project and no key: a count, the two letters of a prefix and a round's own
 name are all it prints. A listing that failed is no count at all, so the command says so and exits nonzero rather than
 printing a count of nothing.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type RoundPrefixes,
  lineCountOf,
  prefixesOfRunningRounds,
  prefixesOfRoundsIn,
  roundsOfPrefix,
  standingIn,
  standingPrefixesNobodyNames,
} from './machines-standing-by-prefix.ts';
import { optionIn, } from './option-in.ts';
import { requiredText, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  type RunningPiUnit,
  startRunningPiUnits,
} from './running-pi-units.ts';
import { complaintOf, } from './the-complaint-of-a-failed-command.ts';
import {
  belongsToLineOf,
  failedListingLineOf,
  listingLineOf,
  promptsFailedLineOf,
  rentsNoMachineLineOf,
  roundsFailedLineOf,
  roundsLineOf,
  roundsNamingNoPrefixLineOf,
  runningPrefixesLineOf,
  standingPrefixesNobodyNamesLineOf,
} from './the-lines-a-machines-standing-count-prints.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the help names.
 */
const COMMAND = 'list-rented-machines-by-prefix-against-running-rounds';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} --mvm=<program> --backend=<backend> [--runs-folder=<folder>]`;

/**
 The option that names the program the listing is read from.
 */
const MVM_OPTION = '--mvm=';

/**
 The option that names the backend the listing is read from.
 */
const BACKEND_OPTION = '--backend=';

/**
 The option that names the folder the rounds' prompts live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 A command line this command cannot use.
 */
export class StandingMachinesOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'StandingMachinesOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw standingMachinesOptionsErrorOf('--mvm is required.',);
 ```
 */
function standingMachinesOptionsErrorOf(message: string,): Error {
  return new StandingMachinesOptionsError(message,);
}

/**
 What reading the rounds going ended with: the units that are running, or the words the read failed with.
 */
type RoundsGoing =
  | { readonly running: readonly RunningPiUnit[] }
    | { readonly problem: string };

/**
 What reading the rounds' prompts ended with: the prefixes they name, or the words the read failed with.
 */
type PromptsRead =
  | { readonly prefixes: RoundPrefixes }
    | { readonly problem: string };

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
 The program the listing is read from, which the caller names so that no program of this file reaches a backend by itself.
 */
const mvm = requiredText({
  value: optionIn({
    commandLine: words,
    option: MVM_OPTION,
  },),
  name: 'mvm',
  usage: USAGE,
  errorOf: standingMachinesOptionsErrorOf,
},);

/**
 The backend the listing is read from.
 */
const backend = requiredText({
  value: optionIn({
    commandLine: words,
    option: BACKEND_OPTION,
  },),
  name: 'backend',
  usage: USAGE,
  errorOf: standingMachinesOptionsErrorOf,
},);

/**
 The folder the rounds' prompts live in, which is the folder every command of this package reads its runs from.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 Reads the rounds going now, and answers the words a read that failed gave rather than no round.

 A manager that could not be asked says nothing about any round, so no prefix is read as claimed by a round that is running:
 the caller prints no count of rounds in that case.

 @returns the units that are running, or the words the read failed with

 @example
 ```ts
 const going = await roundsGoingNow();
 ```
 */
async function roundsGoingNow(): Promise<RoundsGoing> {
  try {
    return { running: await startRunningPiUnits({ run: runCommandWithChildProcess, },)(), };
  }
  catch (error) {
    return { problem: caughtValueText(error,), };
  }
}

/**
 Reads the prefixes the rounds' prompts name, and answers the words a read that failed gave rather than no prefix.

 @returns the prefixes the prompts name, or the words the read failed with

 @example
 ```ts
 const read = await promptsOfRounds();
 ```
 */
async function promptsOfRounds(): Promise<PromptsRead> {
  try {
    return { prefixes: await prefixesOfRoundsIn({ runsFolder, },), };
  }
  catch (error) {
    return { problem: caughtValueText(error,), };
  }
}

/**
 The listing the program printed, asked of the backend the caller named.
 */
const listing = await runCommandWithChildProcess({
  command: mvm,
  words: [
    '--backend',
    backend,
    'list',
  ],
},);

if (listing.status !== 0) {
  // A listing that ended nonzero is no count at all: printing how many rows it printed would tell a session that nothing bills
  // when the only place its machine appears is the listing nobody could read.
  process.stdout
    .write(`${failedListingLineOf({
      status: listing.status,
      complaint: complaintOf({ answered: listing, },),
    },)}\n`,);
  process.exitCode = 1;
}
else {
  /**
   The machines the listing holds, counted by their two-letter prefix.
   */
  const standing = standingIn({ shown: listing.stdout, },);
  process.stdout
    .write(`${listingLineOf({
      status: listing.status,
      standing,
      errorStreamLines: lineCountOf({ stream: listing.stderr, },),
    },)}\n`,);

  /**
   The rounds going now, or the words the read failed with.
   */
  const going = await roundsGoingNow();
  if ('problem' in going) {
    process.stdout
      .write(`${roundsFailedLineOf({ complaint: going.problem, },)}\n`,);
    process.exitCode = 1;
  }
  else {
    process.stdout
      .write(`${roundsLineOf({ rounds: going.running
        .length, },)}\n`,);

    /**
     The prefixes the rounds' prompts name, or the words the read failed with.
     */
    const read = await promptsOfRounds();
    if ('problem' in read) {
      process.stdout
        .write(`${promptsFailedLineOf({ complaint: read.problem, },)}\n`,);
      process.exitCode = 1;
    }
    else {
      /**
       The prefixes a round that is running now names, which no machine of them is left for a session to find.
       */
      const runningPrefixes = prefixesOfRunningRounds({
        byRound: read.prefixes
          .byRound,
        runningNames: going.running
          .map(function nameOf(unit,) {
            return unit.name;
          },),
      },);
      /**
       The prefixes that stand while no running round names them.
       */
      const nobodyNames = standingPrefixesNobodyNames({
        standing,
        runningPrefixes,
      },);
      process.stdout
        .write(`${runningPrefixesLineOf({ prefixes: runningPrefixes, },)}\n`,);
      process.stdout
        .write(`${standingPrefixesNobodyNamesLineOf({ prefixes: nobodyNames, },)}\n`,);
      for (const prefix of nobodyNames) {
        process.stdout
          .write(`${belongsToLineOf({
            prefix,
            rounds: roundsOfPrefix({
              byRound: read.prefixes
                .byRound,
              prefix,
            },),
          },)}\n`,);
      }
      process.stdout
        .write(`${roundsNamingNoPrefixLineOf({ rounds: read.prefixes
          .roundsNamingNone, },)}\n`,);
      for (const round of read.prefixes
        .roundsNamingNone) {
        process.stdout
          .write(`${rentsNoMachineLineOf({ round, },)}\n`,);
      }
    }
  }
}
