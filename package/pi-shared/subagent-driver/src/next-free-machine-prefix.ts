#!/usr/bin/env node
/**
 `next-free-machine-prefix`: prints the next prefix a wrapper round's machines may carry, then one line naming what was read. See
 `README.md` for the options.

 The prefix stands alone on the first line, so the session's own script reads it with `head --lines=1`; the second line is what says
 the command went to the runs folder and to `origin/main`'s tree, and how much each one kept out of the walk. A place that could not
 be read is one line naming what was read and what could not be, and a nonzero status: a tree nobody read is never "no label of that
 prefix", and a runs folder nobody read is never "no prompt names it".

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  cwd,
  stderr,
  stdout,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { optionIn, } from './option-in.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  prefixesInTheRunsFolder,
  prefixesInTheTreeOfMain,
} from './the-reads-of-a-machine-prefix.ts';
import {
  answerLineOf,
  firstFreePrefix,
  isAPrefix,
  isASeries,
  PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
} from './the-next-free-machine-prefix.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'next-free-machine-prefix [--series=<letters>] [--runs-folder=<folder>] [--checkout-folder=<folder>] [--also-used=<prefix>]...';

/**
 The option that names the first letters of the walk, in the order to walk them.
 */
const SERIES_OPTION = '--series=';

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout git is asked in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 The option a caller repeats to name a prefix that stands although no prompt and no label of the tree names it, which is how a
 machine whose prompt is gone is kept out of the walk.
 */
const ALSO_USED_OPTION = '--also-used=';

/**
 The line ending a message is cut at, so a stop reaches a log as one line.
 */
const NEWLINE = '\n';

/**
 A command line this command cannot use, and a series with no free prefix in it.
 */
export class MachinePrefixOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'MachinePrefixOptionsError';
}

/**
 Builds the error this command answers a refused command line with, naming this command's usage.

 @param reason - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw machinePrefixOptionsErrorOf('--series must be one or more letters a to z.',);
 ```
 */
function machinePrefixOptionsErrorOf(reason: string,): Error {
  return new MachinePrefixOptionsError(`${reason}\nUsage: ${USAGE}`,);
}

/**
 Says one stop as a single line, so a reader of a log sees one failure and where it was.

 @param caught - what was thrown

 @returns the line to write, without its line ending

 @example
 ```ts
 const line = stopLineOf(new Error('git grep ended 128'),);
 ```
 */
