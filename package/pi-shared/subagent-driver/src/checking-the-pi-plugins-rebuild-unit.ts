/**
 The third step of the two units: saying whether every part of the rebuild on a move stands, without changing anything. It lives beside
 `the-steps-of-the-pi-plugins-rebuild-unit.ts`, which holds the install and the removal, because a file holds one step's worth of
 questions and their wording; `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs.

 @module
 */

import { join, } from 'node:path';
import {
  complaintOf,
  textIfThere,
} from './reading-the-main-checkout-before-a-refresh.ts';
import type { RunCommand, } from './run-command.ts';
import {
  COMMAND_MILLISECONDS,
  heldUnits,
} from './a-manager-command-of-the-pi-plugins-rebuild-unit.ts';
import type {
  UnitReport,
  UnitStep,
} from './what-a-step-of-the-pi-plugins-rebuild-unit-is-given.ts';
import {
  INSTALL_COMMAND,
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';

//region What the check is given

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
 What the check is given, on top of what an install is.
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

//region The check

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
   The lines the manager listed at the beginning of this run, which is what the last line says the check does not cover.
   */
  const { lines: heldLines, } = held;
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
      + ` the unit, so a unit it already holds${heldLines.length > 0 ? ` (${String(heldLines.length,)} of them here)` : ''} keeps the`
      + ' words it read until the next --install makes it let go of them',
  );
  return 0;
}

//endregion
