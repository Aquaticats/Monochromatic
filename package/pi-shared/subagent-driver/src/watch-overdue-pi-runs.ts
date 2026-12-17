#!/usr/bin/env node
/**
 `watch-overdue-pi-runs`: one command that ends when a Pi run should have come back, printing a line for each such run and
 nothing else. See `README.md` for the options and for how the limits are computed.

 @module
 */

import { homedir, } from 'node:os';
import {
  argv,
  cwd,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { busyProcessBarsOf, } from './busy-process-constants.ts';
import {
  CheckoutNotFoundError,
  checkoutFolderOf,
} from './checkout-of-a-command.ts';
import {
  defaultCheckedRunsFile,
  readCheckedRuns,
  writeCheckedRuns,
} from './checked-runs.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  type OverdueLook,
  lookAtPiRuns,
} from './look-at-pi-runs.ts';
import { parseWatchOptions, } from './parse-watch-options.ts';
import { startProcessTable, } from './processes-under-a-pi-run.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { startRunningPiUnits, } from './running-pi-units.ts';
import { createSecretValueMasking, } from './secret-value-masking.ts';
import { readSecretValuesOfThisMachine, } from './secret-values-of-this-machine.ts';
import { watchForOverdueRuns, } from './watch-for-overdue-runs.ts';

/**
 What this run of the command was asked for.
 */
const options = parseWatchOptions(argv.slice(2,),);

/**
 Where what was reported is kept.
 */
const stateFile = options.stateFile ?? defaultCheckedRunsFile();

/**
 Reads the Pi runs going now.
 */
const runningPiUnits = startRunningPiUnits({ run: runCommandWithChildProcess, },);

/**
 Reads the processes under the runs going now.
 */
const processTable = startProcessTable({ run: runCommandWithChildProcess, },);

/**
 The processor bars a program must pass before a look names it.
 */
const busyBars = busyProcessBarsOf({ environment: env, },);

/**
 Reads the folder this command was started in, which finds the checkout holding the secret store.

 @returns the checkout folder, or the folder the command was started in when no checkout lies above it

 @example
 ```ts
 const checkout = await checkoutFolderOfThisCommand();
 ```
 */
async function checkoutFolderOfThisCommand(): Promise<string> {
  try {
    return await checkoutFolderOf({ from: cwd(), },);
  }
  catch (error) {
    if (error instanceof CheckoutNotFoundError) {
      return cwd();
    }
    throw error;
  }
}

/**
 The folder this command was started in, which finds the checkout holding the secret store.
 */
const checkoutFolder = await checkoutFolderOfThisCommand();

/**
 What this machine holds for its secret environment, read once so every command line the watch prints is masked.
 */
const secretValues = await readSecretValuesOfThisMachine({
  environment: env,
  home: env.HOME ?? homedir(),
  checkoutFolder,
},);

/**
 The masking every printed command line goes through.
 */
const masking = createSecretValueMasking({ values: secretValues.values, },);

/**
 When this run of the command started looking, which its deadline is measured from.
 */
const startedAt = Date.now();

/**
 Looks at the runs going now.

 @returns what the look found

 @example
 ```ts
 const found = await look();
 ```
 */
async function look(): Promise<OverdueLook> {
  /**
   What the runs going now look like.
   */
  const found = await lookAtPiRuns({
    runsFolder: options.runsFolder,
    units: await runningPiUnits(),
    checked: await readCheckedRuns({ file: stateFile, },),
    now: Date.now(),
    recheckMilliseconds: options.recheckSeconds * MILLISECONDS_PER_SECOND,
    ...(options.limitMinutes === undefined ? {} : { limitMinutes: options.limitMinutes, }),
    processTable: await processTable(),
    busyBars,
    maskText: masking.maskText,
  },);
  return found;
}

/**
 What this run of the command answers with.
 */
const outcome = await watchForOverdueRuns({
  look,
  now: Date.now,
  wait: async function passTime(milliseconds,) {
    // A wait that lets the event loop go empty would end the process between two looks, so this one holds it up: it is the
    // only thing pending while the runs work.
    await wait(milliseconds,);
  },
  deadline: startedAt + (options.deadlineSeconds * MILLISECONDS_PER_SECOND),
  intervalMilliseconds: options.intervalSeconds * MILLISECONDS_PER_SECOND,
  once: options.once,
},);

console.log(outcome.lines
  .join('\n',),);

// What was reported is kept only once the caller has the lines, so a process killed between the two repeats a finding on the
// next look rather than losing it. A limit the caller set acknowledges nothing, so the recheck interval stays as it was.
if ((outcome.acknowledged !== undefined) && (options.limitMinutes === undefined)) {
  await writeCheckedRuns({
    file: stateFile,
    checked: outcome.acknowledged,
  },);
}
