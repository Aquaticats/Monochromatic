/**
 Reads the command line into parsed arguments, or the one sentence saying why
 the parser refused it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
// TODO: deprecate Optique
import type { Message, } from '@optique/core/message';
// TODO: deprecate Optique
import { runSync, } from '@optique/run';

import { REFUSAL_EXIT_STATUS, } from './branch-scan-exit-status.ts';
import { HELP_FOOTER, } from './help-footer.ts';
import {
  parser,
  type MvmArgs,
} from './index-parsers.ts';

/**
 The parsed command line, or the refusal sentence the parser answered.
 */
export type ParsedCommandLine =
  | {
    readonly args: MvmArgs;
    readonly ok: true;
  }
    | {
      readonly ok: false;
      readonly refusal: string;
    };

/**
 Parses the arguments left after the infrastructure flags.

 @param brief - one-line description of the program, shown in help

 @param filteredArgs - arguments with the infrastructure flags already stripped

 @returns the parsed command line, or the refusal sentence

 @example
 ```ts
 const parsed = parseTheCommandLine({ brief, filteredArgs: ['sizes'] });
 ```
 */
export function parseTheCommandLine({
  brief,
  filteredArgs,
}: {
  readonly brief: Message;
  readonly filteredArgs: readonly string[];
},): ParsedCommandLine {
  try {
    return {
      args: runSync(
        parser,
        {
          programName: 'mvm',
          ...(filteredArgs[0] === 'scan-a-branch' ? { errorExitCode: REFUSAL_EXIT_STATUS, } : {}),
          args: [...filteredArgs,],
          help: 'option',
          aboveError: 'help',
          brief,
          footer: HELP_FOOTER,
        },
      ),
      ok: true,
    };
  }
  catch (error) {
    return {
      ok: false,
      refusal: caughtValueText(error,),
    };
  }
}
