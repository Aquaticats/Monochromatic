#!/usr/bin/env node
/**
 `wait-for-a-github-run`: waits, bounded, for one GitHub run to be over by reading the shared list that
 `keep-the-list-of-github-runs` writes, then prints the run's line and ends with the run's outcome. See `README.md` for the
 options.

 It asks GitHub nothing while a run goes or after it succeeded. When a run ended with a conclusion other than success, its
 end asks GitHub for the run's jobs and the job logs, and prints every red check by name with its job's number and the first
 lines that say what is red. When the list's first line is older than some asks in a row should take, nobody is renewing the
 list, so this command ends with its own status and says since when nobody has written it and how to start the writer. That is
 the failure the scratch writer's disappearance left on 2026-12-26: a loop reading a list that stands still never ends.

 @module
 */

import {
  homedir,
} from 'node:os';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  DEFAULT_SECONDS_BETWEEN_ASKS,
  GITHUB_RUNS_WRITER_UNIT_NAME,
  NO_GITHUB_RUNS_LIST,
  STALE_ASKS_IN_A_ROW,
  type GithubRunsWriterStartCommand,
  defaultGithubRunsListFile,
  githubRunStateOfLine,
  githubRunsWriterStartCommandOf,
  parseGithubRunsList,
  readGithubRunsListOrNothing,
} from './github-runs-list.ts';
import { failureReportOfRun, } from './github-run-failure-report.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  type RequiredOption,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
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
 The writer-start state one wait keeps, so it tries the unit once and gives a started writer its grace.
 */
type WriterStartState = {
  /**
   Whether this wait has already asked systemd-run for the writer.
   */
  asked: boolean;

  /**
   The time until which an old list is not counted as stale again, in milliseconds since the epoch.
   */
  graceUntil: number;

  /**
   The command, built once on the first ask.
   */
  command?: GithubRunsWriterStartCommand;

  /**
   The command on one line, empty until the first ask built it.
   */
  commandLine: string;
};

/**
 The unit states systemd reports for a writer that stands already, so a refused start of the unit name is another wait's start.
 */
const STANDING_UNIT_STATES: ReadonlySet<string> = new Set([
  'active',
  'activating',
],);

/**
 Asks this account's manager whether the writer's unit stands already.

 @param unit - the writer unit's name without its type suffix

 @param timeoutMilliseconds - how long the question may take, bounded by what the wait has left

 @returns whether systemctl answered active or activating

 @example
 ```ts
 const stands = await writerUnitStands({ unit: 'keep-the-list-of-github-runs', timeoutMilliseconds: 1000 });
 ```
 */
async function writerUnitStands({
  unit,
  timeoutMilliseconds,
}: {
  readonly unit: string;
  readonly timeoutMilliseconds: number;
},): Promise<boolean> {
  /**
   What systemctl answered about the unit's state.
   */
  const asked = await runCommandWithChildProcess({
    command: 'systemctl',
    words: [
      '--user',
      'is-active',
      `${unit}.service`,
    ],
    timeoutMilliseconds,
  },);
  /**
   The state word systemctl printed, which it prints for every state whether or not it exits zero.
   */
  const firstLine = asked.stdout
    .trim()
    .split('\n',)
    .at(0);
  /**
   The state word systemctl printed, or empty text when it printed none.
   */
  const state = firstLine?.trim() ?? '';
  return STANDING_UNIT_STATES.has(state,);
}

/**
 Looks at the shared list until the run is over, the list goes stale or the deadline passes.

 When the list is absent or stale the wait starts the writer unit once, gives a started writer the same grace a stale list has
 today, and only counts the list stale again after that grace. A refusal of systemd-run is shown with its words and the command
 to type; a refusal from a guarded run's stand-in ends a stale wait at once, as it did before this command started the writer.

 @returns the status this command ends with

 @example
 ```ts
 const status = await waitForRun();
 ```
 */
