#!/usr/bin/env node

/**
 Command-line entry of `pants --no-pantsd export-codegen //:chromapm.update.daily.status`: says whether the daily update's
 timer is enabled and
 running, whether a daily update moved the toolchain lock inside the period the timer allows, and whether the service's
 last run failed, and says nothing when all of that holds. `--repository <path>` names the checkout whose history is
 read; the default is the current directory, and a linked worktree is read through its main checkout.

 The reads and the sentence live in `daily-update-state.ts`; this entry only runs the four programs through the real
 runner and prints what the sentence says.

 @example
 ```bash
 pants --no-pantsd export-codegen //:chromapm.update.daily.status
 ```
 */

import spawn from 'nano-spawn';
import { parseArgs, } from 'node:util';

import { mainCheckoutOf, } from './daily-update-state-checkout.ts';
import { dailyUpdateNotice, } from './daily-update-state-notice.ts';
import { readDailyUpdateState, } from './daily-update-state-reads.ts';
import {
  type ProgramAnswer,
  READ_TIMEOUT_MS,
} from './daily-update-state.ts';

//region The real runner: one bounded program at a time

/**
 Reads a failed child's own output, whatever the runner threw.

 @param error - the value the runner rejected with

 @returns the child's standard output and standard error, or the error's text when it carries neither
 */
function failureTextOf(error: unknown,): {
  readonly stdout: string;
  readonly stderr: string;
} {
  if (((typeof error) === 'object') && (error !== null)) {
    /**
     What the child printed on standard output, when the failure carries it.
     */
    const stdout = ('stdout' in error) && ((typeof error.stdout) === 'string') ? error.stdout : '';
    /**
     What the child printed on standard error, when the failure carries it.
     */
    const stderr = ('stderr' in error) && ((typeof error.stderr) === 'string') ? error.stderr : '';
    if ((stdout !== '') || (stderr !== ''))
      return {
        stdout,
        stderr,
      };
  }
  return {
    stdout: '',
    stderr: String(error,),
  };
}

/**
 Runs one program, bounded by {@link READ_TIMEOUT_MS}, and never throws.

 @param program - program name, resolved on `PATH`

 @param args - its arguments, one per array entry

 @returns what the program printed, with whether it succeeded
 */
async function runBounded({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<ProgramAnswer> {
  try {
    /**
     The child's own output, when it exits successfully.
     */
    const result = await spawn(
      program,
      [...args,],
      { timeout: READ_TIMEOUT_MS, },
    );
    return {
      succeeded: true,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    /**
     What the child printed, read off the failure the runner threw.
     */
    const failure = failureTextOf(error,);
    return {
      succeeded: false,
      stdout: failure.stdout,
      stderr: failure.stderr,
    };
  }
}

//endregion

/**
 Prints the daily update's state, and nothing when every state holds.

 @param argv - command-line arguments after the program name

 @returns the process exit code, always 0: this is a report, not a gate

 @example
 ```ts
 process.exitCode = await main(process.argv.slice(2));
 ```
 */
export async function main(argv: readonly string[],): Promise<number> {
  /**
   The parsed command line, whose only option is the checkout to read.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: { repository: { type: 'string', }, },
    strict: true,
  },);
  /**
   The main checkout whose history is read, which a worktree is walked through to.
   */
  const repository = await mainCheckoutOf({ start: values.repository ?? process.cwd(), },);
  /**
   Everything the three reads gave.
   */
  const state = await readDailyUpdateState({
    run: runBounded,
    repository,
    now: new Date(),
  },);
  /**
   The sentence, empty when both states hold.
   */
  const notice = dailyUpdateNotice(state,);
  if (notice !== '')
    process.stdout
      .write(`${notice}\n`,);
  return 0;
}

process.exitCode = await main(process.argv
  .slice(2,),);
