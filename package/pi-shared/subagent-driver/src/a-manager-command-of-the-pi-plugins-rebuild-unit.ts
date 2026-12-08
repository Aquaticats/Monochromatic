/**
 The manager commands and questions more than one step of the rebuild unit asks: the run whose failure has to say what it left
 standing, the clearing of the service's last run, the question that names the units the manager holds, the wait for it to let go of
 them, and the words a person reads when it will not.

 Every one of them is reload-free: the manager reads a unit file when it first loads the unit, so a file written while the manager
 holds an older copy of that unit is read only after a reload, and the steps here make it let go instead (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
 Nothing this module runs is `daemon-reload`.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import { complaintOf, } from './reading-the-main-checkout-before-a-refresh.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import { SERVICE_UNIT_NAME, } from './the-pi-plugins-rebuild-unit.ts';
import type { UnitReport, } from './the-steps-of-the-pi-plugins-rebuild-unit.ts';
import {
  type LingeringAnswer,
  whenTheManagerNextReadsItsUnitFiles,
} from './when-the-manager-next-reads-its-unit-files.ts';

/**
 How long one manager command of a step may take, which is the bound `run-command.ts` ships for a question of the machine.
 */
export const COMMAND_MILLISECONDS = 60_000;

/**
 How long a wait for the manager to let go of a unit it holds may take.

 Measured in a container whose user manager was its own on 2026-11-30: after the path unit was stopped and the service's last run was
 cleared, the manager listed neither unit at the first question, 68 to 152 ms after the stop
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
 Five seconds is that delay many times over, so a manager busy with other work fits, and a copy that is still held after it is one no
 wait of a few seconds will free: a service run that is going takes as long as its own bound, which the service's
 `TimeoutStartSec=360s` allows.

 The wait reports rather than waiting longer, because a person is watching the terminal.
 */
export const MANAGER_LET_GO_MILLISECONDS = 5_000;

/**
 Milliseconds between two askings of the manager during that wait, which is the poll `cargo-shadow` uses for a group it asks about.
 */
export const MANAGER_LOOK_AGAIN_MILLISECONDS = 100;

/**
 The record of what a reload of this workstation's user manager did on 2026-11-12, which every sentence that offers a person the
 reload cites.
 */
export const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

/**
 What the manager answered about the units it holds, and the lines it named them in.
 */
export type HeldUnits = {
  /**
   What the question answered.
   */
  readonly answered: CommandOutput;

  /**
   One line per unit the manager holds, which is empty when it holds none of them.
   */
  readonly lines: readonly string[];
};

/**
 Runs one manager command, and reports what a failed step leaves standing.

 The units are written before the verification, the unhold and the enable, so a failure at any of those leaves the files in place and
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
 const answered = await runOrExplain({ program: 'systemctl', words: ['--user', 'enable', '--now', 'x.path'], step: 'the enable of x.path', state: 'the units are written', run, report, },);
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
 What a person reads when an install stopped the watch and the manager kept the copies it had read, which no step of that install can make
 it replace without a reload.

 The watch is started again before this is printed, with the words the manager holds, so the sentence says that the machine is no worse
 than it was found, which words a move of main runs, and when the file the install wrote is read: at the manager's next read of its unit
 files, whose moment depends on whether the account lingers, or after a reload the person runs. It is one sentence, because it is the
 answer to one question: what stands now, and when does the file count.

 @param heldLines - the manager's own lines for the units it kept

 @param lingering - what the login manager answered about whether the account lingers, which decides whether a login reads the files
 again or only a boot does

 @returns the sentence, for one report line

 @example
 ```ts
 report(theWatchRunsWithTheOlderWords({ heldLines: stillHeld.lines, lingering: 'no', },),);
 ```
 */
export function theWatchRunsWithTheOlderWords({
  heldLines,
  lingering,
}: {
  readonly heldLines: readonly string[];
  readonly lingering: LingeringAnswer;
},): string {
  return 'the watch runs again, with the OLDER words the manager holds as it read them'
    + ` (${heldLines.join(' | ',)}), so a move of main still starts a rebuild and the file this install wrote is read when the`
    + ` manager next reads its unit files, which is ${whenTheManagerNextReadsItsUnitFiles({ lingering, },)}, or after a reload a`
    + ` person runs with \`systemctl --user daemon-reload\` (${RELOAD_RECORD_PATH}).`;
}

