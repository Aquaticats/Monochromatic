/**
 The command a person runs for the three units of the hooks service: `--install`, `--uninstall` or `--check`, with the account
 and, when they are not the ones the command's own code belongs to, the checkout named. `install-the-hooks-service.ts` is the
 entry that calls {@link main}.

 The checkout is found from the folder this command's own code lies in, never from the folder it was started in: a package task
 starts in the package's own folder, several folders below the root of the checkout, and this repository's Git wrapper refuses
 every question asked below that root (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`).

 @module
 */

import {
  access,
  realpath,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  parseArgs,
} from 'node:util';
import {
  CheckoutNotFoundError,
  checkoutAndWorktreeOf,
  checkoutFolderOf,
  errorCodeOf,
  pathNamedOnPath,
  runCommandWithChildProcess,
  type RunCommand,
  unitFolderOf,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import { checkTheUnits, } from './checking-the-hooks-service.ts';
import { installTheUnits, } from './installing-the-units.ts';
import { uninstallTheUnits, } from './removing-the-units.ts';
import type {
  AskTheService,
  UnitReport,
} from './what-a-step-of-the-hooks-service-is-given.ts';
import {
  ALERT_UNIT_NAME,
  INSTALL_COMMAND,
  INTERPRETER_NAME,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
  notificationProgramOf,
  renderedUnitsOf,
  serviceBundleOf,
  valuesOf,
} from './service-units.ts';

//region The command

/**
 The word that writes the units and starts the socket.
 */
const INSTALL_WORD = '--install';

/**
 The word that stops and removes the units.
 */
const UNINSTALL_WORD = '--uninstall';

/**
 The word that says whether what is installed is what this checkout renders and whether the service answers.
 */
const CHECK_WORD = '--check';

/**
 Writes one report line to standard error, where a person running the command reads it.

 @param line - the report, without its newline
 */
function writeToStandardError(line: string,): void {
  process.stderr
    .write(`${line}\n`,);
}

/**
 Says whether a path is there, without reading it.

 @param path - the path to look for

 @returns whether the operating system finds it

 @example
 ```ts
 const there = await isThere({ path: '/repo/package/x/bundle/node/index.mjs', },);
 ```
 */
async function isThere({ path, }: { readonly path: string },): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'ENOENT') {
      throw error;
    }
    return false;
  }
}

/**
 The main checkout a folder belongs to, which is the folder holding the Git directory every worktree of it shares.

 @param folder - the folder this command's own code lies in

 @returns the main checkout's folder

 @throws Error when no folder from there up to the filesystem root is a checkout, naming the option that settles it

 @example
 ```ts
 const mainCheckout = await mainCheckoutAround({ folder: '/repo/package/x/src', },);
 ```
 */
async function mainCheckoutAround({ folder, }: { readonly folder: string },): Promise<string> {
  try {
    return await checkoutFolderOf({ from: folder, },);
  }
  catch (error) {
    if (!(error instanceof CheckoutNotFoundError)) {
      throw error;
    }
    throw new Error(
      `no folder from ${folder} up to the filesystem root is a checkout, so the main checkout the units name cannot be found:`
        + ' name it with --repository=<the main checkout>',
      { cause: error, },
    );
  }
}

/**
 The folder this module's own file lies in, which is the folder the main checkout is found from when none was named.

 @returns the folder this module's own file lies in

 @example
 ```ts
 codeFolder(); // '/repo/package/x/src'
 ```
 */
function codeFolder(): string {
  return import.meta.dirname;
}

/**
 Runs the three steps from a command line.

 @param argv - the words after the program's name

 @param run - how commands are run, which a test scripts its own of

 @param report - where every line goes, which a test collects

 @param homeOf - the account's home when none is named, which a test gives a folder of its own

 @param codeFolderOf - the folder this command's own code lies in, which the main checkout is found from when none is named

 @param ask - how the service is asked one question, which a test replaces

 @returns the process exit code

 @throws Error when the words name no step or more than one, when no folder holding this command's code is a checkout and none was
 named, or when the checkout is a linked worktree

 @example
 ```ts
 process.exitCode = await main({ argv: ['--check',], },);
 ```
 */
