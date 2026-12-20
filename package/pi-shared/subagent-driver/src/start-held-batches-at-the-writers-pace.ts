#!/usr/bin/env node
/**
 `start-held-batches-at-the-writers-pace`: the pass a systemd user unit runs every five minutes. Each pass asks the pools whether a
 held batch may start, and starts that many held batches through this package's own launcher, moving each started batch's file from
 the waiting folder to the folder of started batches. See `README.md` for the queue and the options.

 A start that fails ends its batch with one line naming it as not started and why, and the batch's file stays in the waiting folder
 with the count of that entry's failed starts beside it: the pass that follows takes it again, and this pass goes on to the entry
 behind it, because a start that failed took none of the pace a pass is held to. Nothing is set aside for failing, and no count ends
 an entry's place in the queue: an entry whose start can never succeed is tried on every pass and named each time, until someone mends
 or removes it (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The session's determination of 2026-12-04T10:10:34-05:00: a failed start never makes the entries behind it wait"). The claim is what
 keeps two passes given one waiting folder from starting one batch twice, and a claim whose holder has gone is taken again in one line
 that says so.

 Nothing here stops or merges a run, and nothing here reads a line pattern out of the launcher's output to decide what happened: the
 launcher's own status says it, and a launcher this pass ended by its own bound says nothing about the batch at all.

 The bound this pass gives the launcher it started is the launcher's own wait for its rounds and a share beside it
 (`LAUNCHER_SECONDS` and `startOneHeldBatch` in `a-pass-of-held-batches.ts`), never the thirty seconds the runner of a question of the
 machine allows: on 2026-12-04 that bound ended a launcher that had already started its batch, and the pass read a batch that had
 started as one that had not.

 A run the caller counted with `--passes` ends when its last pass has ended and waits for nothing after it.
 The unit's own run names no count: it makes a pass every `--pass-seconds` until its deadline, as it always has.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { holderOfThisProcess, } from './a-claim-on-a-held-file.ts';
import {
  type GateAnswer,
  LAUNCHER_SECONDS,
  gateAnswerOf,
  holdingLineOf,
  millisecondsBeforeTheNextPass,
  mostBatchesThisPass,
  type PassPace,
  startOneHeldBatch,
} from './a-pass-of-held-batches.ts';
import {
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { heldBatchesIn, } from './held-batches.ts';
import { optionIn, } from './option-in.ts';
import { parseHeldBatchStarterCommandLine, } from './parse-held-batch-starter-options.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { startedTheHeldBatchesOfOnePass, } from './starting-the-held-batches-of-one-pass.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import { roundsGoingOf, } from './a-batch-started-in-turn.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'start-held-batches-at-the-writers-pace';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --waiting-folder=<folder> --started-folder=<folder> --gate=<command> --launcher=<command> --runs-folder=<folder> [--checkout-folder=<folder>] [--resume-log=<file>] [--resume-unit=<unit>] [--ceiling-rounds=<n>] [--pass-seconds=<n>] [--passes=<n>] [--launcher-seconds=<n>] [--deadline-seconds=<n>]`;

/**
 Seconds between two passes. Three hundred is the session's own sleep, kept as it was: a held batch waited up to 32 minutes
 unstarted on 2026-12-02 with the cleaner's removal standing behind it, and the pass this period gives is what the queue was
 started under.
 */
export const PASS_SECONDS = 300;

/**
 How many rounds running make a pass take one batch rather than four, and how many a pass may take.
 */
export const PASS_PACE: PassPace = {
  fewestRoundsForOneAPass: 25,
  mostBatchesAPass: 4,
};

/**
 How long this command's own run may last, in seconds, when the caller names none: a day, which is the longest a batch's own unit
 may last, so a pass that starts a batch is never the thing that ends before it.

 Nothing here waits for ever: a command that waits for ever never answers, and this one's caller is a unit with its own deadline.
 */
export const RUN_DEADLINE_SECONDS = 86_400;

/**
 The words `systemctl` is given for the rounds going.
 */
const UNITS_WORDS: readonly string[] = [
  '--user',
  'list-units',
  '--type=service',
  '--state=running',
  '--no-legend',
  '--plain',
];

/**
 The option that names the folder of held batches.
 */
const WAITING_FOLDER_OPTION = '--waiting-folder=';

/**
 The option that names the folder a started batch's file moves to.
 */
const STARTED_FOLDER_OPTION = '--started-folder=';