/**
 Clears the state of the service's last run, which a manager keeps for a failed unit and which holds that unit loaded until it is
 cleared; `--check` reads the same state as the unit's own.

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

/**
 The units the manager holds as it read them, from `systemctl --user list-units`.

 `list-units` is the one question about a unit that does not load it, and that is what makes it the right question here: `show` and
 `is-active` load a unit whose file exists, and the copy they make is written in the run that asks, so they answer `loaded` whatever the
 manager held before. Measured in a container whose user manager was its own on 2026-11-30: `list-units` named the units the manager
 held and nothing else, `show --property=LoadState` answered `loaded` for a unit the manager held nothing of, and `list-units` named
 none of it after that question had ended (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 @param unitNames - the units to ask about, named exactly, which `list-units` matches as patterns

 @param run - how a command is run

 @returns what the question answered, and the lines naming the units the manager holds

 @example
 ```ts
 const held = await heldUnits({ unitNames: ['x.path', 'x.service'], run, },);
 ```
 */
export async function heldUnits({
  unitNames,
  run,
}: {
  readonly unitNames: readonly string[];
  readonly run: RunCommand;
},): Promise<HeldUnits> {
  /**
   What the question answered.
   */
  const answered = await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'list-units',
      '--all',
      '--no-pager',
      '--no-legend',
      '--plain',
      ...unitNames,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  return {
    answered,
    lines: answered.stdout
      .split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .filter(function holdsSomething(line: string,): boolean {
        return line.length > 0;
      },),
  };
}

/**
 Waits, bounded, until the manager holds none of these units, which is the state in which the unit files it is given at that moment are
 the ones it reads when it next loads the unit.

 A manager that cannot answer ends the wait with its lines empty and its answer kept, so the caller reports the question rather than the
 absence.

 @param unitNames - the units to wait for

 @param run - how a command is run

 @returns the last answer, whose lines are empty when the manager let go of every unit named

 @example
 ```ts
 const held = await waitForTheManagerToLetGo({ unitNames: [PATH_UNIT_NAME, SERVICE_UNIT_NAME], run, },);
 ```
 */
export async function waitForTheManagerToLetGo({
  unitNames,
  run,
}: {
  readonly unitNames: readonly string[];
  readonly run: RunCommand;
},): Promise<HeldUnits> {
  /**
   When the wait began, which is what the bound is measured from.
   */
  const began = performance.now();
  for (;;) {
    /**
     What the manager holds now.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one look, then one wait, then the next look is what a bound on a manager's hold is; a promise per look would ask again and again while the manager is busy with one answer; see doc/lint/sequential-awaits.md
    const held = await heldUnits({
      unitNames,
      run,
    },);
    /**
     The lines the manager listed, and what its answer was.
     */
    const {
      lines,
      answered,
    } = held;
    if ((answered.status !== 0) || (lines.length === 0)) {
      return held;
    }
    if ((performance.now() - began) > MANAGER_LET_GO_MILLISECONDS) {
      return held;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two looks is the bound itself, not work that another look could share; see doc/lint/sequential-awaits.md
    await wait(MANAGER_LOOK_AGAIN_MILLISECONDS,);
  }
}

/**
 What a person reads when the manager still holds these units as it read them after the steps that make the install's files the ones it
 reads, which is the state the removal ends in: the files are gone and the copies it holds are what the manager's next read of its
 files reads again.

 It names the units as the manager itself lists them, then the two steps that reach a state in which the manager reads the files: the wait
 ending by itself (a service run that is going ends at its own bound) or the person's own reload. The reload is named as theirs and not
 asked for, with what it did on this workstation once.

 @param heldLines - the manager's own lines for the units it holds

 @returns the sentence, for one report line

 @example
 ```ts
 report(theManagerStillHoldsThese({ heldLines: held.lines, },),);
 ```
 */
export function theManagerStillHoldsThese({ heldLines, }: {
  readonly heldLines: readonly string[];
},): string {
  return `the manager still holds ${heldLines.length === 1 ? 'one unit' : `${String(heldLines.length,)} units`} as it read`
    + ` ${heldLines.length === 1 ? 'it' : 'them'}, so it runs those words and not the ones this install wrote: `
    + `${heldLines.join(' | ',)}. Nothing this command runs makes it read a file it has already loaded. Two steps reach that state,`
    + ' and each is yours: run this install again once whatever holds them has ended (a service run that is going keeps its unit'
    + ` loaded until it ends), or ask the manager to reload its unit files yourself with \`systemctl --user daemon-reload\`. On this`
    + ' workstation a reload of that manager once took 139770 ms, the manager\'s own reload operation timed out, and the graphical'
    + ` session ended with every application in it (${RELOAD_RECORD_PATH}), so the reload is a step you take, never one this command`
    + ' runs.';
}
