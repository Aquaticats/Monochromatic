/**
 The command a person runs for the two units: `--install`, `--remove` or `--check`, with the account and, when they are not the ones
 the command's own code belongs to, the checkout named.
 `install-the-pi-plugins-rebuild-unit.ts` is the entry that calls {@link main}.

 The checkout is found from the folder this command's own code lies in, never from the folder it was started in: `mise` starts a
 package task in the package's own folder, several folders below the root of the checkout, and this repository's Git wrapper refuses
 every question asked below that root (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`). On 2026-11-30
 that refusal ended the task with "`<package folder>` is not a Git checkout" (issue 6796).

 @module
 */

import {
  access,
  realpath,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { homedir, } from 'node:os';
import { parseArgs, } from 'node:util';
import {
  CheckoutNotFoundError,
  checkoutFolderOf,
} from './checkout-of-a-command.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  runCommandWithChildProcess,
  type RunCommand,
} from './run-command.ts';
import {
  INTERPRETER_NAME,
  PATH_UNIT_NAME,
  REBUILD_PROGRAM_PARTS,
  SERVICE_UNIT_NAME,
  pathNamedOnPath,
  renderedUnitsOf,
  reflogOf,
  requireMainCheckout,
  unitFolderOf,
  valuesOf,
} from './the-pi-plugins-rebuild-unit.ts';
import {
  type UnitReport,
  checkTheUnits,
  installTheUnits,
  removeTheUnits,
} from './the-steps-of-the-pi-plugins-rebuild-unit.ts';

//region The command

/**
 The word that writes both units and starts the path unit.
 */
const INSTALL_WORD = '--install';

/**
 The word that stops and removes both units.
 */
const REMOVE_WORD = '--remove';

/**
 The word that says whether every part of the rebuild on a move stands.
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
 const there = await isThere({ path: '/repo/.git/logs/refs/heads/main', },);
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

 `mise` runs a package task in the package's own folder, several folders below the root of the checkout, and this repository's Git
 wrapper refuses every Git question asked below that root (`require-root`). So the checkout is read the way the rest of this
 package reads it: by walking up to the nearest folder a checkout marks, which needs no Git at all, and then by reading the Git
 directory every worktree shares (`checkout-of-a-command.ts`). A worktree this command's code lies in therefore answers the
 checkout that outlives it, which is the one the units may name.

 @param folder - the folder this command's own code lies in

 @returns the main checkout's folder

 @throws Error when no folder from there up to the filesystem root is a checkout, naming the option that settles it

 @example
 ```ts
 const mainCheckout = await mainCheckoutAround({ folder: '/repo/package/pi-shared/subagent-driver/src', },);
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
    // `checkout-of-a-command.ts` names the launcher's own `--checkout-folder`, which this command does not have: the option that
    // settles the same question here is the one that names the checkout.
    throw new Error(
      `no folder from ${folder} up to the filesystem root is a checkout, so the main checkout the units name cannot be found:`
        + ' name it with --repository=<the main checkout>',
      { cause: error, },
    );
  }
}

/**
 The folder this module's own file lies in, which is the folder the main checkout is found from when none was named: a module that
 `mise` starts as `node src/install-the-pi-plugins-rebuild-unit.ts` lies in this package's `src` folder, and one the built entry
 runs lies in this package's `dist` folder.

 @returns the folder this module's own file lies in

 @example
 ```ts
 codeFolder(); // '/repo/package/pi-shared/subagent-driver/src'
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

 @param codeFolderOf - the folder this command's own code lies in, which the main checkout is found from when none is named, and
 which a test gives a folder of its own

 @returns the process exit code

 @throws Error when the words name no step or more than one, when no folder holding this command's code is a checkout and none was
 named, when the checkout is a linked worktree, and when the reflog the path unit would watch is not there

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
}: {
  readonly argv: readonly string[];
  readonly run?: RunCommand;
  readonly report?: UnitReport;
  readonly homeOf?: () => string;
  readonly codeFolderOf?: () => string;
},): Promise<number> {
  /**
   The words of the command line.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      install: { type: 'boolean', },
      remove: { type: 'boolean', },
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
    values.remove === true ? REMOVE_WORD : undefined,
    values.check === true ? CHECK_WORD : undefined,
  ].filter(function isNamed(word,) {
    return word !== undefined;
  },);
  if (chosen.length !== 1) {
    throw new Error(
      `name exactly one of ${INSTALL_WORD}, ${REMOVE_WORD} or ${CHECK_WORD}, not ${String(chosen.length,)} of them`,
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
  await requireMainCheckout({
    repository,
    run,
  },);
  /**
   The folder the units are written into.
   */
  const unitDirectory = unitFolderOf({
    home,
    ...(values['unit-directory'] === undefined ? {} : { unitDirectory: values['unit-directory'], }),
  },);
  if (chosen[0] === REMOVE_WORD) {
    // A removal names no interpreter and no watched file: it has to work when either has moved, which is one state a person removes
    // the units in.
    return await removeTheUnits({
      unitDirectory,
      unitNames: [
        SERVICE_UNIT_NAME,
        PATH_UNIT_NAME,
      ],
      run,
      report,
    },);
  }
  /**
   The reflog of main, which the path unit watches.
   */
  const reflog = await reflogOf({
    repository,
    run,
  },);
  /**
   The interpreter the service runs the program with, as this command's own `PATH` names it.
   */
  const node = pathNamedOnPath({
    found: (await run({
      command: 'which',
      words: [INTERPRETER_NAME,],
    },)).stdout,
  },);
  /**
   The text of both units.
   */
  const units = await renderedUnitsOf({
    repository,
    values: valuesOf({
      repository,
      home,
      node,
      reflog,
    },),
  },);
  /**
   The program the service runs, which the checkout the units name has to hold: a unit that names a file nothing runs fails at each
   move, and the journal of that failure is read by nobody.
   */
  const program = join(
    repository,
    ...REBUILD_PROGRAM_PARTS,
  );
  if (chosen[0] === CHECK_WORD) {
    return await checkTheUnits({
      unitDirectory,
      units,
      reflog,
      program,
      run,
      report,
    },);
  }
  if (!(await isThere({ path: reflog, },))) {
    throw new Error(
      `${reflog} is not there, so ${PATH_UNIT_NAME} would watch a path that does not exist and no move of main would start it:`
        + ' make a commit on main in that checkout, which writes the reflog, and run this again',
    );
  }
  if (!(await isThere({ path: program, },))) {
    throw new Error(
      `${program} is not there, so the service would name a program nothing runs: run this from the main checkout that holds this`
        + ' package, and after the change that adds the program has reached it',
    );
  }
  return await installTheUnits({
    unitDirectory,
    units,
    run,
    report,
  },);
}

//endregion
