#!/usr/bin/env node
/**
 `start-batches-in-turn-and-say-which-rounds-did-not-start`: starts each batch list it is given, one after another, waiting for at
 most `--wait-deadline-seconds` until no worktree add is in flight and the rounds going leave room for the whole batch, then says
 which of its rounds did not start. A wait that reaches its deadline refuses to start the batch and ends `1`. See `README.md` for
 the options.

 A round has started when its unit is active, or when it has one more run folder than it had before the start and no failure log
 was written since this start began; a start that failed leaves `<name>-start-failure.log`, and one written after this start began
 counts as this start's failure even when it allocated a run folder first. The batch's unit is started by this package's own
 `start-a-batch-in-its-own-unit`, from the checkout the command was run in.

 The batch's own unit is what this command's status reports: it ends `0` when that unit stands, whether this start brought it up or
 it was already there, and `1` when the manager could not bring it up, having printed the unit's state and named the file the unit
 writes its own reason in. A caller that keeps a batch's file until the batch has started reads that status, so the status never
 says `0` for a batch that started nothing.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  START_DEADLINE_SECONDS,
  addsInFlightOf,
  roundsGoingOf,
  startOneBatchInTurn,
} from './a-batch-started-in-turn.ts';
import { batchUnitServiceNameOf, } from './batch-run-as-a-unit.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  batchFileOf,
  batchTurnOptionsErrorOf,
  entriesOf,
  failedAtOf,
  foldersOf,
  roundsOf,
} from './reading-the-batches-of-a-turn.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import {
  runCommandShowingItsOutput,
  runCommandWithChildProcess,
} from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { unitStateNow, } from './the-line-a-launcher-ends-with.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'start-batches-in-turn-and-say-which-rounds-did-not-start --batch=<name> [--batch=<name>]... [--runs-folder=<folder>] [--most-rounds-at-once=<n>] [--wait-deadline-seconds=<n>] [--period-seconds=<n>] [--start-deadline-seconds=<n>]';

/**
 How many rounds may be going at once, counting this batch's rounds.

 64 is the count the session's own script carried, citing `doc/handover/agents-at-once-on-this-machine.md`. That page's section "The
 cap now" no longer sets a machine-wide count: each provider pool's measured limit is what bounds the runs now, and no run waits for
 a disk cap. So 64 is the session's own setting with no measurement on record, kept because it is what the queue was started under,
 and a caller names its own with `--most-rounds-at-once`.
 */
export const MOST_ROUNDS_AT_ONCE = 64;

/**
 How long the wait for room before a start may take, in seconds.

 The session's script waited with no bound but its unit's own deadline; a command that waits for ever never answers, so this one
 names its own. A day is the longest a batch's own unit may last, which is what bounds the wait the script relied on. A wait that
 reaches it refuses to start the batch and ends the command with status 1, so a caller keeps the batch's file for the next pass.
 */
export const WAIT_DEADLINE_SECONDS = 86_400;

/**
 How long to wait between two looks at the machine, in seconds. Eleven seconds is the session's own period, kept as it was: the
 count of worktree adds is read again after forty-one, which is three of these.
 */
export const PERIOD_SECONDS = 11;

/**
 The word `ps` is given, which asks for every process's command name and its arguments.
 */
const PS_WORDS: readonly string[] = [
  '-eo',
  'comm=,args=',
];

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
 The option that names one batch list, which may be given more than once.
 */
const BATCH_OPTION = '--batch=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names how many rounds may be going at once.
 */
const MOST_ROUNDS_OPTION = '--most-rounds-at-once=';

/**
 The option that names how long the wait for room may take.
 */
const WAIT_DEADLINE_OPTION = '--wait-deadline-seconds=';

/**
 The option that names how long to wait between two looks.
 */
const PERIOD_OPTION = '--period-seconds=';

/**
 The option that names how long the wait for the batch's rounds may take.
 */
const START_DEADLINE_OPTION = '--start-deadline-seconds=';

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
    batch: {
      type: 'string',
      multiple: true,
    },
    'runs-folder': { type: 'string', },
    'most-rounds-at-once': { type: 'string', },
    'wait-deadline-seconds': { type: 'string', },
    'period-seconds': { type: 'string', },
    'start-deadline-seconds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: batchTurnOptionsErrorOf,
},);

/**
 The batches to start, in the order the caller gave them.
 */
const batches = words
  .filter(function namesABatch(word,) {
    return word.startsWith(BATCH_OPTION,);
  },)
  .map(function nameOf(word,) {
    return word.slice(BATCH_OPTION.length,);
  },);

