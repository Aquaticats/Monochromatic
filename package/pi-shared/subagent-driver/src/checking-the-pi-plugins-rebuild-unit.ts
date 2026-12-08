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

//endregion

//region The words a running unit is given

/**
 One setting of a unit file whose value the manager answers about the copy it holds, with how the two are read so they compare equal.
 */
type ComparedSetting = {
  /**
   The setting as the unit file writes it.
   */
  readonly setting: string;

  /**
   The property the manager answers it as, which is not always the setting's own name: a path unit's `PathChanged=` is its `Paths=`.
   */
  readonly property: string;

  /**
   The manager's answer as the words to compare, or undefined when the answer holds no words.
   */
  readonly read: (answer: string) => string | undefined;

  /**
   The file's value as the same words.
   */
  readonly fromFile: (value: string) => string;
};

/**
 The bytes one letter of a size suffix stands for, which is how systemd reads the sizes a unit file writes as `3G`.
 */
const BYTES_PER_SUFFIX: Readonly<Record<string, number>> = {
  k: 1024,
  m: 1024 ** 2,
  g: 1024 ** 3,
  t: 1024 ** 4,
  p: 1024 ** 5,
  e: 1024 ** 6,
};

/**
 A size as the number of bytes the manager answers it in, or the text unchanged when it is not a size, so that `3G` in a file and
 `3221225472` from the manager compare equal.

 @param value - the size as the file writes it or as the manager answers it

 @returns the number of bytes as text, or the value unchanged

 @example
 ```ts
 bytesOrText('3G',); // '3221225472'
 bytesOrText('infinity',); // 'infinity'
 ```
 */
function bytesOrText(value: string,): string {
  /**
   The value without the spaces around it.
   */
  const trimmed = value.trim();
  /**
   What the value reads as, which is a size only when the whole of it is a count and one suffix letter.
   */
  const read = /^(?<count>\d+)(?<suffix>[kmgtpe])?$/iu.exec(trimmed,);
  /**
   The suffix's own letter, in the case the table holds.
   */
  const suffix = read?.groups?.suffix?.toLowerCase();
  if ((read?.groups?.count === undefined) || ((suffix !== undefined) && (BYTES_PER_SUFFIX[suffix] === undefined))) {
    return trimmed;
  }
  /**
   What one of the value's units stands for, which is one byte when the value carries no suffix.
   */
  const perUnit = suffix === undefined ? 1 : BYTES_PER_SUFFIX[suffix];
  return String(Number(read.groups.count,) * (perUnit ?? 1),);
}

/**
 A setting's text without the spaces around it, which is how both sides of a comparison are read for a setting the manager answers in
 the file's own words.

 @param value - the file's value or the manager's answer

 @returns the value without the spaces around it

 @example
 ```ts
 trimmed(' continue ',); // 'continue'
 ```
 */
function trimmed(value: string,): string {
  return value.trim();
}

/**
 The words the manager would run, taken out of the `ExecStart=` answer it gives, which holds a struct: the text between `argv[]=` and
 the ` ; ` after it.

 @param answer - the manager's `ExecStart=` answer

 @returns the words, or undefined when the answer holds no `argv[]` part

 @example
 ```ts
 theArgv('ExecStart={ path=/bin/sh ; argv[]=/bin/sh /r/p.sh ; ignore_errors=no }',); // '/bin/sh /r/p.sh'
 ```
 */
function theArgv(answer: string,): string | undefined {
  return /argv\[\]=(?<words>.*?) ;/u.exec(answer,)?.groups?.words;
}

/**
 The settings the check compares, by unit name, and the reason each is in the list: they are the words that decide what a move of main
 runs and what that run may use.

 `Description` alone is not enough, which the container measured on 2026-12-08: the file a merge had changed kept its description and
 changed its program, its swap cap, its task cap and its OOM policy, so a check that compared the description alone would have called the
 older copy the file's. A setting whose answer the manager writes in another form is read through that form: a size as bytes, a program
 as the `argv[]` of its struct
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
 */
const COMPARED_SETTINGS: Readonly<Record<string, readonly ComparedSetting[]>> = {
  [PATH_UNIT_NAME]: [
    {
      setting: 'Description',
      property: 'Description',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'PathChanged',
      property: 'Paths',
      read: trimmed,
      fromFile: function namesTheWatch(value: string,) {
        return `${value.trim()} (PathChanged)`;
      },
    },
    {
      setting: 'Unit',
      property: 'Unit',
      read: trimmed,
      fromFile: trimmed,
    },
  ],
  [SERVICE_UNIT_NAME]: [
    {
      setting: 'Description',
      property: 'Description',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'ExecStart',
      property: 'ExecStart',
      read: theArgv,
      fromFile: trimmed,
    },
    ...[
      'MemoryMax',
      'MemorySwapMax',
    ].map(function bytesOne(setting: string,): ComparedSetting {
      return {
        setting,
        property: setting,
        read: bytesOrText,
        fromFile: bytesOrText,
      };
    },),
    {
      setting: 'OOMPolicy',
      property: 'OOMPolicy',
      read: trimmed,
      fromFile: trimmed,
    },
    {
      setting: 'TasksMax',
      property: 'TasksMax',
      read: bytesOrText,
      fromFile: bytesOrText,
    },
  ],
};

