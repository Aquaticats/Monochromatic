#!/usr/bin/env node
/**
 `wait-for-a-github-run`: waits, bounded, for one GitHub run to be over by reading the shared list that
 `keep-the-list-of-github-runs` writes, then prints the run's line and ends with the run's outcome. See `README.md` for the
 options.

 It never asks GitHub. When the list's first line is older than some asks in a row should take, nobody is renewing the list, so
 this command ends with its own status and says since when nobody has written it and how to start the writer. That is the
 failure the scratch writer's disappearance left on 2026-12-26: a loop reading a list that stands still never ends.

 @module
 */

import {
  argv,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  DEFAULT_SECONDS_BETWEEN_ASKS,
  NO_GITHUB_RUNS_LIST,
  STALE_ASKS_IN_A_ROW,
  defaultGithubRunsListFile,
  githubRunStateOfLine,
  parseGithubRunsList,
  readGithubRunsListOrNothing,
} from './github-runs-list.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  type RequiredOption,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which its usage line starts with.
 */
const COMMAND = 'wait-for-a-github-run';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} --run=<id> --deadline-seconds=<n> [--file=<file>] [--period-seconds=<n>] [--seconds-between-asks=<n>]`;

/**
 The status this command ends with when the run completed with success.
 */
export const WAIT_RUN_SUCCEEDED_STATUS: number = 0;

/**
 The status this command ends with when the run completed with another conclusion.
 */
export const WAIT_RUN_OTHER_CONCLUSION_STATUS: number = 1;

/**
 The status this command ends with when the list has stopped being renewed.
 */
export const WAIT_RUN_STALE_LIST_STATUS: number = 2;

/**
 The status this command ends with when the deadline passes before the run is over.
 */
export const WAIT_RUN_DEADLINE_STATUS: number = 3;

/**
 Seconds between two looks at the list when the caller names another none.
 */
const DEFAULT_PERIOD_SECONDS: number = 5;

/**
 The absence of a line for the run in the list yet.
 */
const NO_RUN_LINE: unique symbol = Symbol('the shared GitHub runs list holds no line for this run yet');

/**
 A command line this command cannot use.
 */
export class WaitGithubRunOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WaitGithubRunOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw waitGithubRunOptionsErrorOf('--run needs a value',);
 ```
 */
function waitGithubRunOptionsErrorOf(message: string,): Error {
  return new WaitGithubRunOptionsError(message,);
}

/**
 Describes one option for the shared readers that refuse it.

 @param value - the option's value as the parser read it

 @param name - the option's name without its leading dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: '123', name: 'run', });
 ```
 */
function optionOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): RequiredOption {
  return {
    value,
    name,
    usage: USAGE,
    errorOf: waitGithubRunOptionsErrorOf,
  };
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    run: { type: 'string', },
    file: { type: 'string', },
    'deadline-seconds': { type: 'string', },
    'period-seconds': { type: 'string', },
    'seconds-between-asks': { type: 'string', },
  },
  usage: USAGE,
  errorOf: waitGithubRunOptionsErrorOf,
},);

/**
 The run option as the caller wrote it.
 */
const runGiven = optionIn({
  commandLine: words,
  option: '--run=',
},);

/**
 The run's number.
 */
const runId = requiredPositiveNumber(optionOf({
  value: runGiven,
  name: 'run',
},),);
if (!Number.isInteger(runId,)) {
  throw new WaitGithubRunOptionsError(`--run must be a whole run number; it was "${runGiven}".\nUsage: ${USAGE}`,);
}

/**
 The file option as the caller wrote it.
 */
const fileGiven = optionIn({
  commandLine: words,
  option: '--file=',
},);

/**
 The shared list's file.
 */
const file = (fileGiven === '')
  ? defaultGithubRunsListFile()
  : requiredText(optionOf({
    value: fileGiven,
    name: 'file',
  },),);

/**
 The deadline-seconds option as the caller wrote it.
 */
const deadlineGiven = optionIn({
  commandLine: words,
  option: '--deadline-seconds=',
},);

/**
 How long this wait may take, in seconds.
 */
const deadlineSeconds = requiredSeconds(optionOf({
  value: deadlineGiven,
  name: 'deadline-seconds',
},),);

/**
 The period-seconds option as the caller wrote it.
 */
const periodGiven = optionIn({
  commandLine: words,
  option: '--period-seconds=',
},);

/**
 How long to wait between two looks, in seconds.
 */
const periodSeconds = (periodGiven === '')
  ? DEFAULT_PERIOD_SECONDS
  : requiredSeconds(optionOf({
    value: periodGiven,
    name: 'period-seconds',
  },),);

