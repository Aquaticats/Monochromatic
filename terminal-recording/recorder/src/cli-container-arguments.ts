/**
 Parsing the arguments of the internal `run-in-container` subcommand.
 */

import { valueAfter, } from './cli-option-values.ts';
import { CliUsageError, } from './errors.ts';

/**
 Options of the internal `run-in-container` subcommand.
 */
export type ContainerCommand = {
  readonly command: 'run-in-container';
  readonly scenarioPath: string;
  readonly castPath: string;
};

/**
 Parses the `run-in-container` subcommand arguments.

 @param argv - arguments after `run-in-container`

 @returns the internal container command

 @throws CliUsageError when an option is missing or unknown

 @example
 ```ts
 parseContainer(['--scenario', '/recording/input/scenario.ts', '--cast', '/recording/output/a.cast']);
 ```
 */
export function parseContainer(argv: readonly string[],): ContainerCommand {
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    scenarioPath?: string;
    castPath?: string;
  } = {};
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index];
    if (argument === undefined)
      continue;
    if (argument === '--scenario') {
      state.scenarioPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    if (argument === '--cast') {
      state.castPath = valueAfter({
        argv,
        index,
        flag: argument,
      },);
      index += 1;
      continue;
    }
    throw new CliUsageError(`unknown run-in-container option ${argument}`,);
  }
  if (state.scenarioPath === undefined)
    throw new CliUsageError('run-in-container needs --scenario <path>',);
  if (state.castPath === undefined)
    throw new CliUsageError('run-in-container needs --cast <path>',);
  return {
    command: 'run-in-container',
    scenarioPath: state.scenarioPath,
    castPath: state.castPath,
  };
}
