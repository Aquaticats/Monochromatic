/**
 Parsing the arguments of `terminal-recorder remake`.
 */

import {
  shellNamed,
  valueAfter,
} from './cli-option-values.ts';
import { CliUsageError, } from './errors.ts';
import type { RecordedShellName, } from './recorded-shell.ts';
import {
  parseReplayConcurrencyText,
} from './replay-concurrency.ts';

/**
 Options of the `remake` subcommand.
 */
export type RemakeCommand = {
  readonly command: 'remake';
  readonly packagePaths: readonly string[];
  readonly shell?: RecordedShellName;
  readonly concurrency?: number;
};

/**
 Parses the `remake` subcommand arguments.

 @param argv - arguments after `remake`

 @returns checked remake command

 @throws CliUsageError when no package is named or an option is unknown

 @example
 ```ts
 parseRemake(['package/demo/cli', '--shell', 'zsh']);
 ```
 */
export function parseRemake(argv: readonly string[],): RemakeCommand {
  /**
   Options collected while scanning the argument list.
   */
  const state: {
    packagePaths: string[];
    shell?: RecordedShellName;
    concurrency?: number;
  } = { packagePaths: [], };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument being inspected.
     */
    const argument = argv[index] ?? '';
    if (argument === '--shell') {
      state.shell = shellNamed(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
    }
    else if (argument === '--concurrency') {
      state.concurrency = parseReplayConcurrencyText(valueAfter({
        argv,
        index,
        flag: argument,
      },),);
      index += 1;
    }
    else if (argument.startsWith('-',))
      throw new CliUsageError(`unknown remake option ${argument}`,);
    else
      state.packagePaths
        .push(argument,);
  }
  if (state.packagePaths
    .length
    === 0)
    throw new CliUsageError('remake needs at least one package folder',);
  return {
    command: 'remake',
    ...state,
  };
}
