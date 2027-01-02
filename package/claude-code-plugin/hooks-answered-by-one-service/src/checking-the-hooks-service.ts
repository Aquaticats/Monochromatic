/**
 The check step of the hooks service: whether the installed units are what this checkout renders, whether the socket is enabled and
 active, and whether the service answers a harmless guardrail question.

 @module
 */

import {
  COMMAND_MILLISECONDS,
  complaintOf,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  join,
} from 'node:path';
import {
  askTheHooksService,
  type ServiceAnswer,
} from './asking-the-service.ts';
import {
  ALERT_UNIT_NAME,
  INSTALL_COMMAND,
  SERVICE_BASE_URL,
  SERVICE_PORT,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
  notificationProgramOf,
  serviceBundleOf,
} from './service-units.ts';
import {
  type AskTheService,
  type CheckStep,
  textIfThere,
} from './what-a-step-of-the-hooks-service-is-given.ts';

/**
 The HTTP status a question to the service must answer with.
 */
const HTTP_OK = 200;

/**
 What asking the service one question made of it: an answer, or why it gave none.
 */
type QuestionOutcome =
  | { readonly answered: ServiceAnswer; }
    | { readonly failed: string; };

/**
 Asks the service one question, keeping the refusal's message as plain text so a report line names it.

 @param ask - how the question is asked

 @returns the answer, or the failure's text

 @example
 ```ts
 const outcome = await questionOutcomeOf({ ask: askTheHooksService, },);
 ```
 */
async function questionOutcomeOf({ ask, }: { readonly ask: AskTheService },): Promise<QuestionOutcome> {
  try {
    return { answered: await ask({ port: SERVICE_PORT, },), };
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    return { failed: error.message, };
  }
}

/**
 Says whether what is installed is what the checkout would install, and whether the service answers a question, without changing
 anything.

 @param unitDirectory - the folder the account's units are read from

 @param repository - the checkout the units name

 @param units - the text of each unit, by its file name

 @param run - how a command is run

 @param report - where the step's lines go

 @param ask - how the service is asked one question

 @returns zero when each unit file matches the rendered text, the programs are there, the socket is enabled and active, and the
 service answered a question with status 200; one otherwise, after the report named each part that does not stand

 @throws Error when a unit file cannot be read

 @example
 ```ts
 process.exitCode = await checkTheUnits({ unitDirectory, repository, units, run, report, },);
 ```
 */
export async function checkTheUnits({
  unitDirectory,
  repository,
  units,
  run,
  report,
  ask = askTheHooksService,
}: CheckStep,): Promise<number> {
  /**
   Each unit's own file path and what the file holds now.
   */
  const installed = await Promise.all([...units,].map(async function readOne([unitName, text,]: readonly [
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
      file: await textIfThere({ path, },),
    };
  },),);
  /**
   The programs the service and the failure alert run, read side by side.
   */
  const [bundleFile, notificationFile,] = await Promise.all([
    textIfThere({ path: serviceBundleOf({ repository, },), },),
    textIfThere({ path: notificationProgramOf({ repository, },), },),
  ],);
  /**
   Every part that does not stand, one line each in the order a person reads them.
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
  if (bundleFile.text === undefined) {
    problems.push(
      `${serviceBundleOf({ repository, },)} is not there, so ${SERVICE_UNIT_NAME} would start a program nothing runs:`
        + ` run ${INSTALL_COMMAND} from the main checkout, which names the bundle's own path in the unit`,
    );
  }
  if (notificationFile.text === undefined) {
    problems.push(
      `${notificationProgramOf({ repository, },)} is not there, so ${ALERT_UNIT_NAME} would fail before posting a`
        + ' notification: run the install from the main checkout that holds this package',
    );
  }
  /**
   The two questions the manager answers, in the order a person reads them.
   */
  const asked: readonly {
    readonly words: readonly string[];
    readonly good: string;
    readonly what: string;
    readonly mend: string;
  }[] = [
    {
      words: [
        'is-enabled',
        SOCKET_UNIT_NAME,
      ],
      good: 'enabled',
      what: `${SOCKET_UNIT_NAME} is not enabled, so no login and no boot listens for the first question of Claude Code`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which enables it and starts the socket`,
    },
    {
      words: [
        'is-active',
        SOCKET_UNIT_NAME,
      ],
      good: 'active',
      what: `${SOCKET_UNIT_NAME} is not active, so no question of Claude Code starts the hooks service`,
      mend: `run ${INSTALL_COMMAND} from the main checkout, which starts the socket`,
    },
  ];
  /**
   What the manager answered to each question, asked side by side.
   */
  const answers = await Promise.all(asked.map(async function askOne(question,) {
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
  /**
   What the question to the service answered, or why it could not be asked.
   */
  const outcome = await questionOutcomeOf({ ask, },);
  if ('failed' in outcome) {
    problems.push(
      `the service did not answer a question at ${SERVICE_BASE_URL}/guardrail: ${outcome.failed}. Read what it said with`
        + ` journalctl --user --unit ${SERVICE_UNIT_NAME} --lines 50`,
    );
  }
  else if (outcome.answered
    .status
    !== HTTP_OK) {
    problems.push(
      `the service answered ${String(outcome.answered
        .status,)} to a question at ${SERVICE_BASE_URL}/guardrail instead of`
        + ` ${String(HTTP_OK,)}: read what it said with journalctl --user --unit ${SERVICE_UNIT_NAME} --lines 50`,
    );
  }
  for (const line of problems) {
    report(line,);
  }
  if (problems.length > 0) {
    return 1;
  }
  report(
    `the hooks service stands: ${SOCKET_UNIT_NAME}, ${SERVICE_UNIT_NAME} and ${ALERT_UNIT_NAME} are in ${unitDirectory} as`
      + ` this checkout renders them, ${serviceBundleOf({ repository, },)} is there, ${SOCKET_UNIT_NAME} is enabled and`
      + ` active, and the service answered a question at ${SERVICE_BASE_URL}/guardrail with status ${String(HTTP_OK,)}`,
  );
  return 0;
}