/**
 The seconds-between-asks option as the caller wrote it.
 */
const secondsBetweenAsksGiven = optionIn({
  commandLine: words,
  option: '--seconds-between-asks=',
},);

/**
 Seconds between two asks of GitHub, which sets how old a list may be before nobody is renewing it.
 */
const secondsBetweenAsks = (secondsBetweenAsksGiven === '')
  ? DEFAULT_SECONDS_BETWEEN_ASKS
  : requiredSeconds(optionOf({
    value: secondsBetweenAsksGiven,
    name: 'seconds-between-asks',
  },),);

/**
 How old the list's first line may be before this command says nobody is renewing the list.
 */
const staleAfterMilliseconds = STALE_ASKS_IN_A_ROW
  * secondsBetweenAsks
  * MILLISECONDS_PER_SECOND;

/**
 When this wait must be over, as milliseconds since the epoch.
 */
const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);

/**
 The instruction a stale list prints, naming how to start the writer again.
 */
const START_WRITER_LINE = 'start it with systemd-run --user --unit=keep-the-list-of-github-runs'
  + ' --slice=agent-work.slice --collect --expand-environment=no --property=RuntimeMaxUSec=infinity'
  + ' --property=MemoryMax=600M --property=CPUQuota=50% --property=TasksMax=80 --property=IOWeight=1'
  + ' --setenv=HOME=~ --setenv=PATH=~/Monochromatic/.cache/chromapm-bin:/usr/bin'
  + ' --working-directory=~/Monochromatic'
  + ' node ~/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/keep-the-list-of-github-runs.mjs';

/**
 Looks at the shared list until the run is over, the list goes stale or the deadline passes.

 @returns the status this command ends with

 @example
 ```ts
 const status = await waitForRun();
 ```
 */
async function waitForRun(): Promise<number> {
  /* oxlint-disable eslint/no-await-in-loop -- one look, a wait, then the next look: the wait is what keeps this command from
     spinning on the file, and a promise per look would read it in a tight loop. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     The list as it stands right now, or nothing when nobody has written it yet.
     */
    const shown = await readGithubRunsListOrNothing({ file, },);
    /**
     When this look read the clock.
     */
    const now = Date.now();
    /**
     The run's line when the list holds it, or NO_RUN_LINE before anyone wrote it.
     */
    let runLine: string | typeof NO_RUN_LINE = NO_RUN_LINE;
    if (shown !== NO_GITHUB_RUNS_LIST) {
      /**
       The list's header and lines.
       */
      const list = parseGithubRunsList({ shown, },);
      if (list.askedAtMilliseconds !== undefined) {
        /**
         How long ago the list's first line was written.
         */
        const age = now - list.askedAtMilliseconds;
        if (age > staleAfterMilliseconds) {
          /**
           How many seconds old the list is, rounded to a whole second.
           */
          const ageSeconds = Math.round(age / MILLISECONDS_PER_SECOND,);
          process.stderr
            .write(`the list ${file} has stopped being renewed: nobody has written it since ${list.askedAtText} (${String(ageSeconds,)} s ago, older than ${String(STALE_ASKS_IN_A_ROW,)} asks of ${String(secondsBetweenAsks,)} s); ${START_WRITER_LINE}\n`,);
          return WAIT_RUN_STALE_LIST_STATUS;
        }
      }
      /**
       The run's line as the list holds it, when it holds one.
       */
      const foundLine = list.runs
        .get(runId,);
      if (foundLine !== undefined) {
        runLine = foundLine;
      }
      if (runLine !== NO_RUN_LINE) {
        /**
         The run's own status and conclusion.
         */
        const state = githubRunStateOfLine({ line: runLine, },);
        if (state.status === 'completed') {
          process.stdout
            .write(`${runLine}\n`,);
          return (state.conclusion === 'success') ? WAIT_RUN_SUCCEEDED_STATUS : WAIT_RUN_OTHER_CONCLUSION_STATUS;
        }
      }
    }
    /**
     What is left before the deadline.
     */
    const left = deadline - now;
    if (left <= 0) {
      process.stderr
        .write(`the deadline passed after ${String(deadlineSeconds,)} s and run ${String(runId,)} is not over: ${(runLine === NO_RUN_LINE) ? `the list ${file} holds no line for it` : runLine}\n`,);
      return WAIT_RUN_DEADLINE_STATUS;
    }
    await wait(Math.min(
      periodSeconds * MILLISECONDS_PER_SECOND,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

process.exitCode = await waitForRun();