export async function main({
  argv,
  run = runCommandWithChildProcess,
  report = writeToStandardError,
  homeOf = homedir,
  codeFolderOf = codeFolder,
  ask,
}: {
  readonly argv: readonly string[];
  readonly run?: RunCommand;
  readonly report?: UnitReport;
  readonly homeOf?: () => string;
  readonly codeFolderOf?: () => string;
  readonly ask?: AskTheService;
},): Promise<number> {
  /**
   The words of the command line.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      install: { type: 'boolean', },
      uninstall: { type: 'boolean', },
      check: { type: 'boolean', },
      home: { type: 'string', },
      repository: { type: 'string', },
      'unit-directory': { type: 'string', },
    },
    strict: true,
  },);
  /**
   The steps the words name, which must be exactly one.
   */
  const chosen = [
    values.install === true ? INSTALL_WORD : undefined,
    values.uninstall === true ? UNINSTALL_WORD : undefined,
    values.check === true ? CHECK_WORD : undefined,
  ].filter(function isNamed(word,) {
    return word !== undefined;
  },);
  if (chosen.length !== 1) {
    throw new Error(
      `name exactly one of ${INSTALL_WORD}, ${UNINSTALL_WORD} or ${CHECK_WORD}, not ${String(chosen.length,)} of them`,
    );
  }
  /**
   The account whose units these are.
   */
  const home = await realpath(values.home ?? homeOf(),);
  /**
   The main checkout the units name, which is the one this command's own code belongs to unless another was named.
   */
  const repository = await realpath(
    values.repository ?? await mainCheckoutAround({ folder: codeFolderOf(), },),
  );
  /**
   Where the checkout named stands, read from the files Git writes so no Git question is asked of it.
   */
  const place = await checkoutAndWorktreeOf({ from: repository, },);
  if (place.worktree !== undefined) {
    throw new Error(`${repository} is a linked worktree; run this from the main checkout, whose absolute path the units name`,);
  }
  if (place.checkoutFolder !== repository) {
    throw new Error(`${repository} is not the root of a Git checkout; name the main checkout's own folder with --repository`,);
  }
  /**
   The folder the units are written into.
   */
  const unitDirectory = unitFolderOf({
    home,
    ...(values['unit-directory'] === undefined ? {} : { unitDirectory: values['unit-directory'], }),
  },);
  if (chosen[0] === UNINSTALL_WORD) {
    // A removal names no interpreter and no rendered unit: it has to work when either has moved, which is one state a person
    // removes the units in.
    return await uninstallTheUnits({
      unitDirectory,
      unitNames: [
        SOCKET_UNIT_NAME,
        SERVICE_UNIT_NAME,
        ALERT_UNIT_NAME,
      ],
      run,
      report,
    },);
  }
  /**
   The interpreter the service runs the bundle with, as this command's own `PATH` names it.
   */
  const node = pathNamedOnPath({
    found: (await run({
      command: 'which',
      words: [INTERPRETER_NAME,],
    },)).stdout,
    program: INTERPRETER_NAME,
  },);
  /**
   The text of the three units.
   */
  const units = await renderedUnitsOf({
    repository,
    values: valuesOf({
      repository,
      node,
    },),
  },);
  /**
   The program the service runs, which the checkout the units name has to hold.
   */
  const program = serviceBundleOf({ repository, },);
  if (chosen[0] === CHECK_WORD) {
    return await checkTheUnits({
      unitDirectory,
      repository,
      units,
      run,
      report,
      ...(ask === undefined ? {} : { ask, }),
    },);
  }
  if (!(await isThere({ path: program, },))) {
    throw new Error(
      `${program} is not there, so the service would name a program nothing runs: run ${INSTALL_COMMAND} from the main checkout`
        + ' that holds this package, and after the change that adds the program has reached it',
    );
  }
  /**
   The notification program the failure alert runs, which the checkout has to hold so a failure posts a notice.
   */
  const notificationProgram = notificationProgramOf({ repository, },);
  if (!(await isThere({ path: notificationProgram, },))) {
    throw new Error(
      `${notificationProgram} is not there, so a failed start of the service or the socket would post no notification: run`
        + ` ${INSTALL_COMMAND} from the main checkout that holds this package`,
    );
  }
  return await installTheUnits({
    unitDirectory,
    repository,
    units,
    run,
    report,
  },);
}

//endregion
