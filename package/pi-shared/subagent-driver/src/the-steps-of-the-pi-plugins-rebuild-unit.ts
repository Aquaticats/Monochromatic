/**
 The three steps a person takes with the two units: writing them and starting the path unit, stopping and removing them, and saying
 whether every part stands. `the-pi-plugins-rebuild-unit.ts` holds the names and the rendered text, and
 `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { complaintOf, } from './reading-the-main-checkout-before-a-refresh.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import {
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';

//region What one step is given

/**
 Where a step's report goes, one line at a time, which is the terminal of a person running the command.
 */
export type UnitReport = (line: string) => void;

/**
 How long one manager command of a step may take, which is the bound `run-command.ts` ships for a question of the machine.
 */
const COMMAND_MILLISECONDS = 60_000;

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

//region Running one manager command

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
async function runOrExplain({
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

//endregion

//region The three steps

/**
 Writes both units and starts the path unit, and says what stands when it is done.

 @param unitDirectory - the folder the account's units are written into

 @param units - the text of each unit, by its name

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when every step succeeded, and one when one failed, after the report named what it left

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
   The two files' paths, in the order the units are checked.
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
   What a failure at any of the three steps below leaves standing.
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
  if ((await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'daemon-reload',
    ],
    step: 'the reload of the unit files',
    state,
    run,
    report,
  },)).status !== 0) {
    return 1;
  }
  if ((await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'enable',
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
 half written for the plugins whose build does not rename it into place.

 @param unitDirectory - the folder the account's units are removed from

 @param unitNames - the names of the two units to remove

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the files are gone, and one when the manager refused to stop the path unit, after the report said so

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
   What the manager answered about disabling the path unit, which a unit that was never enabled answers with a refusal and no unit.
   */
  const disabled = await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'disable',
      '--now',
      PATH_UNIT_NAME,
    ],
    step: `the disable of ${PATH_UNIT_NAME}`,
    state: 'the units are still in place',
    run,
    report,
  },);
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
  await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'daemon-reload',
    ],
    step: 'the reload of the unit files',
    state: `the two unit files are removed from ${unitDirectory} and the manager still holds the ones it read`,
    run,
    report,
  },);
  report(
    `removed ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} from ${unitDirectory}:`
      + ' a move of main starts no rebuild there until --install is run again',
  );
  return (disabled.status === 0) ? 0 : 1;
}

/**
 Says whether every part of the rebuild on a move stands, without changing anything.

 @param unitDirectory - the folder the account's units are read from

 @param units - the text of each unit, by its name

 @param reflog - the file the path unit watches

 @param program - the program the service runs

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when both units are the ones this checkout renders now, the program and the reflog are there, the path unit is enabled
 and active, and the service's last run succeeded; one otherwise, after the report named each part that does not stand and the step
 that mends it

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
        `${part.path} is not there, so ${part.unitName} is not installed: run mise run`
          + ' //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install from the main checkout',
      );
      continue;
    }
    if (part.there !== part.text) {
      problems.push(
        `${part.path} is not what this checkout renders now, so it names another checkout, another interpreter, another limit, or an`
          + ' older version of this package: run mise run'
          + ' //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install again from the main checkout',
      );
    }
  }
  if (programThere.text === undefined) {
    problems.push(
      `${program} is not there, so ${SERVICE_UNIT_NAME} would start a program nothing runs at each move of main: run mise run`
        + ' //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install from the main checkout, which writes the'
        + " program's own path into the unit",
    );
  }
  if (reflogThere.text === undefined) {
    problems.push(
      `${reflog} is not there, so ${PATH_UNIT_NAME} watches a path that does not exist and no move of main starts the rebuild:`
        + ' make a commit on main in that checkout, which writes the reflog, and the unit runs at the next move',
    );
  }
  /**
   The four questions the manager answers, in the order a person reads them.
   */
  const asked: readonly AskedQuestion[] = [
    {
      words: [
        'is-enabled',
        PATH_UNIT_NAME,
      ],
      good: 'enabled',
      what: `${PATH_UNIT_NAME} is not enabled, so a login starts nothing`,
      mend: `systemctl --user enable --now ${PATH_UNIT_NAME}`,
    },
    {
      words: [
        'is-active',
        PATH_UNIT_NAME,
      ],
      good: 'active',
      what: `${PATH_UNIT_NAME} is not active, so no move of main starts the rebuild`,
      mend: `systemctl --user start ${PATH_UNIT_NAME}`,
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
      + ` ${SERVICE_UNIT_NAME} succeeded`,
  );
  return 0;
}

/**
 What a file holds, or nothing when the operating system says it is not there.
 */
type TextOfAFile = {
  /**
   What the file holds, absent when the operating system says it is not there.
   */
  readonly text?: string;
};

/**
 Reads a file, answering nothing when the operating system says it is not there.

 @param path - the file to read

 @returns what it holds, or nothing

 @throws whatever the operating system answers other than a missing path

 @example
 ```ts
 const read = await textIfThere({ path: '/home/someone/.config/systemd/user/pi-plugins-refresh.path', },);
 ```
 */
async function textIfThere({ path, }: { readonly path: string },): Promise<TextOfAFile> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'ENOENT') {
      throw error;
    }
    return {};
  }
}

//endregion
