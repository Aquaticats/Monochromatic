/**
 The three steps a person takes with the two units: writing them and starting the path unit, stopping and removing them, and saying
 whether every part stands. `the-pi-plugins-rebuild-unit.ts` holds the names and the rendered text, and
 `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs.

 None of the three asks the manager to reload. A manager reads a unit file when it first loads that unit, so an install into a manager
 that holds nothing of these units needs no reload at all, and one into a manager that holds an older copy makes it let go of that copy
 first and says what it still holds when it cannot
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  complaintOf,
  textIfThere,
} from './reading-the-main-checkout-before-a-refresh.ts';
import type { RunCommand, } from './run-command.ts';
import {
  COMMAND_MILLISECONDS,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  theManagerStillHoldsThese,
  waitForTheManagerToLetGo,
} from './a-manager-command-of-the-pi-plugins-rebuild-unit.ts';
import {
  INSTALL_COMMAND,
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';

//region What one step is given

/**
 Where a step's report goes, one line at a time, which is the terminal of a person running the command.
 */
export type UnitReport = (line: string) => void;

/**
 What an install or a check is given.
 */
export type UnitStep = {
  /**
   The folder the account's units are written into.
   */
  readonly unitDirectory: string;

  /**
   The text of each unit, by its name.
   */
  readonly units: ReadonlyMap<string, string>;

  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   Where the step's lines go.
   */
  readonly report: UnitReport;
};

/**
 What a removal is given: the names of the two units, which is all a removal reads of them.
 */
export type RemovalStep = {
  /**
   The folder the account's units are removed from.
   */
  readonly unitDirectory: string;

  /**
   The names of the two units to remove.
   */
  readonly unitNames: readonly string[];
  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   Where the step's lines go.
   */
  readonly report: UnitReport;
};

/**
 One question a check asks the manager, with the one word that answers it and the step that mends it otherwise.
 */
type AskedQuestion = {
  /**
   The words of the question, without the `--user` and `--no-ask-password` every one of them carries.
   */
  readonly words: readonly string[];

  /**
   The one word the answer must be for the part to stand.
   */
  readonly good: string;

  /**
   What does not stand, in the words the report uses.
   */
  readonly what: string;

  /**
   The step that mends it, in the words a person types.
   */
  readonly mend: string;
};

/**
 What a check is given, on top of what an install is.
 */
export type CheckStep = UnitStep & {
  /**
   The file the path unit watches, which has to be there for a move to start anything.
   */
  readonly reflog: string;

  /**
   The program the service runs, which has to be there for a run of it to do anything.
   */
  readonly program: string;
};

//endregion

//region The three steps

/**
 Writes both units, makes the manager let go of any copy of them it holds, and starts the path unit.

 Nothing here reloads the manager: a manager that holds nothing of these units reads the files as they were just written, and one that
 holds an older copy is asked to let go of it, which no reload is needed for either. What it holds when it will not let go is a run of
 its own that is going, and the report then names the two steps a person can take.

 @param unitDirectory - the folder the account's units are written into

 @param units - the text of each unit, by its name

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the path unit was enabled and started, and one when a step failed or the manager still holds an older copy, after
 the report named what it left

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
    await writeFile(
      join(
        unitDirectory,
        unitName,
      ),
      text,
    );
  },),);
  /**
   What a failure at any of the steps below leaves standing.
   */
  const state = `the units are written in ${unitDirectory} and ${PATH_UNIT_NAME} is not enabled`;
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
  if (held.answered.status !== 0) {
    report(`the question which units the manager holds failed, so ${state}: ${complaintOf({ answered: held.answered, },)}`,);
    return 1;
  }
  /**
   What the manager still holds once it was asked to let go of it, which is empty when it let go of everything.
   */
  let stillHeld = held;
  if (held.lines.length > 0) {
    // The state of a service's last run keeps its unit loaded, and so does a run that is going: clearing the first and stopping the
    // watch is what lets the manager unload both units by itself, which is the state in which it reads the files again.
    await resetTheLastRun({ run, },);
    await runOrExplain({
      program: 'systemctl',
      words: [
        '--user',
        '--no-ask-password',
        'stop',
        PATH_UNIT_NAME,
      ],
      step: `the stop of ${PATH_UNIT_NAME}, which makes the manager let go of it`,
      state,
      run,
      report,
    },);
    stillHeld = await waitForTheManagerToLetGo({
      unitNames: [...units.keys(),],
      run,
    },);
  }
  // A manager that still holds an older copy runs those words, so an enable here would start a watch whose next move runs what the
  // manager read rather than what this install wrote: the two steps that reach the file's own words are the person's, and the report
  // names them.
  if (stillHeld.lines.length > 0) {
    report(theManagerStillHoldsThese({ heldLines: stillHeld.lines, },),);
    return 1;
  }
  // The enable writes the symlink a login reads, which a new manager reads with every other unit file, and starts the path unit for
  // this session; `--no-reload` is what keeps it from reloading the manager to hear about the symlink it just wrote.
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
    state,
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
  await resetTheLastRun({ run, },);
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
  if (stillHeld.lines.length > 0) {
    report(theManagerStillHoldsThese({ heldLines: stillHeld.lines, },),);
    return 1;
  }
  report(
    `removed ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} from ${unitDirectory}:`
      + ' a move of main starts no rebuild there until --install is run again',
  );
  return (disabled === undefined) || (disabled.status === 0) ? 0 : 1;
}

