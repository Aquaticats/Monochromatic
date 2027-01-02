/**
 Two of the three steps a person takes with the two units: writing them and starting the path unit, and stopping and removing them.
 `checking-the-pi-plugins-rebuild-unit.ts` holds the third, `the-pi-plugins-rebuild-unit.ts` the names and the rendered text, and
 `install-the-pi-plugins-rebuild-unit.ts` the command a person runs.

 None of the three asks the manager to reload. A manager reads a unit file when it first loads that unit, so an install into a manager
 that holds nothing of these units needs no reload at all, and one into a manager that holds an older copy makes it let go of that copy
 first. A manager that will not let go, because another loaded unit still references the copy, is one no step of an install can make read
 the new files: the install then starts the watch again with the words that manager holds and says so in one sentence, rather than leaving
 the account with the watch it stopped (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 @module
 */

import {
  COMMAND_MILLISECONDS,
  type HeldUnits,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theLingeringAnswerOf,
  theManagerStillHoldsThese,
  theOlderWordsSentence,
  waitForTheManagerToLetGo,
  writeFileOnlyWhenItDiffers,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { complaintOf, } from './reading-the-main-checkout-before-a-refresh.ts';
import type { RunCommand, } from './run-command.ts';
import type {
  RemovalStep,
  UnitReport,
  UnitStep,
} from './what-a-step-of-the-pi-plugins-rebuild-unit-is-given.ts';
import {
  INSTALL_COMMAND,
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';

//region What each step is given

export type {
  RemovalStep,
  UnitReport,
  UnitStep,
} from './what-a-step-of-the-pi-plugins-rebuild-unit-is-given.ts';
export { checkTheUnits, } from './checking-the-pi-plugins-rebuild-unit.ts';
export type { CheckStep, } from './checking-the-pi-plugins-rebuild-unit.ts';

//endregion

//region The install and the removal

/**
 Clears the state of the service's last run, stops the watch, and waits, bounded, until the manager holds none of these units, so that
 the files it was given are the ones it reads at the next load of either unit.

 A manager that already holds a copy of a unit runs the words it read, whatever the file says now, and these steps are what make it let
 go without a reload of the whole manager
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 @param held - what the manager held before any of these steps

 @param unitNames - the units the manager has to let go of

 @param run - how a command is run

 @returns what the manager still holds when the wait ran out, which is what it held before these steps when it held nothing

 @example
 ```ts
 const stillHeld = await letGoOfAnyCopyTheManagerHolds({ held, unitNames: [PATH_UNIT_NAME, SERVICE_UNIT_NAME], run, },);
 ```
 */
async function letGoOfAnyCopyTheManagerHolds({
  held,
  unitNames,
  run,
}: {
  readonly held: HeldUnits;
  readonly unitNames: readonly string[];
  readonly run: RunCommand;
},): Promise<HeldUnits> {
  /**
   The lines the manager listed for the units it held.
   */
  const { lines, } = held;
  if (lines.length === 0) {
    return held;
  }
  // The state of a service's last run keeps its unit loaded, and so does a run that is going: clearing the first and stopping the
  // watch is what lets the manager unload both units by itself, which is the state in which it reads the files again.
  await resetTheLastRun({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  // The stop's own answer is not read: a manager that holds the service alone has no path unit to stop and says so, and what matters
  // is whether it lists either unit afterwards, which the wait asks.
  await stopTheUnit({
    run,
    unitName: PATH_UNIT_NAME,
  },);
  return await waitForTheManagerToLetGo({
    unitNames,
    run,
  },);
}

/**
 Writes both units, makes the manager let go of any copy of them it holds, and starts the path unit.

 Nothing here reloads the manager: a manager that holds nothing of these units reads the files as they were just written, and one that
 holds an older copy is asked to let go of it, which no reload is needed for either. A manager that will not let go is one where another
 loaded unit references the copy it holds, and no step of this command can make it read the files again: the watch is then started again,
 with the words the manager holds, and the report says what runs and when the files are read. The watch a person had is never left
 stopped.

 @param unitDirectory - the folder the account's units are written into

 @param units - the text of each unit, by its name

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the path unit was enabled and started on the words of the files this command wrote, and one when a step failed or
 the manager still runs an older copy, after the report said what runs and when the files are read

 @throws Error when a unit file cannot be read or written

 @example
 ```ts
 process.exitCode = await installTheUnits({ unitDirectory, units, run, report, },);
 ```
 */
export async function installTheUnits({
  unitDirectory,
  units,
  run,
  report,
}: UnitStep,): Promise<number> {
  await mkdir(
    unitDirectory,
    { recursive: true, },
  );
  /**
   The two files' paths, in the order the units are verified.
   */
  const files = [...units.keys(),].map(function pathOf(unitName,) {
    return join(
      unitDirectory,
      unitName,
    );
  },);
  await Promise.all([...units,].map(async function writeOne([unitName, text,]: readonly [
    string,
    string
  ],) {
    await writeFileOnlyWhenItDiffers({
      path: join(
        unitDirectory,
        unitName,
      ),
      text,
    },);
  },),);
  /**
   What a failure before the manager is asked to change anything leaves standing: the files are written, and no unit of the account was
   started or stopped, so the watch is the one this install found.
   */
  const state = `the units are written in ${unitDirectory} and no unit was started or stopped`;
  /**
   Whether the manager found the two units usable.
   */
  const verified = await runOrExplain({
    program: 'systemd-analyze',
    words: [
      '--user',
      'verify',
      ...files,
    ],
    step: 'the unit verification',
    state,
    run,
    report,
  },);
  if (verified.status !== 0) {
    return 1;
  }
  /**
   The units the manager holds before this install, which are the copies it read before the files were written: a unit it holds at all
   is one it will run as it read it, and a unit it holds nothing of is read from the file when it is next needed.
   */
  const held = await heldUnits({
    unitNames: [...units.keys(),],
    run,
  },);
  /**
   What the manager's answer about the units it holds was.
   */
  const { answered: heldAnswer, } = held;
  if (heldAnswer.status !== 0) {
    report(`the question which units the manager holds failed, so ${state}: ${complaintOf({ answered: heldAnswer, },)}`,);
    return 1;
  }
  /**
   What the manager still holds once it was asked to let go of it, which is empty when it let go of everything.
   */
  const stillHeld = await letGoOfAnyCopyTheManagerHolds({
    held,
    unitNames: [...units.keys(),],
    run,
  },);
  /**
   The lines the manager still listed for the units it holds.
   */
  const stillHeldLines = stillHeld.lines;
  // A manager that still holds an older copy runs those words, so an enable here would start a watch whose next move runs what the
  // manager read rather than what this install wrote, and no step of this command makes it read a file it already holds. What this
  // command can do is give the person back the watch it stopped: the start runs the words the manager holds, and the report says in one
  // sentence which words those are and when the files are read, so the machine is never worse than this install found it.
  if (stillHeldLines.length > 0) {
    // The question of whether the account lingers is asked before the watch is started again, so that the start stays the last thing
    // this step asks the manager for: a machine a person leaves has the watch running.
    /**
     Whether the account lingers, which is what decides whether a login reads the files again or only a boot does.
     */
    const lingering = await theLingeringAnswerOf({ run, },);
    if ((await runOrExplain({
      program: 'systemctl',
      words: [
        '--user',
        '--no-ask-password',
        'start',
        PATH_UNIT_NAME,
      ],
      step: `the start of ${PATH_UNIT_NAME} with the words the manager holds`,
      state: `the watch is stopped and the manager runs the words it read before this install wrote the files, so no move of main`
        + ' starts a rebuild until you start it',
      run,
      report,
    },)).status !== 0) {
      return 1;
    }
    report(
      theOlderWordsSentence({
        runs: {
          now: 'the watch runs again, with the OLDER words the manager holds as it read them',
          consequence: 'a move of main still starts a rebuild',
          written: 'the file this install wrote is read',
        },
        heldLines: stillHeldLines,
        lingering,
      },),
    );
    return 1;
  }
  // The enable writes the symlink a new manager reads with every other unit file, and starts the path unit for this session; `--no-reload`
  // is what keeps it from reloading the manager to hear about the symlink it just wrote.
  //
  // The watch is stopped here in every case: the manager either held no unit at all, which no running watch is, or it was stopped and
  // the wait saw it go. So a refusal of this one command leaves a machine with a stopped watch, and the line says what stands and the
  // one command that starts it again, whether the enable or its `--now` was what the manager refused.
  if ((await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'enable',
      '--no-reload',
      '--now',
      PATH_UNIT_NAME,
    ],
    step: `the enable of ${PATH_UNIT_NAME}`,
    state: `the units are written in ${unitDirectory} and ${PATH_UNIT_NAME} is stopped, so no move of main starts a rebuild until`
      + ` you start it with \`systemctl --user start ${PATH_UNIT_NAME}\``,
    run,
    report,
  },)).status !== 0) {
    return 1;
  }
  report(
    `installed ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} in ${unitDirectory}, and enabled and started ${PATH_UNIT_NAME}:`
      + ' every move of main in that checkout now starts the rebuild, whose lines are in the journal',
  );
  return 0;
}

/**
 Stops and removes both units, and says what stands when it is done.

 A running rebuild is left to finish: it is a pass a person asked for by moving `main`, and stopping it halfway is what leaves a bundle
 half written for the plugins whose build does not rename it into place. Its unit is a copy the manager read, though, and the report says
 so when the manager still holds it, because that copy is what the next install meets.

 @param unitDirectory - the folder the account's units are removed from

 @param unitNames - the names of the two units to remove

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the files are gone and the manager let go of both units, and one when a step failed or it still holds one of them,
 after the report said so

 @example
 ```ts
 process.exitCode = await removeTheUnits({ unitDirectory, unitNames: [PATH_UNIT_NAME,], run, report, },);
 ```
 */
export async function removeTheUnits({
  unitDirectory,
  unitNames,
  run,
  report,
}: RemovalStep,): Promise<number> {
  /**
   What the manager says the path unit's enablement is, which a unit that was never installed answers with `not-found`.
   */
  const enabled = await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'is-enabled',
      PATH_UNIT_NAME,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  /**
   The one word of that answer.
   */
  const enabledWord = enabled.stdout
    .trim();
  /**
   Whether the manager answered about a unit file that is there, which is the only case a disable has anything to undo.
   */
  const enabledSomewhere = (enabled.status === 0) || (enabledWord === 'disabled');
  // The state of a service's last run keeps its unit loaded, and a unit the manager holds is a copy it will not read again: clearing
  // that state and the enablement is what lets it unload both units by itself.
  await resetTheLastRun({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  /**
   What the manager answered about disabling the path unit, which a unit that was never installed answers with a refusal and no unit file
   to disable; the files are removed either way, because a watch that refused to stop is no reason to leave them behind.
   */
  const disabled = enabledSomewhere
    ? await runOrExplain({
      program: 'systemctl',
      words: [
        '--user',
        '--no-ask-password',
        'disable',
        '--no-reload',
        '--now',
        PATH_UNIT_NAME,
      ],
      step: `the disable of ${PATH_UNIT_NAME}`,
      state: 'the units are still in place',
      run,
      report,
    },)
    : undefined;
  await Promise.all(unitNames.map(async function removeOne(unitName,) {
    // A file that is not there is the state a removal wants, so the refusal of a missing path is the one this ignores.
    await rm(
      join(
        unitDirectory,
        unitName,
      ),
      { force: true, },
    );
  },),);
  /**
   What the manager holds after both files are gone, which is what a person meets until it lets go of that copy.
   */
  const stillHeld = await waitForTheManagerToLetGo({
    unitNames,
    run,
  },);
  /**
   The lines the manager still listed for the units whose files are gone.
   */
  const stillHeldLines = stillHeld.lines;
  if (stillHeldLines.length > 0) {
    report(theManagerStillHoldsThese({ heldLines: stillHeldLines, },),);
    return 1;
  }
  report(
    `removed ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} from ${unitDirectory}:`
      + ' a move of main starts no rebuild there until --install is run again',
  );
  return (disabled === undefined) || (disabled.status === 0) ? 0 : 1;
}

//endregion