/**
 The option that names the gate command.
 */
const GATE_OPTION = '--gate=';

/**
 The option that names the launcher command.
 */
const LAUNCHER_OPTION = '--launcher=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout the launcher is started in, which the command reads from where it was run when the caller names
 none.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 The option that names the resume loop's log, which the gate reads.
 */
const RESUME_LOG_OPTION = '--resume-log=';

/**
 The option that names the resume loop's unit, which the gate reads.
 */
const RESUME_UNIT_OPTION = '--resume-unit=';

/**
 The option that names the count of rounds running at which the gate refuses a held batch, which this pass hands on unchanged.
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
 The option that names how long this pass lets a launcher run.
 */
const LAUNCHER_SECONDS_OPTION = '--launcher-seconds=';

/**
 The option that names how long this run may last.
 */
const DEADLINE_OPTION = '--deadline-seconds=';

/**
 A command line this command cannot use.
 */
class HeldBatchStarterOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'HeldBatchStarterOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw heldBatchStarterOptionsErrorOf('--gate is required.',);
 ```
 */
function heldBatchStarterOptionsErrorOf(message: string,): Error {
  return new HeldBatchStarterOptionsError(message,);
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

// The project forbids a program that starts itself again, so this one refuses before it does anything when the environment says a
// copy of it started it (`AGENTS.md` rule `SPG`).
refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseHeldBatchStarterCommandLine({
  commandLine: words,
  usage: USAGE,
  errorOf: heldBatchStarterOptionsErrorOf,
},);

/**
 Reads an option that must be there, with this command's usage.

 @param option - the option, with its equals sign

 @param name - the option's name, without the dashes, for the message

 @returns the option's text

 @throws HeldBatchStarterOptionsError when the option is missing or empty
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
    throw heldBatchStarterOptionsErrorOf(`--${name} is required.\nUsage: ${USAGE}`);
  }
  return value;
}

/**
 Reads the number of an option, or the value this command ships when the caller named none.

 @param option - the option, with its equals sign

 @param shipped - the number this command ships when the caller named none

 @param name - the option's name, without the dashes, for the message

 @returns the option's number

 @throws HeldBatchStarterOptionsError when the option is not a number above zero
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
    errorOf: heldBatchStarterOptionsErrorOf,
  },);
}

/**
 Reads the count of rounds running at which the gate refuses a held batch, which this pass hands to its gate on every question.

 This pass ships no count of its own: a run given none hands its gate nothing, and the gate keeps the default its own doc names. A
 run given anything but a whole number above zero is refused here, before the pass asks its gate anything, because a count no gate
 could use is a command line that says something other than what its caller meant.

 @param given - the option's text, which is empty when the caller named none

 @returns the text the caller wrote, or empty text when it wrote none

 @throws HeldBatchStarterOptionsError when the text is no whole number above zero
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
    throw heldBatchStarterOptionsErrorOf(`--ceiling-rounds must be a whole number above zero; it was "${given}".\nUsage: ${USAGE}`,);
  }
  return given;
}

/**
 The folder of held batches.
 */
const waitingFolder = requiredOptionOf({
  option: WAITING_FOLDER_OPTION,
  name: 'waiting-folder',
},);

/**
 The folder a started batch's file moves to.
 */
const startedFolder = requiredOptionOf({
  option: STARTED_FOLDER_OPTION,
  name: 'started-folder',
},);

/**
 The gate command, which this pass puts its question to.
 */
const gate = requiredOptionOf({
  option: GATE_OPTION,
  name: 'gate',
},);

/**
 The launcher command, which starts one held batch.
 */
const launcher = requiredOptionOf({
  option: LAUNCHER_OPTION,
  name: 'launcher',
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
 The count of rounds running at which the gate refuses a held batch, as the caller wrote it, or empty text when it named none.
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
 How long this run may last, in seconds.
 */
const deadlineSeconds = numberOptionOf({
  option: DEADLINE_OPTION,
  shipped: RUN_DEADLINE_SECONDS,
  name: 'deadline-seconds',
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
 How long this pass lets the launcher it started run, in seconds.
 */
const launcherSeconds = numberOptionOf({
  option: LAUNCHER_SECONDS_OPTION,
  shipped: LAUNCHER_SECONDS,
  name: 'launcher-seconds',
},);

/**
 The checkout the launcher is started in, which is the one the command was run in unless the caller names another: a launcher
 started outside a checkout cannot read where a run's worktree belongs.
 */
const checkoutFolder = optionIn({
  commandLine: words,
  option: CHECKOUT_FOLDER_OPTION,
},) || await checkoutFolderOf({ from: process.cwd(), },);

/**
 This pass as a claim's holder, which every claim it takes names, so a pass that is killed leaves a claim another pass can tell from a
 live one.
 */
const holder = await holderOfThisProcess();

/**
 Writes one line of this pass.

 @param line - the line, without its line ending
 */
function say(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Asks the gate whether a held batch may start this pass, through the pass module that reads its answer.

 @returns the gate's answer and the line that says why
 */
async function gateAnswer(): Promise<GateAnswer> {
  return await gateAnswerOf({
    gate,
    words: [
      ...((resumeLog === '') ? [] : [`--resume-log=${resumeLog}`,]),
      ...((resumeUnit === '') ? [] : [`--resume-unit=${resumeUnit}`,]),
      ...((ceilingRounds === '') ? [] : [`--ceiling-rounds=${ceilingRounds}`,]),
      `--runs-folder=${runsFolder}`,
    ],
    environment: environmentForTheChild({
      command: COMMAND,
      environment: env,
    },),
    run: runCommandWithChildProcess,
  },);
}

/**
 Runs the launcher for one held batch.

 @param batch - the batch list's name

 @returns what the launcher printed, and the status it ended with
 */
async function startOneBatch({ batch, }: { readonly batch: string },): Promise<CommandOutput> {
  return await startOneHeldBatch({
    launcher,
    words: [
      `--batch=${batch}`,
      `--runs-folder=${runsFolder}`,
    ],
    folder: checkoutFolder,
    environment: environmentForTheChild({
      command: COMMAND,
      environment: env,
    },),
    timeoutMilliseconds: launcherSeconds * MILLISECONDS_PER_SECOND,
    run: runCommandWithChildProcess,
  },);
}

/**
 Starts one held batch, named as the pass module names it.

 @param batch - the batch list's name

 @returns what the launcher printed, and the status it ended with
 */
async function startOneBatchNamed(batch: string,): Promise<CommandOutput> {
  return await startOneBatch({ batch, },);
}

/**
 Reads how many rounds are running now.

 @returns how many units whose names begin with pi- are running
 */
async function roundsGoing(): Promise<number> {
  /**
   What `systemctl` printed.
   */
  const listed = await runCommandWithChildProcess({
    command: 'systemctl',
    words: UNITS_WORDS,
  },);
  return roundsGoingOf({ listing: listed.stdout, },);
}

/**
 The clock this run reads its deadline from.
 */
const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);

/* oxlint-disable eslint/no-await-in-loop -- a pass follows a pass, which is what this command is. See
   doc/lint/sequential-awaits.md. */
/**
 How many passes this run makes: its caller's count, or as many as its deadline allows.
 */
const mostPasses = (passes === 0) ? Number.POSITIVE_INFINITY : passes;

for (let made = 0; made < mostPasses; made += 1) {
  // The queue is read before the gate is asked, so a file the session takes out while the gate is answering is a file this pass
  // knows about and says it found gone, rather than one it never saw (`gh issue view 6893`'s starter mended this on 2026-12-01).
  /**
   The held batches as the folder holds them now.
   */
  const held = await heldBatchesIn({
    folder: waitingFolder,
    nowMilliseconds: Date.now(),
  },);
  /**
   The gate's answer for this pass.
   */
  const answer = await gateAnswer();
  if (!answer.yes) {
    say(holdingLineOf({
      held: held.length,
      first: held[0]
        ?.file
        ?? 'nothing held',
      why: answer.why,
    },),);
  }
  else {
    await startedTheHeldBatchesOfOnePass({
      held,
      most: mostBatchesThisPass({
        roundsGoing: await roundsGoing(),
        pace: PASS_PACE,
      },),
      waitingFolder,
      startedFolder,
      holder,
      why: answer.why,
      launcherSeconds,
      startOneBatch: startOneBatchNamed,
      driverBuild: {
        checkoutFolder,
        run: runCommandWithChildProcess,
      },
      say,
    },);
  }
  // A run the caller counted ends with the last pass it asked for and waits for nothing after it: a caller asking for one pass
  // must not have to bound the command against a sleep of five minutes that starts nothing.
  // The unit's run, which no count names, is unchanged: it waits the whole interval between its passes and ends at its deadline.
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
