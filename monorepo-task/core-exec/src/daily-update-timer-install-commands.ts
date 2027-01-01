/**
 The commands the daily update timer install asks the user manager, the runner a real install uses, and the sentences a failed step and
 the older manager copy print. None of them reloads the manager
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 @module
 */

import {
  COMMAND_MILLISECONDS,
  type CommandOutput,
  type RunCommand,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import spawn, { SubprocessError, } from 'nano-spawn';
import dedent from 'string-dedent';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
} from './daily-update-timer-install-units.ts';

/**
 Writes one report line to standard error, where a person running the install reads it.

 @param text - the report, without its newline
 */
export type InstallReport = (text: string,) => void;

/**
 Asks the machine one question, which a control answers itself instead.

 Every command of the install goes through a runner of this shape, so a control can record what was asked and answer without asking a
 service manager anything.
 */
export type InstallCommandRunner = RunCommand;

/**
 The runner a real install uses: nano-spawn with its output captured and each command bounded, so a manager that never answers does not
 hold the install forever.

 @param command - program name, resolved on `PATH`

 @param words - its arguments, one per array entry

 @param timeoutMilliseconds - how long it may take, which the shared bound supplies when the caller names none

 @param folder - the folder it runs in, which this process's own when absent

 @returns its status and both streams

 @example
 ```ts
 const answered = await runCheckingCommand({ command: 'systemctl', words: ['--user', 'list-units',], },);
 ```
 */
export async function runCheckingCommand({
  command,
  words,
  timeoutMilliseconds = COMMAND_MILLISECONDS,
  folder,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly timeoutMilliseconds?: number;
  readonly folder?: string;
},): Promise<CommandOutput> {
  try {
    /**
     What the command printed when it succeeded.
     */
    const result = await spawn(
      command,
      [...words,],
      {
        stdin: 'ignore',
        timeout: timeoutMilliseconds,
        ...(folder === undefined ? {} : { cwd: folder, }),
      },
    );
    return {
      status: 0,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    if (error instanceof SubprocessError) {
      return {
        status: error.exitCode ?? (-1),
        stdout: error.stdout,
        stderr: error.stderr,
      };
    }
    return {
      status: -1,
      stdout: '',
      stderr: caughtValueText(error,),
    };
  }
}

/**
 Says what a failed step before any manager command leaves behind: the units are written and no unit was started or stopped, so the timer
 is the one the install found.

 @param unitDirectory - the unit folder the files were written to

 @param step - the step that failed, in the words the report uses

 @param failure - that step's own failure text

 @returns the report, ready for standard error

 @example
 ```ts
 installFailureReport({ unitDirectory: '/u', step: 'the unit verification', failure: 'exited 1' });
 ```
 */
export function installFailureReport({
  unitDirectory,
  step,
  failure,
}: {
  readonly unitDirectory: string;
  readonly step: string;
  readonly failure: string;
},): string {
  return dedent`
    The daily update's units are written in ${unitDirectory}, and no unit was started or stopped, so the timer is as it was found, because ${step} failed.
    ${failure}
    To install and enable the timer when it is off: ${TIMER_ENABLE_COMMAND}
  `;
}

/**
 The manager's words for starting the timer again with the copy it holds.

 @param run - the runner that runs the command

 @returns what the manager answered

 @example
 ```ts
 const started = await startTimer({ run, },);
 ```
 */
export async function startTimer({ run, }: { readonly run: InstallCommandRunner },): Promise<CommandOutput> {
  return await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'start',
      TIMER_UNIT_NAME,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
}

/**
 Whether one of the manager's held lines names the daily update timer as active.

 A `list-units` line has the unit, its load state, its active state and its sub state before the description.

 @param heldLines - the lines the manager listed

 @returns whether the timer was active before the install touched it

 @example
 ```ts
 timerWasActive({ heldLines: ['toolchain-daily-update.timer loaded active waiting Daily update'], }); // true
 ```
 */
export function timerWasActive({ heldLines, }: { readonly heldLines: readonly string[] },): boolean {
  return heldLines.some(function listsAnActiveTimer(line: string,): boolean {
    /**
     The words of one `list-units` line, without the empty runs a padded column leaves.
     */
    const words = line.trim()
      .split(' ',)
      .filter(function holdsAWord(word: string,): boolean {
        return word !== '';
      },);
    return (words[0] === TIMER_UNIT_NAME) && (words[2] === 'active');
  },);
}
