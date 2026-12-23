#!/usr/bin/env node
/**
 `start-pi-run-when-a-pool-has-room`: starts one Pi run when the provider pool its provider and model share has room, and answers
 why it started none otherwise. See `README.md` for the options and the pools.

 The run itself is the worktree launcher's work: this command only counts, chooses the pool, and starts the run through the same
 start sequence the launcher calls, in this command's own process.

 @module
 */

import {
  statfsSync,
} from 'node:fs';
import {
  argv,
  env,
} from 'node:process';
import {
  BUILD_VOLUME,
  type FreeSpace,
  freeSpaceOnVolume,
} from './free-space-floor.ts';
import {
  goingRunsNow,
  LAUNCHER_ENTRY_NAMES,
  REPLACED_LAUNCHER_ENTRY_NAMES,
} from './going-runs.ts';
import {
  POOL_GATE_USAGE,
  type PoolGateOptions,
  PoolGateOptionsError,
  parsePoolGateOptions,
} from './parse-pool-gate-options.ts';
import {
  poolsForTheCountsOfAStart,
} from './pool-counts-before-a-launch.ts';
import {
  type ProviderPool,
  MODEL_OF_A_RUN_NAMING_NONE,
  PROVIDER_OF_A_RUN_NAMING_NONE,
  PoolLimitsError,
  membershipOfSelection,
} from './pool-limits.ts';
import {
  type GateOutcome,
  gateOutcomeOf,
} from './pool-gate.ts';
import { talliesOf, } from './pool-tallies.ts';
import {
  runCommandWithChildProcess,
} from './run-command.ts';
import {
  SessionFileUnreadableError,
  sessionFileOfRun,
} from './session-file-of-a-run.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { startRequestOfThePoolGate, } from './start-request-of-the-pool-gate.ts';
import { startAPiRunInAWorktree, } from './starting-a-pi-run-in-a-worktree.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: POOL_GATE_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The folder the process table is read from, which is where a Linux machine keeps it. A test points this at a folder of its own,
 so no test counts the processes of the machine it runs on.
 */
const PROCESS_FOLDER = env.PI_RUNS_PROCESS_FOLDER ?? '/proc';

/**
 The variable that names the room the build volume has, in bytes, instead of reading the volume. A test sets it so that no test
 depends on how full this machine's disk is.
 */
const GIVEN_FREE_SPACE_BYTES_VARIABLE = 'PI_RUNS_FREE_SPACE_BYTES';

/**
 The room the volume that holds the repository has, which a test may give instead of the machine reading its own disk.
 */
const GIVEN_FREE_SPACE_BYTES = env[GIVEN_FREE_SPACE_BYTES_VARIABLE] ?? '';

/**
 The room the volume that holds the repository has.
 */
const freeSpace: FreeSpace = (GIVEN_FREE_SPACE_BYTES === '')
  ? freeSpaceOnVolume({
    volume: BUILD_VOLUME,
    statfs: statfsSync,
  },)
  : {
    volume: BUILD_VOLUME,
    freeBytes: Number(GIVEN_FREE_SPACE_BYTES,),
  };

/**
 What this run of the command was asked for, read before anything else: a command line it cannot read is named with its fault and
 nothing is counted or started.

 A value this command cannot read is the caller's own mistake, like a missing option: it is answered as one line naming what is
 wrong and how to write it, never as the stack of an error thrown out of a parser through a start that was already under way.

 @returns what the command line asked for

 @example
 ```ts
 const options = optionsTheCallerNamed();
 ```
 */
function optionsTheCallerNamed(): PoolGateOptions {
  try {
    return parsePoolGateOptions(argv.slice(2,),);
  }
  catch (error) {
    if (!(error instanceof PoolGateOptionsError)) {
      throw error;
    }
    console.error(error.message,);
    return process.exit(1,);
  }
}

/**
 What this run of the command was asked for.
 */
const options = optionsTheCallerNamed();

