/**
 The third step of the two units: saying whether every part of the rebuild on a move stands, without changing anything. It lives beside
 `the-steps-of-the-pi-plugins-rebuild-unit.ts`, which holds the install and the removal, because a file holds one step's worth of
 questions and their wording; `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs, and
 `comparing-the-words-a-running-unit-is-given.ts` holds what a unit file and the manager's copy of it are compared by.

 @module
 */

import { join, } from 'node:path';
import {
  complaintOf,
  textIfThere,
  type TextOfAFile,
} from './reading-the-main-checkout-before-a-refresh.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import {
  COMMAND_MILLISECONDS,
} from './a-manager-command-of-the-pi-plugins-rebuild-unit.ts';
import type {
  UnitReport,
  UnitStep,
} from './what-a-step-of-the-pi-plugins-rebuild-unit-is-given.ts';
import {
  type ComparedSetting,
  COMPARED_SETTINGS,
  theAnswersIn,
  theDisagreementsOf,
} from './comparing-the-words-a-running-unit-is-given.ts';
import {
  INSTALL_COMMAND,
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
} from './the-pi-plugins-rebuild-unit.ts';
import {
  theLingeringAnswerOf,
  whenTheManagerNextReadsItsUnitFiles,
} from './when-the-manager-next-reads-its-unit-files.ts';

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

/**
 The record of a user manager reading a unit file only when it first loads that unit, which every sentence that says when a changed file
 counts cites.
 */
export const READS_THE_FILE_RECORD_PATH
  = 'doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md';

/**
 One unit the check was given, with what the file at the place it is installed at holds.
 */
type InstalledUnit = {
  /**
   The unit's own name.
   */
  readonly unitName: string;

  /**
   The text this checkout renders for it.
   */
  readonly text: string;

  /**
   The place the unit is installed at.
   */
  readonly path: string;

  /**
   What the file at that place holds, which holds no text when no file is there.
   */
  readonly file: TextOfAFile;
};

/**
 One question the check asked the manager, and what the manager answered it.
 */