if (batches.length === 0) {
  process.stderr
    .write(`--batch names no batch, so nothing was started.\nUsage: ${USAGE}\n`,);
  process.exitCode = 1;
  process.exit(1,);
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
 Waits for the given milliseconds, which is how the turn passes time between two looks.

 @param milliseconds - how long to wait

 @example
 ```ts
 await waitFor(1_000);
 ```
 */
async function waitFor(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 The number of a limit the caller named, or the value this command ships when the caller named none.

 @param option - the option, with its equals sign

 @param shipped - the number this command ships when the caller named none

 @param name - the option's name, without the dashes, for the message

 @returns the option's number

 @throws BatchTurnOptionsError when the option is not a number above zero
 */
function limitOf({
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
    errorOf: batchTurnOptionsErrorOf,
  },);
}

/**
 How many rounds may be going at once, counting a batch's own.
 */
const mostRoundsAtOnce = limitOf({
  option: MOST_ROUNDS_OPTION,
  shipped: MOST_ROUNDS_AT_ONCE,
  name: 'most-rounds-at-once',
},);

/**
 How long the wait for room may take.
 */
const waitDeadlineSeconds = limitOf({
  option: WAIT_DEADLINE_OPTION,
  shipped: WAIT_DEADLINE_SECONDS,
  name: 'wait-deadline-seconds',
},);

/**
 How long to wait between two looks.
 */
const periodSeconds = limitOf({
  option: PERIOD_OPTION,
  shipped: PERIOD_SECONDS,
  name: 'period-seconds',
},);

/**
 How long the wait for the batch's rounds may take.
 */
const startDeadlineSeconds = limitOf({
  option: START_DEADLINE_OPTION,
  shipped: START_DEADLINE_SECONDS,
  name: 'start-deadline-seconds',
},);

/**
 The command of this package that starts a batch's unit, from the checkout the command was run in.
 */
const startUnitEntry = await siblingCommandEntry({
  folder: import.meta.dirname,
  command: 'start-a-batch-in-its-own-unit',
},);

/**
 The runs folder's entries, among which every batch name is looked for before anything starts.
 */
const entries = await entriesOf({ folder: runsFolder, },);

/**
 The batch lists this call starts, each found by the batch name the caller gave, before the first of them starts.

 Every name is resolved first, so a call whose later name no list carries, or that two lists carry, starts nothing at all rather than
 a part of itself.
 */
const lists = batches.map(function listOf(batch,) {
  return {
    batch,
    batchFile: batchFileOf({
      batch,
      entries,
      runsFolder,
    },),
  };
},);

/* oxlint-disable eslint/no-await-in-loop -- one batch after another, which is what starting batches in turn is. See
   doc/lint/sequential-awaits.md. */
for (const {
  batch,
  batchFile,
} of lists) {
  /**
   The rounds the list names.
   */
  const rounds = await roundsOf({ batchFile, },);
  /**
   How many run folders each round had before its start, and when each round's failure log was written.
   */
  const before = new Map<string, number>(
    await Promise.all(rounds.map(async function readOne(name,) {
      return [
        name,
        await foldersOf({
          name,
          runsFolder,
        },),
      ] as const;
    },)),
  );
  /**
   When this start began, which is what tells this start's failure logs from an earlier start's.
   */
  const began = Date.now();
  /**
   What starting this batch ended with.
   */
  const ending = await startOneBatchInTurn({
    batch,
    batchFile,
    rounds,
    mostRoundsAtOnce,
    waitDeadlineMilliseconds: waitDeadlineSeconds * MILLISECONDS_PER_SECOND,
    addsInFlight: async function addsInFlight() {
      /**
       What `ps` printed.
       */
      const listed = await runCommandWithChildProcess({
        command: 'ps',
        words: PS_WORDS,
      },);
      return addsInFlightOf({ listing: listed.stdout, },);
    },
    roundsGoing: async function roundsGoing() {
      /**
       What `systemctl` printed.
       */
      const listed = await runCommandWithChildProcess({
        command: 'systemctl',
        words: UNITS_WORDS,
      },);
      return roundsGoingOf({ listing: listed.stdout, },);
    },
    startUnit: async function startUnit() {
      /**
       What starting the batch's unit ended with.
       */
      const started = await runCommandShowingItsOutput({
        command: process.execPath,
        words: [
          startUnitEntry,
          `--batch-file=${batchFile}`,
        ],
        environment: env,
      },);
      return started.status ?? 1;
    },
    batchUnitState: async function batchUnitState() {
      return await unitStateNow({
        run: runCommandWithChildProcess,
        unitName: batchUnitServiceNameOf({ batchFile, },),
      },);
    },
    roundStanding: async function roundStanding(name,) {
      return {
        name,
        unitActive: (await unitStateNow({
          run: runCommandWithChildProcess,
          unitName: name.startsWith('pi-',) ? name.endsWith('.service',) ? name : `${name}.service` : `pi-${name}.service`,
        },)) === 'active',
        foldersBefore: before.get(name,) ?? 0,
        foldersNow: await foldersOf({
          name,
          runsFolder,
        },),
        failedAfterTheStartBegan: (await failedAtOf({
          name,
          runsFolder,
        },)) >= began,
      };
    },
    wait: waitFor,
    periodMilliseconds: periodSeconds * MILLISECONDS_PER_SECOND,
    deadlineMilliseconds: startDeadlineSeconds * MILLISECONDS_PER_SECOND,
    now: Date.now,
  },);
  for (const line of ending.lines) {
    process.stdout
      .write(`${line}\n`,);
  }
  // A batch whose unit is not up, or whose wait for room reached its deadline before any start, started nothing, and a caller reads
  // that from this status: the pass that starts held batches keeps such a batch's file where it is and names it as not started,
  // and it moves one whose unit stands. A batch whose rounds have not appeared yet is no such batch: its unit is up, and its
  // retries live inside it.
  if (!ending.started) {
    process.exitCode = 1;
  }
}
/* oxlint-enable eslint/no-await-in-loop */