/**
 Reads the pools this run counts against: the shipped table at the limits a caller set in the environment, then each flex lane the
 run may take at the account's own published floor, read now.

 This gate counts every pool, so a setting it cannot read is a setting it cannot count against: it is named with its fault and the
 gate ends without starting a run, rather than counting the shipped table as though the caller had said nothing.

 @param gateOptions - what the gate was asked for, whose provider and model say which lanes a start may take

 @returns the pools at the limits the caller set and at the account's own floors

 @throws PoolLimitsError when the setting names no pool of the table or holds anything but a whole number

 @example
 ```ts
 const pools = await poolsTheCallerSet({ gateOptions: options, });
 ```
 */
async function poolsTheCallerSet({
  gateOptions,
}: {
  readonly gateOptions: PoolGateOptions
},): Promise<readonly ProviderPool[]> {
  try {
    return await poolsForTheCountsOfAStart({
      environment: env,
      requested: membershipOfSelection({
        provider: gateOptions.provider ?? PROVIDER_OF_A_RUN_NAMING_NONE,
        model: gateOptions.model ?? MODEL_OF_A_RUN_NAMING_NONE,
      },),
      home: env.HOME ?? '',
      // The store the key may come from is the checkout's, and this gate is run from inside one: the folder it was started in is
      // what the store reader's own discovery walks from, exactly as the launcher's checkout folder is.
      checkoutFolder: process.cwd(),
    },);
  }
  catch (error) {
    if (!(error instanceof PoolLimitsError)) {
      throw error;
    }
    console.error(error.message,);
    return process.exit(1,);
  }
}

/**
 The pools this run counts against, read from the setting the caller gave and from the account's own flex floors.
 */
const pools = await poolsTheCallerSet({ gateOptions: options, });

/**
 The runs going now, and every launcher that has not made its unit yet.
 */
const runs = await goingRunsNow({
  run: runCommandWithChildProcess,
  processFolder: PROCESS_FOLDER,
  launcherEntryNames: [
    ...LAUNCHER_ENTRY_NAMES,
    ...REPLACED_LAUNCHER_ENTRY_NAMES,
  ],
  pools,
  onProblem: function onProblem(problem,) {
    // The pools are counted from what could be read; a unit whose own command line could not be read still holds the fallback
    // pool, and saying so is what tells a reader which run that was.
    process.stderr
      .write(`${problem}\n`,);
  },
},);

/**
 What the gate answers, or the one sentence a run it cannot continue is answered with.

 A run whose session file cannot be found is refused in one line naming the run and the paths the start looked at, and never as the
 stack of an error thrown out of the decision: on 2026-12-08 two starts after the out-of-memory daemon killed two units printed
 `SessionFileUnreadableError` with a trace through `sessionFileOfRun`, `gateOutcomeOf` and this command, where one sentence would
 have said what was missing.

 @returns what the gate answered
 */
async function outcomeOfTheGate(): Promise<GateOutcome> {
  try {
    return await gateOutcomeOf({
      options,
      runs,
      tallies: talliesOf({
        runs,
        pools,
      },),
      freeSpace,
      sessionFileOf: function sessionFileOf(runFolder,) {
        return sessionFileOfRun({
          runsFolder: options.runsFolder,
          runFolder,
        },);
      },
    },);
  }
  catch (error) {
    if (!(error instanceof SessionFileUnreadableError)) {
      throw error;
    }
    console.error(error.message,);
    return process.exit(1,);
  }
}

/**
 What the gate answers.
 */
const outcome = await outcomeOfTheGate();

for (const line of outcome.lines) {
  console.log(line,);
}

if (outcome.action !== 'start') {
  process.exit((outcome.action === 'counts') ? 0 : outcome.status,);
}
if (outcome.action === 'start') {
  /**
   The launcher this package ships beside this command, which a wake of this run starts again.
   */
  const launcherEntry = await siblingCommandEntry({
    folder: import.meta.dirname,
    command: 'start-pi-run-in-a-worktree',
  },);
  /**
   What reading the launcher's words came to: the run's typed start request, or the refusal of its words.
   */
  const read = await startRequestOfThePoolGate({
    outcome,
    launcherEntry,
  },);
  if ('refusal' in read) {
    console.error(read.refusal,);
    process.exit(1,);
  }
  /**
   What the launcher's own start sequence ended with, which this command answers with.
   */
  const {
    status,
  } = await startAPiRunInAWorktree(read.request,);
  process.exitCode = status;
}
