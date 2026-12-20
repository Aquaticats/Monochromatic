/**
 The closed option set of `start-held-batches-at-the-writers-pace`, kept beside its command so that file stays within its line
 budget while one shared parser carries the refusals.

 @module
 */

import { parseCommandLine, } from './parse-command-line-options.ts';

/**
 The command line's options, parsed and refused by the package's one parser.

 @param commandLine - the arguments after the program name

 @param usage - the command's usage line, named in a refusal

 @param errorOf - builds the command's own error

 @example
 ```ts
 parseHeldBatchStarterCommandLine({ commandLine: ['--gate=true',], usage: USAGE, errorOf, });
 ```
 */
export function parseHeldBatchStarterCommandLine({
  commandLine,
  usage,
  errorOf,
}: {
  readonly commandLine: readonly string[];
  readonly usage: string;
  readonly errorOf: (message: string) => Error;
},): void {
  parseCommandLine({
    commandLine,
    options: {
      'waiting-folder': { type: 'string', },
      'started-folder': { type: 'string', },
      gate: { type: 'string', },
      launcher: { type: 'string', },
      'runs-folder': { type: 'string', },
      'checkout-folder': { type: 'string', },
      'resume-log': { type: 'string', },
      'resume-unit': { type: 'string', },
      'ceiling-rounds': { type: 'string', },
      'pass-seconds': { type: 'string', },
      passes: { type: 'string', },
      'launcher-seconds': { type: 'string', },
      'deadline-seconds': { type: 'string', },
    },
    usage,
    errorOf,
  },);
}
