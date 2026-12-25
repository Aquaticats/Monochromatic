#!/usr/bin/env node
/**
 Runs the environment launcher CLI: `exec -- <program> [args...]` or
 `shell --shell <bash|fish>`.

 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import { spawnSync, } from 'node:child_process';

import {
  LauncherUsageError,
  parseLauncherArguments,
  USAGE,
  USAGE_EXIT_CODE,
} from '../cli-arguments.ts';
import {
  computeEnvironment,
} from '../index.ts';
import {
  runProgram,
} from '../exec.ts';
import {
  renderShellOutput,
} from '../shell-output.ts';

//region Constants

/**
 Exit status for an unreadable, unsafe or malformed declaration.
 */
const DECLARATION_FAILURE_EXIT_CODE = 1;

//endregion Constants

//region Run

/**
 Runs one launcher command line and returns its exit status.

 @param argv - argument vector after the executable name

 @returns process exit status

 @example
 ```ts
 process.exitCode = await runLauncherCli({ argv: ['--help'] });
 ```
 */
async function runLauncherCli(
  { argv, }: { readonly argv: readonly string[]; },
): Promise<number> {
  try {
    /**
     Parsed command word and its arguments.
     */
    const command = parseLauncherArguments({ argv, },);
    if (command.kind === 'help') {
      process.stdout
        .write(USAGE,);
      return 0;
    }
    /**
     Computed repository environment for this checkout.
     */
    const computed = await computeEnvironment({
      cwd: process.cwd(),
      env: process.env,
    },);
    if (command.kind === 'shell') {
      process.stdout
        .write(
        renderShellOutput({
          shell: command.shell,
          path: computed.path,
          variables: computed.variables,
        },),
        );
      return 0;
    }
    spawnSync(
      process.execPath,
      ['-e', '',],
    );
    return await runProgram({
      program: command.program,
      args: command.args,
      env: computed.environment,
    },);
  }
  catch (error) {
    if (Error.isError(error,) && (error instanceof LauncherUsageError)) {
      console.error(`launcher: ${error.message}`);
      console.error(USAGE,);
      return USAGE_EXIT_CODE;
    }
    console.error(`launcher: ${caughtValueText(error,)}`);
    return DECLARATION_FAILURE_EXIT_CODE;
  }
}

process.exitCode = await runLauncherCli({
  argv: process.argv
    .slice(2,),
},);

//endregion Run