async function waitForRun(): Promise<number> {
  /**
   The writer this wait may start once and the grace it grants.
   */
  const writer: WriterStartState = {
    asked: false,
    graceUntil: 0,
    commandLine: '',
  };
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
    /**
     The reason a stale list prints, empty while the list is fresh or absent.
     */
    let staleReason = '';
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
          staleReason = `the list ${file} has stopped being renewed: nobody has written it since ${list.askedAtText} (${String(ageSeconds,)} s ago, older than ${String(STALE_ASKS_IN_A_ROW,)} asks of ${String(secondsBetweenAsks,)} s)`;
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
          if (state.conclusion === 'success') return WAIT_RUN_SUCCEEDED_STATUS;
          /**
           What failed in the red run, and what GitHub did not answer.
           */
          const report = await failureReportOfRun({ runId, },);
          for (const line of report.lines) process.stdout
            .write(`${line}\n`,);
          for (const problem of report.problems) process.stderr
            .write(`${problem}\n`,);
          return WAIT_RUN_OTHER_CONCLUSION_STATUS;
        }
      }
    }
    /**
     Whether the list's first line is older than some asks in a row should take.
     */
    const stale = staleReason !== '';
    /**
     Whether the list is missing or stale, which is when the writer is asked for.
     */
    const writerNeeded = (shown === NO_GITHUB_RUNS_LIST) || stale;
    if (writerNeeded && (!writer.asked)) {
      writer.asked = true;
      writer.command ??= await githubRunsWriterStartCommandOf({
        file,
        home: env.HOME ?? homedir(),
      },);
      /**
       The built command, its program, its words and its line.
       */
      const {
        command: program,
        words: commandWords,
        text: commandLine,
      } = writer.command;
      writer.commandLine = commandLine;
      /**
       What is left before the deadline for the start itself, because the deadline counts on during it.
       */
      const leftForStart = deadline - Date.now();
      /**
       What systemd-run answered.
       */
      const started = await runCommandWithChildProcess({
        command: program,
        words: commandWords,
        timeoutMilliseconds: (leftForStart > 0) ? leftForStart : 1,
      },);
      /**
       What systemd-run printed, both streams together.
       */
      const said = `${started.stderr}${started.stdout}`.trim();
      /**
       Whether a refused start found the writer unit already standing, which systemd-run's words cannot say because they
       change with the release and the language.
       */
      const writerStands = (started.status !== 0)
        && await writerUnitStands({
          unit: GITHUB_RUNS_WRITER_UNIT_NAME,
          timeoutMilliseconds: Math.max(
            1,
            deadline - Date.now(),
          ),
        },);
      if ((started.status === 0) || writerStands) {
        writer.graceUntil = Date.now() + staleAfterMilliseconds;
        /**
         Why the writer was started, as the line names it.
         */
        const why = stale ? staleReason : `the list ${file} is absent`;
        process.stderr
          .write(`${why}; started it with ${commandLine}\n`,);
      }
      else {
        /**
         What systemd-run said, or why it never answered.
         */
        const refusal = (said !== '')
          ? said
          : (started.problem ?? `systemd-run exited with status ${String(started.status,)}`);
        /**
         Why the writer was asked for, as the refusal line names it.
         */
        const why = stale ? staleReason : `the list ${file} is absent`;
        process.stderr
          .write(`${why}; could not start ${GITHUB_RUNS_WRITER_UNIT_NAME} with ${commandLine}: ${refusal}\n`,);
        if (stale && (Date.now() < deadline)) {
          return WAIT_RUN_STALE_LIST_STATUS;
        }
      }
    }
    /**
     When this look is over, after a start that may have spent some of the wait.
     */
    const afterStart = Date.now();
    /**
     What is left before the deadline, which counts on during the start.
     */
    const left = deadline - afterStart;
    if (left <= 0) {
      process.stderr
        .write(`the deadline passed after ${String(deadlineSeconds,)} s and run ${String(runId,)} is not over: ${(runLine === NO_RUN_LINE) ? `the list ${file} holds no line for it` : runLine}\n`,);
      return WAIT_RUN_DEADLINE_STATUS;
    }
    if (stale && (afterStart >= writer.graceUntil)) {
      process.stderr
        .write(`${staleReason}; start it with ${writer.commandLine}\n`,);
      return WAIT_RUN_STALE_LIST_STATUS;
    }
    await wait(Math.min(
      periodSeconds * MILLISECONDS_PER_SECOND,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

process.exitCode = await waitForRun();
