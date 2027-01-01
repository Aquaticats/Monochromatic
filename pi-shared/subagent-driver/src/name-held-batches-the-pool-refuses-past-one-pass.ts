#!/usr/bin/env node
/**
 `name-held-batches-the-pool-refuses-past-one-pass`: waits, bounded, and names every held batch that has waited more than one pass
 and that the gate says the pool refuses. See `README.md` for the options.

 A batch the gate would allow starts on Pi at the starter's next pass, so it is never named here: the owner's word of 2026-12-01 was
 that a held batch is a candidate for another writer only when Pi's pool refuses it, never because a pass was full. It starts
 nothing and moves nothing.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
import { reasonInAFailedLauncher, } from './a-pass-of-held-batches.ts';
import {
  HELD_SECONDS,
  noCandidateLineOf,
  overflowCandidateLineOf,
  PERIOD_SECONDS,
} from './held-batches-the-pool-refuses.ts';
import { heldBatchesIn, } from './held-batches.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'name-held-batches-the-pool-refuses-past-one-pass';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --waiting-folder=<folder> --gate=<command> [--runs-folder=<folder>] [--held-seconds=<n>] [--bound-seconds=<n>] [--period-seconds=<n>] [--resume-log=<file>] [--resume-unit=<unit>]`;

/**
 The option that names the folder of held batches.
 */
const WAITING_FOLDER_OPTION = '--waiting-folder=';

/**
 The option that names the gate command.
 */
const GATE_OPTION = '--gate=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names how long a batch waits before it is weighed.
 */
const HELD_OPTION = '--held-seconds=';

/**
 The option that names how long this command may wait.
 */
const BOUND_OPTION = '--bound-seconds=';

/**
 The option that names the seconds between two lookings.
 */
const PERIOD_OPTION = '--period-seconds=';

/**
 The option that names the resume loop's log, which the gate reads.
 */
const RESUME_LOG_OPTION = '--resume-log=';

/**
 The option that names the resume loop's unit, which the gate reads.
 */
const RESUME_UNIT_OPTION = '--resume-unit=';

/**
 The seconds this command may wait when the caller names none: an hour, which is longer than any pass of the starter and short
 enough that a session asking the question acts on the answer within its own turn.
 */
const BOUND_SECONDS = 3_600;

/**
 A command line this command cannot use.
 */
class OverflowOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'OverflowOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw overflowOptionsErrorOf('--gate is required.',);
 ```
 */
function overflowOptionsErrorOf(message: string,): Error {
  return new OverflowOptionsError(message,);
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

refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'waiting-folder': { type: 'string', },
    gate: { type: 'string', },
    'runs-folder': { type: 'string', },
    'held-seconds': { type: 'string', },
    'bound-seconds': { type: 'string', },
    'period-seconds': { type: 'string', },
    'resume-log': { type: 'string', },
    'resume-unit': { type: 'string', },
  },
  usage: USAGE,
  errorOf: overflowOptionsErrorOf,
},);

/**
 Reads an option that must be there, with this command's usage.

 @param option - the option, with its equals sign

 @param name - the option's name, without the dashes, for the message

 @returns the option's text

 @throws OverflowOptionsError when the option is missing or empty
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
    throw overflowOptionsErrorOf(`--${name} is required.\nUsage: ${USAGE}`);
  }
  return value;
}

/**
 Reads the number of an option, or the value this command ships when the caller named none.

 @param option - the option, with its equals sign

 @param shipped - the number this command ships when the caller named none

 @param name - the option's name, without the dashes, for the message

 @returns the option's number

 @throws OverflowOptionsError when the option is not a number above zero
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
    errorOf: overflowOptionsErrorOf,
  },);
}

/**
 The folder of held batches.
 */
const waitingFolder = requiredOptionOf({
  option: WAITING_FOLDER_OPTION,
  name: 'waiting-folder',
},);

/**
 The gate command.
 */
const gate = requiredOptionOf({
  option: GATE_OPTION,
  name: 'gate',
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
 The resume loop's log, which the gate reads.
 */
const resumeLog = optionIn({
  commandLine: words,
  option: RESUME_LOG_OPTION,
},);

/**
 The resume loop's unit, which the gate reads.
 */
const resumeUnit = optionIn({
  commandLine: words,
  option: RESUME_UNIT_OPTION,
},);

/**
 The seconds a held batch waits before it is weighed.
 */
const heldSeconds = numberOptionOf({
  option: HELD_OPTION,
  shipped: HELD_SECONDS,
  name: 'held-seconds',
},);

/**
 How long this command may wait, in seconds.
 */
const boundSeconds = numberOptionOf({
  option: BOUND_OPTION,
  shipped: BOUND_SECONDS,
  name: 'bound-seconds',
},);

/**
 The seconds between two lookings.
 */
const periodSeconds = numberOptionOf({
  option: PERIOD_OPTION,
  shipped: PERIOD_SECONDS,
  name: 'period-seconds',
},);

/**
 The environment every child is given.
 */
const childEnvironment = environmentForTheChild({
  command: COMMAND,
  environment: env,
},);

/**
 Asks the gate whether the pool refuses a held batch now.

 @returns whether it refuses in the `refuses` field, and the line it answered with

 @throws OverflowOptionsError when the gate could not answer, which is no refusal and no permission either
 */
async function gateRefuses(): Promise<{
  readonly refuses: boolean;
  readonly why: string
}> {
  /**
   What the gate printed.
   */
  const asked = await runCommandWithChildProcess({
    command: process.execPath,
    words: [
      gate,
      ...((resumeLog === '') ? [] : [`--resume-log=${resumeLog}`,]),
      ...((resumeUnit === '') ? [] : [`--resume-unit=${resumeUnit}`,]),
      `--runs-folder=${runsFolder}`,
    ],
    environment: childEnvironment,
  },);
  /**
   The gate's lines, its answer first.
   */
  const lines = asked.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
  if (asked.status !== 0) {
    // A gate that cannot answer is not a refusal: naming a batch a candidate on a gate's silence is how a batch is handed to
    // another writer for no reason, so this stops and says what the gate did.
    throw new OverflowOptionsError(
      `the gate could not answer (${reasonInAFailedLauncher({
        status: asked.status,
        stdout: asked.stdout,
        stderr: asked.stderr
      },)}), so no held batch is named.`,
    );
  }
  return {
    refuses: (lines[0] ?? '') !== 'yes',
    why: lines.slice(1,)
      .join(' ',),
  };
}

/**
 The clock this command's bound is read from.
 */
const deadline = Date.now() + (boundSeconds * MILLISECONDS_PER_SECOND);

/**
 What this command named, in the order it named them.
 */
const named: string[] = [];

/* oxlint-disable eslint/no-await-in-loop -- one looking after another, which is what this wait is. See
   doc/lint/sequential-awaits.md. */
while (Date.now() < deadline) {
  /**
   The held batches that have waited past one pass.
   */
  const waited = (await heldBatchesIn({
    folder: waitingFolder,
    nowMilliseconds: Date.now(),
  },)).filter(function waitedPastOnePass(batch,) {
    return batch.waitedSeconds > heldSeconds;
  },);
  if (waited.length > 0) {
    /**
     What the gate answered for this looking.
     */
    const answer = await gateRefuses();
    if (answer.refuses) {
      for (const batch of waited) {
        named.push(overflowCandidateLineOf({
          file: batch.file,
          waitedSeconds: batch.waitedSeconds,
          why: answer.why,
        },),);
      }
      break;
    }
  }
  await wait(periodSeconds * MILLISECONDS_PER_SECOND,);
}
/* oxlint-enable eslint/no-await-in-loop */

if (named.length === 0) {
  process.stdout
    .write(`${noCandidateLineOf({ boundSeconds, },)}\n`,);
  process.exitCode = 0;
  process.exit(0,);
}

for (const line of named) {
  process.stdout
    .write(`${line}\n`,);
}
