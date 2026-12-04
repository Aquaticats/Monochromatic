#!/usr/bin/env node
/**
 `start-held-batches-at-the-writers-pace`: the pass a systemd user unit runs every five minutes. Each pass asks the pools whether a
 held batch may start, and starts that many held batches through this package's own launcher, moving each started batch's file from
 the waiting folder to the folder of started batches. See `README.md` for the queue and the options.

 A start that fails ends its batch with one line naming it as not started and why, and the batch's file stays in the waiting folder:
 the pass that follows takes it again. An entry whose start fails at every pass would then hold every entry behind it for ever, so a
 pass claims a held file before it starts it, counts its failed starts in a dotted file beside it, and sets the entry aside in a
 folder of set-aside batches once that count reaches the bound. The claim is what keeps two passes given one waiting folder from
 starting one batch twice, and a claim whose holder has gone is taken again in one line that says so.

 Nothing here stops or merges a run, and nothing here reads a line pattern out of the launcher's output to decide what happened: the
 launcher's own status says it.

 A run the caller counted with `--passes` ends when its last pass has ended and waits for nothing after it.
 The unit's own run names no count: it makes a pass every `--pass-seconds` until its deadline, as it always has.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { holderOfThisProcess, } from './a-claim-on-a-held-file.ts';
import {
  type GateAnswer,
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
  `${COMMAND} --waiting-folder=<folder> --started-folder=<folder> --gate=<command> --launcher=<command> --runs-folder=<folder> [--set-aside-folder=<folder>] [--failed-starts-before-set-aside=<n>] [--checkout-folder=<folder>] [--resume-log=<file>] [--resume-unit=<unit>] [--pass-seconds=<n>] [--passes=<n>] [--deadline-seconds=<n>]`;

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
 How many failed starts of one held file make a pass set it aside: seven, which is seven passes of five minutes, thirty-five minutes.

 It rests on two records of this machine. A launcher the day-old cleaner had removed on 2026-12-02 was rebuilt inside the 32 minutes
 eleven rounds stood unstarted (`gh issue view 6893`), so a cause a person can mend is mended inside this bound; and the incident of
 2026-11-14 spent 04:00:14 to 08:40:02 on one entry whose start failed every pass, 108 failed starts over 280 minutes
 (`doc/handover/agents-at-once-on-this-machine.md`), which this bound cuts to 35 minutes while the entries behind it go on.

 No record decides the number, so it is this round's own: `--failed-starts-before-set-aside` names another count.
 */
export const FAILED_STARTS_BEFORE_SET_ASIDE = 7;

/**
 The name of the folder beside the waiting folder that a set-aside batch's file is written in, when the caller names none.
 */
export const SET_ASIDE_FOLDER_NAME = 'set-aside';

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
 The option that names the folder a set-aside batch's file is written in.
 */
const SET_ASIDE_FOLDER_OPTION = '--set-aside-folder=';

/**
 The option that names how many failed starts of one held file make a pass set it aside.
 */
const FAILED_STARTS_BEFORE_SET_ASIDE_OPTION = '--failed-starts-before-set-aside=';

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
 The option that names seconds between two passes.
 */
const PASS_SECONDS_OPTION = '--pass-seconds=';

/**
 The option that names how many passes this run makes.
 */
const PASSES_OPTION = '--passes=';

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
// or touches anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is
// mise's own flag, so this is the only place it can land.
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
 The checkout the launcher is started in, which is the one the command was run in unless the caller names another: a launcher
 started outside a checkout cannot read where a run's worktree belongs.
 */
const checkoutFolder = optionIn({
  commandLine: words,
  option: CHECKOUT_FOLDER_OPTION,
},) || await checkoutFolderOf({ from: process.cwd(), },);

/**
 The folder a set-aside batch's file is written in: the caller's own, or a folder beside the waiting folder, named as the folder of
 started batches is.
 */
const setAsideFolder = optionIn({
  commandLine: words,
  option: SET_ASIDE_FOLDER_OPTION,
},) || join(
  dirname(waitingFolder,),
  SET_ASIDE_FOLDER_NAME,
);

/**
 How many failed starts of one held file make a pass set it aside.
 */
const failedStartsBeforeSetAside = numberOptionOf({
  option: FAILED_STARTS_BEFORE_SET_ASIDE_OPTION,
  shipped: FAILED_STARTS_BEFORE_SET_ASIDE,
  name: 'failed-starts-before-set-aside',
},);

// The folder of set-aside batches is made before the first pass, because a pass that cannot set a failing entry aside is a pass that
// holds every entry behind it, which is the state this command exists to end. A folder this command cannot make ends it here, in the
// file system's own words, before it starts anything.
await mkdir(
  setAsideFolder,
  { recursive: true, },
);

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
      setAsideFolder,
      holder,
      why: answer.why,
      failedStartsBeforeSetAside,
      startOneBatch: startOneBatchNamed,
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
