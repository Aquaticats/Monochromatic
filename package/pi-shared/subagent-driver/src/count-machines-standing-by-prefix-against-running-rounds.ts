#!/usr/bin/env node
/**
 `count-machines-standing-by-prefix-against-running-rounds`: counts the machines a listing of rented machines holds, by their
 two-letter prefix, and prints which prefix no running round names. See `README.md` for the options.

 This is the first cut this round commits, and it is kept only to show the five controls red: it counts the rows the listing
 program printed and reads the program's exit status as nothing, so a listing the provider refused would print a count of
 machines standing.

 @module
 */

import { argv, } from 'node:process';
import { optionIn, } from './option-in.ts';
import { requiredText, } from './required-option-values.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { startRunningPiUnits, } from './running-pi-units.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'count-machines-standing-by-prefix-against-running-rounds --mvm=<program> --backend=<backend> [--runs-folder=<folder>]';

/**
 The option that names the program the listing is read from.
 */
const MVM_OPTION = '--mvm=';

/**
 The option that names the provider backend the listing is read from.
 */
const BACKEND_OPTION = '--backend=';

/**
 A command line this command cannot use.
 */
export class StandingMachinesOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'StandingMachinesOptionsError';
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
 The program the listing is read from.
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
 The listing the program printed, and how it ended.
 */
const listing = await runCommandWithChildProcess({
  command: mvm,
  words: [
    '--backend',
    backend,
    'list',
  ],
},);

/**
 The rows the listing holds, each a machine when the program answered.
 */
const rows = listing.stdout
  .split('\n',)
  .filter(function isARow(line,) {
    return line.trim() !== '';
  },);

process.stdout
  .write(`listing exit ${String(listing.status,)}\n`,);
process.stdout
  .write(`machines standing: ${String(rows.length,)}\n`,);

/**
 The rounds that are running now.
 */
const units = await startRunningPiUnits({ run: runCommandWithChildProcess, },)();

process.stdout
  .write(`rounds running: ${String(units.length,)}\n`,);