type AnsweredQuestion = {
  /**
   The question as it was asked.
   */
  readonly question: AskedQuestion;

  /**
   What the manager printed and how the command ended.
   */
  readonly answered: CommandOutput;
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
   Each installed unit with what the file there holds, read side by side.
   */
  const installed = await Promise.all([...units,].map(async function readUnit([unitName, text,]: readonly [
    string,
    string
  ],): Promise<InstalledUnit> {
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
      file: await textIfThere({ path, },),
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
  for (const {
    unitName,
    text,
    path,
    file,
  } of installed) {
    if (file.text === undefined) {
      problems.push(
        `${path} is not there, so ${unitName} is not installed: run ${INSTALL_COMMAND} from the main checkout`,
      );
      continue;
    }
    if (file.text !== text) {
      problems.push(
        `${path} is not what this checkout renders now, so it names another checkout, another interpreter, another limit, or an`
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
      what: `${PATH_UNIT_NAME} is not enabled, so no login and no boot starts the watch`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which enables it and starts the watch: whether the manager then runs`
        + " these files' words or older ones is what this check says on its next run",
    },
    {
      words: [
        'is-active',
        PATH_UNIT_NAME,
      ],
      good: 'active',
      what: `${PATH_UNIT_NAME} is not active, so no move of main starts the rebuild`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which starts the watch: whether the manager then runs these files'`
        + ' words or older ones is what this check says on its next run',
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
   What the manager answered to each of the three questions, and what it answered about the words it holds for each unit, asked side by
   side: a question about a unit the manager does not hold loads that unit from the file, which answers about the file and not about a
   copy nobody holds, so both readings answer the question each one is for. None of them changes a file or starts a unit.
   */
  const [answers, theWordsHeld,] = await Promise.all([
    Promise.all(asked.map(async function askOne(question: AskedQuestion,): Promise<AnsweredQuestion> {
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
    },),),
    Promise.all(installed.map(async function askAboutTheWords(part,) {
      /**
       The settings this unit's file makes that the check compares.
       */
      const settings = COMPARED_SETTINGS[part.unitName] ?? [];
      if (settings.length === 0) {
        return {
          part,
          answers: new Map<string, string>(),
        };
      }
      /**
       What the manager answered about the copy it holds.
       */
      const answered = await run({
        command: 'systemctl',
        words: [
          '--user',
          '--no-ask-password',
          'show',
          ...settings.map(function namesTheProperty(setting: ComparedSetting,) {
            return `--property=${setting.property}`;
          },),
          part.unitName,
        ],
        timeoutMilliseconds: COMMAND_MILLISECONDS,
      },);
      return {
        part,
        answers: theAnswersIn(answered.stdout,),
      };
    },),),
  ],);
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
  /**
   Whether the manager says the watch is running, which is the state the words question is about: a watch that does not run runs no
   words at all, and the line above is what a person reads about it.
   */
  const theWatchRuns = answers.some(function saysTheWatchIsActive({
    question,
    answered,
  },) {
    /**
     The one word the manager answered with, which is the state the question asked for.
     */
    const answeredWord = answered.stdout
      .trim();
    return (question.words[0] === 'is-active') && (answeredWord === question.good);
  },);
  /**
   Each setting where the words the manager holds are not the file's, and the settings that were compared at all.
   */
  const wordsThatDiffer: string[] = [];
  /**
   The settings this check read from both sides, which the last line names.
   */
  const compared: string[] = [];
  for (const {
    part,
    answers: aboutTheCopy,
  } of theWordsHeld) {
    /**
     The unit's own name, the place it is installed at, and what the file there holds.
     */
    const {
      unitName,
      path,
      file,
    } = part;
    if (file.text === undefined) {
      continue;
    }
    /**
     What this unit's file and the manager's copy disagree on.
     */
    const comparison = theDisagreementsOf({
      unitName,
      text: file.text,
      answers: aboutTheCopy,
    },);
    compared.push(...comparison.compared,);
    for (const {
      setting,
      theManager,
      theFile,
    } of comparison.disagreements) {
      wordsThatDiffer.push(`${setting} is ${theManager} as the manager holds it, where ${path} sets ${theFile}`);
    }
  }
  if (theWatchRuns && (wordsThatDiffer.length > 0)) {
    /**
     Whether the account lingers, which is what decides whether a login reads the files again or only a boot does.
     */
    const lingering = await theLingeringAnswerOf({ run, },);
    problems.push(
      `${PATH_UNIT_NAME} runs with OLDER words than the files in ${unitDirectory} hold now: ${wordsThatDiffer.join('; ',)}. A manager`
        + ' reads a unit file when it first loads that unit, and reads it again on no step but a reload, so the watch keeps the words'
        + ` it read until the manager next reads its unit files, which is ${whenTheManagerNextReadsItsUnitFiles({ lingering, },)}, or`
        + ` after a reload you run with \`systemctl --user daemon-reload\` (${READS_THE_FILE_RECORD_PATH}). No step of`
        + ` ${INSTALL_COMMAND} makes that manager read a file it already holds: an install there gives you the watch back on the`
        + ' older words and says so',
    );
  }
  for (const line of problems) {
    report(line,);
  }
  if (problems.length > 0) {
    return 1;
  }
  report(
    `the rebuild on a move of main stands: ${PATH_UNIT_NAME} and ${SERVICE_UNIT_NAME} are in ${unitDirectory} as this checkout`
      + ` renders them, ${program} is there, ${reflog} is there, ${PATH_UNIT_NAME} is enabled and active, the last run of`
      + ` ${SERVICE_UNIT_NAME} succeeded, and the words the manager holds are the file's, as far as the settings this check reads from`
      + ` both sides say (${compared.join(', ',)})`,
  );
  return 0;
}

//endregion