/**
 Says whether every part of the rebuild on a move stands, without changing anything.

 @param unitDirectory - the folder the account's units are read from

 @param units - the text of each unit, by its name

 @param reflog - the file the path unit watches

 @param program - the program the service runs

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when both units are the ones this checkout renders now, the program and the reflog are there, the manager holds no copy
 of its own, the path unit is enabled and active, and the service's last run succeeded; one otherwise, after the report named each part
 that does not stand and the step that mends it

 @throws Error when a unit file cannot be read

 @example
 ```ts
 process.exitCode = await checkTheUnits({ unitDirectory, units, reflog, program, run, report, },);
 ```
 */
export async function checkTheUnits({
  unitDirectory,
  units,
  reflog,
  program,
  run,
  report,
}: CheckStep,): Promise<number> {
  /**
   The units the manager holds, asked before any other question about them: every other question loads the file on disk into the manager,
   and a unit loaded by this check is one the manager then holds, so this answer is about what it held before this run began. What is done
   with it is the one thing the check can say: see the note in the report line at the end of this step.
   */
  const held = await heldUnits({
    unitNames: [...units.keys(),],
    run,
  },);
  /**
   Each installed unit with what the file there holds, read side by side.
   */
  const installed = await Promise.all([...units,].map(async function readUnit([unitName, text,]: readonly [
    string,
    string
  ],) {
    /**
     The path the unit is installed at.
     */
    const path = join(
      unitDirectory,
      unitName,
    );
    return {
      unitName,
      text,
      path,
      there: (await textIfThere({ path, },)).text,
    };
  },),);
  /**
   Whether the program the service runs and the file it watches are there, asked side by side.
   */
  const [programThere, reflogThere,] = await Promise.all([
    textIfThere({ path: program, },),
    textIfThere({ path: reflog, },),
  ],);
  /**
   Every part that does not stand, one line each in the order a person reads them, which is what makes the exit code one.
   */
  const problems: string[] = [];
  for (const part of installed) {
    if (part.there === undefined) {
      problems.push(
        `${part.path} is not there, so ${part.unitName} is not installed: run ${INSTALL_COMMAND} from the main checkout`,
      );
      continue;
    }
    if (part.there !== part.text) {
      problems.push(
        `${part.path} is not what this checkout renders now, so it names another checkout, another interpreter, another limit, or an`
          + ` older version of this package: run ${INSTALL_COMMAND} again from the main checkout`,
      );
    }
  }
  if (programThere.text === undefined) {
    problems.push(
      `${program} is not there, so ${SERVICE_UNIT_NAME} would start a program nothing runs at each move of main:`
        + ` run ${INSTALL_COMMAND} from the main checkout, which writes the program's own path into the unit`,
    );
  }
  if (reflogThere.text === undefined) {
    problems.push(
      `${reflog} is not there, so ${PATH_UNIT_NAME} watches a path that does not exist and no move of main starts the rebuild:`
        + ' make a commit on main in that checkout, which writes the reflog, and the unit runs at the next move',
    );
  }
  /**
   The three questions the manager answers, in the order a person reads them.
   */
  const asked: readonly AskedQuestion[] = [
    {
      words: [
        'is-enabled',
        PATH_UNIT_NAME,
      ],
      good: 'enabled',
      what: `${PATH_UNIT_NAME} is not enabled, so a login starts nothing`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which enables it, starts the watch, and makes the manager read the`
        + ' files this checkout renders without asking it to reload',
    },
    {
      words: [
        'is-active',
        PATH_UNIT_NAME,
      ],
      good: 'active',
      what: `${PATH_UNIT_NAME} is not active, so no move of main starts the rebuild`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which starts the watch and makes the manager read the files this`
        + ' checkout renders without asking it to reload',
    },
    {
      words: [
        'show',
        '--property=Result',
        '--value',
        SERVICE_UNIT_NAME,
      ],
      good: 'success',
      what: `${SERVICE_UNIT_NAME}'s last run did not succeed, so the built files may not be the ones main names`,
      mend: `read what it said with journalctl --user --unit ${SERVICE_UNIT_NAME} --lines 50 and mend what it named`,
    },
  ];
  /**
   What the manager answered to each of them, asked side by side.
   */
  const answers = await Promise.all(asked.map(async function askOne(question: AskedQuestion,) {
    return {
      question,
      answered: await run({
        command: 'systemctl',
        words: [
          '--user',
          '--no-ask-password',
          ...question.words,
        ],
        timeoutMilliseconds: COMMAND_MILLISECONDS,
      },),
    };
  },),);
  for (const {
    question,
    answered,
  } of answers) {
    /**
     The one word of the answer, which is the state the question asked for.
     */
    const answeredWord = answered.stdout
      .trim();
    if (answeredWord !== question.good) {
      problems.push(`${question.what} (${answeredWord || complaintOf({ answered, },)}): ${question.mend}`);
    }
  }
  for (const line of problems) {
    report(line,);
  }
  if (problems.length > 0) {
    return 1;
  }
  report(
    `the rebuild on a move of main stands: ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} are in ${unitDirectory} as this checkout`
      + ` renders them, ${program} is there, ${reflog} is there, ${PATH_UNIT_NAME} is enabled and active, and the last run of`
      + ` ${SERVICE_UNIT_NAME} succeeded. This says nothing about which words the manager runs: it reads a unit file when it first loads`
      + ` the unit, so a unit it already holds${held.lines.length > 0 ? ` (${String(held.lines.length,)} of them here)` : ''} keeps the`
      + ' words it read until the next --install makes it let go of them',
  );
  return 0;
}

//endregion