/**
 The settings a unit file makes, by name, with the last value it gives each, which is the one the manager keeps.

 @param text - the unit file's text

 @returns each setting's name and value

 @example
 ```ts
 theSettingsIn('[Service]\nExecStart=/bin/true\n',); // Map { 'ExecStart' => '/bin/true' }
 ```
 */
function theSettingsIn(text: string,): ReadonlyMap<string, string> {
  /**
   Each setting the file makes, the last one winning where the file names one twice.
   */
  const settings = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     The line without the spaces a writer indents a section's settings with.
     */
    const one = line.trim();
    /**
     Where the setting's name ends.
     */
    const equals = one.indexOf('=',);
    if ((one.length === 0) || one.startsWith('#',) || one.startsWith('[',) || (equals < 0)) {
      continue;
    }
    settings.set(one.slice(0, equals,)
      .trim(), one.slice(equals + 1,)
      .trim(),);
  }
  return settings;
}

/**
 The properties the manager answered about one unit, by name.

 @param answered - what the manager said, one `property=value` line each

 @returns each property's answer

 @example
 ```ts
 theAnswersIn('OOMPolicy=continue\nTasksMax=1024\n',); // Map { 'OOMPolicy' => 'continue', 'TasksMax' => '1024' }
 ```
 */
function theAnswersIn(answered: string,): ReadonlyMap<string, string> {
  /**
   The manager's answers, by property.
   */
  const answers = new Map<string, string>();
  for (const line of answered.split('\n',)) {
    /**
     Where the property's name ends.
     */
    const equals = line.indexOf('=',);
    if (equals < 0) {
      continue;
    }
    answers.set(line.slice(0, equals,)
      .trim(), line.slice(equals + 1,),);
  }
  return answers;
}

/**
 One setting where the words the manager holds are not the words the file on disk gives it.
 */
type Disagreement = {
  /**
   The setting's own name.
   */
  readonly setting: string;

  /**
   The manager's answer about the copy it holds.
   */
  readonly theManager: string;

  /**
   What the file on disk sets it to.
   */
  readonly theFile: string;
};

/**
 The settings where the manager's copy of a unit is not the file on disk, and the settings that were compared at all.

 @param unitName - the unit the answers are about

 @param text - the unit file's text, as it is on disk

 @param answers - the manager's answers about the copy it holds

 @returns each setting they disagree on, and the names of the settings read from both sides, which holds none for a unit the table names
 none of
 */
function theDisagreementsOf({ unitName, text, answers, }: {
  readonly unitName: string;
  readonly text: string;
  readonly answers: ReadonlyMap<string, string>;
},): { readonly disagreements: readonly Disagreement[]; readonly compared: readonly string[] } {
  /**
   What the file gives each of its settings.
   */
  const settings = theSettingsIn(text,);
  /**
   Each setting the two disagree on, one entry each.
   */
  const disagreements: Disagreement[] = [];
  /**
   The settings this comparison read from both sides.
   */
  const compared: string[] = [];
  for (const setting of COMPARED_SETTINGS[unitName] ?? []) {
    /**
     What the file sets, which nothing is compared with when the file does not set it.
     */
    const theFile = settings.get(setting.setting,);
    if (theFile === undefined) {
      continue;
    }
    /**
     The manager's answer about its copy.
     */
    const answered = answers.get(setting.property,);
    if (answered === undefined) {
      continue;
    }
    /**
     The manager's answer as the words to compare, which is unreadable when its own answer holds none.
     */
    const theManager = setting.read(answered,);
    if (theManager === undefined) {
      continue;
    }
    compared.push(setting.setting,);
    if (theManager !== setting.fromFile(theFile,)) {
      disagreements.push({
        setting: setting.setting,
        theManager: answered.trim(),
        theFile,
      },);
    }
  }
  return {
    disagreements,
    compared,
  };
}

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
    Promise.all(asked.map(async function askOne(question: AskedQuestion,) {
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
  const theWatchRuns = answers.some(function saysTheWatchIsActive({ question, answered, },) {
    return (question.words[0] === 'is-active') && (answered.stdout.trim() === question.good);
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
    if (part.there === undefined) {
      continue;
    }
    /**
     What this unit's file and the manager's copy disagree on.
     */
    const comparison = theDisagreementsOf({
      unitName: part.unitName,
      text: part.there,
      answers: aboutTheCopy,
    },);
    compared.push(...comparison.compared,);
    for (const {
      setting,
      theManager,
      theFile,
    } of comparison.disagreements) {
      wordsThatDiffer.push(`${setting} is ${theManager} as the manager holds it, where ${part.path} sets ${theFile}`);
    }
  }
  if (theWatchRuns) {
    if (wordsThatDiffer.length > 0) {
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
