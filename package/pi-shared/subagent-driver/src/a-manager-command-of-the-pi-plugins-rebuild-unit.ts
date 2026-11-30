/**
 The two manager commands more than one step of the rebuild unit runs: one whose failure has to say what it left standing, and the
 clearing of the service's last run.

 @module
 */

import { complaintOf, } from './reading-the-main-checkout-before-a-refresh.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import { SERVICE_UNIT_NAME, } from './the-pi-plugins-rebuild-unit.ts';
import type { UnitReport, } from './the-steps-of-the-pi-plugins-rebuild-unit.ts';

/**
 How long one manager command of a step may take, which is the bound `run-command.ts` ships for a question of the machine.
 */
export const COMMAND_MILLISECONDS = 60_000;

/**
 Runs one manager command, and reports what a failed step leaves standing.

 The units are written before the verification, the reload and the enable, so a failure at any of those leaves the files in place and
 the path unit not enabled; a report that says only that a command failed leaves a person with units they cannot see and no step to
 take, so each report names both.

 @param program - the manager's program, which a case stands in for

 @param words - its words, in the order a person would type them

 @param step - the step's name, in the words the report uses

 @param state - what a failure at this step leaves standing

 @param run - how a command is run

 @param report - where a failed step's line goes

 @returns what the command answered

 @example
 ```ts
 const answered = await runOrExplain({ program: 'systemctl', words: ['--user', 'daemon-reload'], step: 'the reload', state: 'the units are written', run, report, },);
 ```
 */
export async function runOrExplain({
  program,
  words,
  step,
  state,
  run,
  report,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly step: string;
  readonly state: string;
  readonly run: RunCommand;
  readonly report: UnitReport;
},): Promise<CommandOutput> {
  /**
   What the command answered.
   */
  const answered = await run({
    command: program,
    words: [...words,],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  if (answered.status !== 0) {
    report(`${step} failed, so ${state}: ${complaintOf({ answered, },)}`,);
  }
  return answered;
}

/**
 Clears the state of the service's last run, which a manager keeps for a unit it has since unloaded and which `--check` reads as the
 unit's own.

 A unit the manager does not hold refuses this with `not loaded`, which is the one refusal this ignores: the state it would clear is not
 there either.

 @param run - how a command is run

 @example
 ```ts
 await resetTheLastRun({ run, },);
 ```
 */
export async function resetTheLastRun({ run, }: { readonly run: RunCommand },): Promise<void> {
  await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'reset-failed',
      SERVICE_UNIT_NAME,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
}
