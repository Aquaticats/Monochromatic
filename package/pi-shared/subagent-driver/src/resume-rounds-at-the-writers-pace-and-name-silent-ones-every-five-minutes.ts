#!/usr/bin/env node
/**
 `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes`: the loop the session's unit runs every five minutes,
 as a command of this package instead of a script under `~/temp/agent`.

 One pass, until its own bound: fetch `origin` once, ask `resume-every-round-a-provider-error-ended` which rounds a provider error
 ended, ask `how-many-cut-rounds-to-resume-this-pass` how many of them this pass may start and let it cut the batch list to that
 many, start that list through `start-batches-in-turn-and-say-which-rounds-did-not-start`, and name each running round whose feed
 has been silent for more than forty-five minutes in the file the caller named.

 Every command it starts is named by an option, so a test stands a program in for each, and nothing a command prints is filtered:
 a launcher's own `FAILED TO START:` line and its `rounds not yet started` line reach the log, and a launcher that could not be
 started at all gets one line of this command's own naming the batch and what the launcher met. The session's own script kept only
 three kinds of line, so on 2026-12-02 the `No such file or directory` of a launcher the day-old cleaner had removed reached no
 log, and eleven batches were reported started and started nothing (`gh issue view 6893`).

 It names no round whose branch conflicts with `main` and starts none of them: the session's answer of 2026-12-07 keeps that
 helper absent until a rule for it is recorded, so a round whose newest run ended idle is not this command's to start.

 It starts no round of its own making, stops nothing and merges nothing.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  LAUNCHER_SECONDS,
  millisecondsBeforeTheNextPass,
} from './a-pass-of-held-batches.ts';
import type { PassSettings, } from './the-commands-a-pass-of-the-resume-loop-starts.ts';
import { onePassOfTheResumeLoop, } from './the-rounds-a-pass-of-the-resume-loop-starts.ts';
import {
  PASS_SECONDS,
  RUN_DEADLINE_SECONDS,
} from './a-pass-of-the-resume-loop.ts';
import {
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

//region Constants

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --resume=<command> --pace=<command> --launcher=<command> --silent-rounds-file=<file> [--runs-folder=<folder>] [--checkout-folder=<folder>] [--ceiling-rounds=<n>] [--pass-seconds=<n>] [--passes=<n>] [--launcher-seconds=<n>] [--deadline-seconds=<n>]`;

/**
 The option that names `resume-every-round-a-provider-error-ended`.
 */
const RESUME_OPTION = '--resume=';

/**
 The option that names `how-many-cut-rounds-to-resume-this-pass`.
 */
const PACE_OPTION = '--pace=';

/**
 The option that names `start-batches-in-turn-and-say-which-rounds-did-not-start`.
 */
const LAUNCHER_OPTION = '--launcher=';

/**
 The option that names the caller's own file for the silent rounds.
 */
const SILENT_ROUNDS_FILE_OPTION = '--silent-rounds-file=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout every git call is made in, and the folder the launcher is started in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 The option that names the count of rounds running at which no cut round starts, which this pass hands to its pace command.
 */
const CEILING_ROUNDS_OPTION = '--ceiling-rounds=';

/**
 The option that names seconds between two passes.
 */
const PASS_SECONDS_OPTION = '--pass-seconds=';

/**
 The option that names how many passes this run makes.
 */
const PASSES_OPTION = '--passes=';

/**
 The option that names how long one pass lets its launcher run.
 */
const LAUNCHER_SECONDS_OPTION = '--launcher-seconds=';

/**
 The option that names how long this run may last.
 */
const DEADLINE_SECONDS_OPTION = '--deadline-seconds=';

//endregion Constants

//region The command line

/**
 A command line this command cannot use.
 */
class ResumeLoopOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ResumeLoopOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw resumeLoopOptionsErrorOf('--resume is required.',);
 ```
 */
function resumeLoopOptionsErrorOf(message: string,): Error {
  return new ResumeLoopOptionsError(message,);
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
    resume: { type: 'string', },
    pace: { type: 'string', },
    launcher: { type: 'string', },
    'silent-rounds-file': { type: 'string', },
    'runs-folder': { type: 'string', },
    'checkout-folder': { type: 'string', },
    'ceiling-rounds': { type: 'string', },
    'pass-seconds': { type: 'string', },
    passes: { type: 'string', },
    'launcher-seconds': { type: 'string', },
    'deadline-seconds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: resumeLoopOptionsErrorOf,
},);

// The project forbids a program that starts itself again, so this one refuses before it does anything when the environment says a
// copy of it started it (`AGENTS.md` rule `SPG`).
refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 Reads an option that must be there.

 @param option - the option, with its equals sign

 @param name - the option's name, without the dashes, for the message

 @returns the option's text

 @throws ResumeLoopOptionsError when the option is missing or empty
 */
function requiredOptionOf({
  option,
  name,
}: {
  readonly option: string;
  readonly name: string;
}): string {
  /**
   The option's text.
   */
  const value = optionIn({
    commandLine: words,
    option,
  },);
  if (value === '') {
    throw resumeLoopOptionsErrorOf(`--${name} is required.\nUsage: ${USAGE}`);
  }
  return value;
}

/**
 Reads the number of an option, or the value this command ships when the caller named none.

 @param option - the option, with its equals sign

 @param shipped - the number this command ships when the caller named none

 @param name - the option's name, without the dashes, for the message

 @returns the option's number

 @throws ResumeLoopOptionsError when the option is not a number above zero
 */
function numberOptionOf({
  option,
  shipped,
  name,
}: {
  readonly option: string;
  readonly shipped: number;
  readonly name: string;
}): number {
  /**
   The option's text, which is empty when the caller named none.
   */
  const given = optionIn({
    commandLine: words,
    option,
  },);
  if (given === '') {
    return shipped;
  }
  return requiredPositiveNumber({
    value: given,
    name,
    usage: USAGE,
    errorOf: resumeLoopOptionsErrorOf,
  },);
}

/**
 Reads the count of rounds running at which no cut round starts, which this pass hands to its pace command on every pass.

 This command ships no count of its own: a run given none hands its pace command nothing, which leaves `CEILING_ROUNDS` standing
 there, and a run given anything but a whole number above zero is refused before the first pass asks anything.

 @param given - the option's text, which is empty when the caller named none

 @returns the text the caller wrote, or empty text when it wrote none

 @throws ResumeLoopOptionsError when the text is no whole number above zero
 */
function ceilingRoundsOf({ given, }: { readonly given: string },): string {
  if (given === '') {
    return '';
  }
  /**
   The count the text names.
   */
  const ceiling = Number(given,);
  if ((!Number.isSafeInteger(ceiling,)) || (ceiling <= 0)) {
    throw resumeLoopOptionsErrorOf(`--ceiling-rounds must be a whole number above zero; it was "${given}".\nUsage: ${USAGE}`,);
  }
  return given;
}

/**
 `resume-every-round-a-provider-error-ended`, which names the rounds a provider error ended.
 */
const resume = requiredOptionOf({
  option: RESUME_OPTION,
  name: 'resume',
},);

/**
 `how-many-cut-rounds-to-resume-this-pass`, which answers how many of them this pass may start.
 */
const pace = requiredOptionOf({
  option: PACE_OPTION,
  name: 'pace',
},);

/**
 `start-batches-in-turn-and-say-which-rounds-did-not-start`, which starts the batch list.
 */
const launcher = requiredOptionOf({
  option: LAUNCHER_OPTION,
  name: 'launcher',
},);

/**
 The caller's own file for the silent rounds, which is the session's base's business and no path this package ships.
 */
const silentRoundsFile = requiredOptionOf({
  option: SILENT_ROUNDS_FILE_OPTION,
  name: 'silent-rounds-file',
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
 The count of rounds running at which no cut round starts, as the caller wrote it, or empty text when it named none.
 */
const ceilingRounds = ceilingRoundsOf({
  given: optionIn({
    commandLine: words,
    option: CEILING_ROUNDS_OPTION,
  },),
},);

/**
 Seconds between two passes.
 */
const passSeconds = numberOptionOf({
  option: PASS_SECONDS_OPTION,
  shipped: PASS_SECONDS,
  name: 'pass-seconds',
},);

/**
 How many passes this run makes, which is how a test makes one, or zero for as many as its deadline allows.
 */
const passes = numberOptionOf({
  option: PASSES_OPTION,
  shipped: 0,
  name: 'passes',
},);

/**
 How long one pass lets the launcher it started run, in seconds.
 */
const launcherSeconds = numberOptionOf({
  option: LAUNCHER_SECONDS_OPTION,
  shipped: LAUNCHER_SECONDS,
  name: 'launcher-seconds',
},);

/**
 How long this run may last, in seconds.
 */
const deadlineSeconds = numberOptionOf({
  option: DEADLINE_SECONDS_OPTION,
  shipped: RUN_DEADLINE_SECONDS,
  name: 'deadline-seconds',
},);

/**
 The checkout every git call is made in and the folder the launcher is started in, which is the one the command was run in unless
 the caller names another.
 */
const checkoutFolder = optionIn({
  commandLine: words,
  option: CHECKOUT_FOLDER_OPTION,
},) || await checkoutFolderOf({ from: process.cwd(), },);

//endregion The command line

//region The lines of this command

/**
 Writes one line of this pass where a reader of the log watches.

 Every line of a pass goes here, which is the log the caller's unit appends its standard output to: a command's own lines and this
 command's own are one record, and no filter stands between either and a reader. A pass that threw is one line here too, and the
 loop goes on: a command whose pass ends the loop leaves every round it would have resumed waiting for nobody, and the session's
 script went on to its next five minutes whatever a step answered.

 @param line - the line, without its line ending
 */
function write(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

//endregion The lines of this command

//region The loop

/**
 The commands, the folders and the lines one pass is given, which is this command's own command line.
 */
const settings: PassSettings = {
  resume,
  pace,
  launcher,
  silentRoundsFile,
  runsFolder,
  checkoutFolder,
  ceilingRounds,
  launcherSeconds,
  environment: environmentForTheChild({
    command: COMMAND,
    environment: env,
  },),
  run: runCommandWithChildProcess,
  write,
};

/**
 The clock this run reads its deadline from.
 */
const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);

/**
 How many passes this run makes: its caller's count, or as many as its deadline allows.
 */
const mostPasses = (passes === 0) ? Number.POSITIVE_INFINITY : passes;

/* oxlint-disable eslint/no-await-in-loop -- a pass follows a pass, and each waits the interval before the next one looks; that
   order is what this command is, as the script's own sleep was, and no two passes may look at one batch list at once. */
for (let made = 0; made < mostPasses; made += 1) {
  try {
    await onePassOfTheResumeLoop({ settings, },);
  }
  catch (error) {
    write(`${isoSecondsOf(new Date(),)} this pass could not be carried out (${caughtValueText(error,)}), and the next one is the loop's own recovery`,);
  }
  /**
   How long to wait before the next pass, or nothing when this pass was the run's last.
   */
  const { milliseconds, } = millisecondsBeforeTheNextPass({
    passesMade: made + 1,
    mostPasses,
    now: Date.now(),
    deadline,
    passMilliseconds: passSeconds * MILLISECONDS_PER_SECOND,
  },);
  if (milliseconds === undefined) {
    break;
  }
  await wait(milliseconds,);
}
/* oxlint-enable eslint/no-await-in-loop */

//endregion The loop