function stopLineOf(caught: unknown,): string {
  /**
   What was thrown, as its own message when it has one.
   */
  const said = caughtValueText(caught,);
  return said.replaceAll(
    NEWLINE,
    ' ',
  );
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
 Reads the series the caller named, or the series the session's own helper walks.

 @param given - the words the command was given

 @returns the first letters this walk runs, in order

 @throws MachinePrefixOptionsError when the series named is no series

 @example
 ```ts
 const series = seriesOf(['--series=qa',],);
 ```
 */
function seriesOf(given: readonly string[],): string {
  /**
   The series the caller wrote.
   */
  const named = optionIn({
    commandLine: given,
    option: SERIES_OPTION,
  },);
  if (named === '') {
    return PREFIX_FIRST_LETTERS_IN_HABIT_ORDER;
  }
  if (!isASeries(named,)) {
    throw machinePrefixOptionsErrorOf(
      `--series must be one or more letters a to z, in the order to walk them; it was "${named}".`,
    );
  }
  return named;
}

/**
 Reads every prefix the caller named as standing.

 @param given - the words the command was given

 @returns every prefix the caller named, each once

 @throws MachinePrefixOptionsError when a value is no prefix

 @example
 ```ts
 const standing = alsoUsedOf(['--also-used=uq', '--also-used=uy',],);
 ```
 */
function alsoUsedOf(given: readonly string[],): ReadonlySet<string> {
  /**
   Every prefix the caller named.
   */
  const standing = new Set<string>();
  for (const word of given) {
    if (!word.startsWith(ALSO_USED_OPTION,)) {
      continue;
    }
    /**
     What the caller wrote after the option.
     */
    const prefix = word.slice(ALSO_USED_OPTION.length,);
    if (!isAPrefix(prefix,)) {
      throw machinePrefixOptionsErrorOf(
        `--also-used must be one prefix of two letters a to z, which a caller repeats for each machine that stands; it was "${prefix}".`,
      );
    }
    standing.add(prefix,);
  }
  return standing;
}

/**
 Reads the folder git is asked in: the one the caller named, or the checkout this command was started under.

 @param given - the words the command was given

 @returns the checkout folder

 @throws MachinePrefixOptionsError when the folder named is not an absolute path

 @throws CheckoutNotFoundError when no folder from the one started in up to the filesystem root is a checkout

 @example
 ```ts
 const checkoutFolder = await checkoutFolderOfTheCommand(['--checkout-folder=/repo',],);
 ```
 */
async function checkoutFolderOfTheCommand(given: readonly string[],): Promise<string> {
  /**
   The folder the caller named.
   */
  const named = optionIn({
    commandLine: given,
    option: CHECKOUT_FOLDER_OPTION,
  },);
  if (named === '') {
    // A task of this package runs in the package folder, so the folder the command was started in is not the checkout: the
    // checkout is the folder above it that holds `.git`, which is the seam every command of this package reads it through.
    return await checkoutFolderOf({ from: cwd(), },);
  }
  if (!named.startsWith('/',)) {
    throw machinePrefixOptionsErrorOf(`--checkout-folder must be an absolute path; it was "${named}".`,);
  }
  return named;
}

/**
 Walks the series to the first prefix no place names, reading every place first.

 @param given - the words the command was given

 @returns the prefix, and the line that follows it

 @throws MachinePrefixOptionsError when the command line is one this command cannot use, or every prefix stands

 @throws MachinePrefixUnreadableError when a place could not be read

 @example
 ```ts
 const answered = await answerOf(['--series=qa',],);
 ```
 */
async function answerOf(given: readonly string[],): Promise<{
  readonly prefix: string;
  readonly line: string;
}> {
  /**
   The first letters this walk runs, in order.
   */
  const series = seriesOf(given,);
  /**
   Every prefix the caller named as standing.
   */
  const alsoUsed = alsoUsedOf(given,);
  /**
   The folder the runs live in.
   */
  const runsFolder = optionIn({
    commandLine: given,
    option: RUNS_FOLDER_OPTION,
  },) || join(
    homedir(),
    ...DEFAULT_RUNS_FOLDER_IN_HOME,
  );
  /**
   The checkout git is asked in.
   */
  const checkoutFolder = await checkoutFolderOfTheCommand(given,);
  /**
   What the prompts of the runs folder named.
   */
  const prompts = await prefixesInTheRunsFolder(runsFolder,);
  /**
   What the labels of the tree hold.
   */
  const tree = await prefixesInTheTreeOfMain({
    run: runCommandWithChildProcess,
    checkoutFolder,
  },);
  /**
   Every prefix a place names, which the walk never hands out.
   */
  const used = new Set<string>([
    ...prompts.prefixes,
    ...tree.prefixes,
    ...alsoUsed,
  ]);
  /**
   The walk's answer.
   */
  const walk = firstFreePrefix({
    series,
    used,
  },);
  if (walk.prefix === undefined) {
    throw machinePrefixOptionsErrorOf(
      `every prefix of the series ${series} is named by a prompt under ${runsFolder}, by a label of main's tree or by the caller, and this command hands out none of them. Name another series with --series.`,
    );
  }
  /**
   Every prefix a label of main's tree holds.
   */
  const treePrefixes = tree.prefixes;
  /**
   How many of them there are, which the line that follows the prefix names.
   */
  const labels = treePrefixes.size;
  return {
    prefix: walk.prefix,
    line: answerLineOf({
      prompts: prompts.prompts,
      skipped: walk.skipped,
      labels,
    },),
  };
}

try {
  /**
   What this run of the command answers.
   */
  const answered = await answerOf(words,);
  stdout.write(`${answered.prefix}\n${answered.line}\n`,);
}
catch (caught) {
  stderr.write(`${stopLineOf(caught,)}\n`,);
  process.exitCode = 1;
}
