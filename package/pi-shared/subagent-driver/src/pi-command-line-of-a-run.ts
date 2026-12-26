/**
 Pi's command line for one start of a run: the mode, the extensions, the provider and model, the session and the words a caller
 added.

 The masking extension's words come first, then the main-checkout guard's and the ended-command notice's, so an operator's own
 arguments are read after them: Pi loads an explicitly named extension even with `--no-extensions`, so a run cannot be started with
 any of them left out by the arguments a caller adds.

 @module
 */

import type { DriverOptions, } from './driver-types.ts';

/**
 Builds Pi's command line. `--session` is its own word, so a path holding spaces stays one argument.

 The masking extension's words come first, then the main-checkout guard's, so an operator's own arguments are read after them: Pi
 loads an explicitly named extension even with `--no-extensions`, so a run cannot be started with either left out by the arguments
 a caller adds.

 @param options - options of this run

 @param maskingArguments - the words that load the extension masking this run's secret values

 @param mainCheckoutGuardArguments - the words that load the extension refusing a change of the main checkout

 The built-in grep and find tools are added with `--tools` so a run has plain search tools even when the owner's settings enable
 no extension that provides them.

 @returns the arguments for Pi

 @example
 ```ts
 const words = piCommandLineOf({ options, maskingArguments, mainCheckoutGuardArguments });
 ```
 */
export function piCommandLineOf({
  options,
  maskingArguments,
  mainCheckoutGuardArguments,
  sessionFile,
}: {
  readonly options: DriverOptions;
  readonly maskingArguments: readonly string[];
  readonly mainCheckoutGuardArguments: readonly string[];
  readonly sessionFile?: string;
},): readonly string[] {
  return [
    '--mode',
    'rpc',
    ...maskingArguments,
    ...mainCheckoutGuardArguments,
    '--provider',
    options.provider,
    '--model',
    options.model,
    // Plain grep and find stay enabled beside any extension's tools: a run must
    // not depend on an indexing extension for search, since that extension reads
    // the whole checkout into a content index.
    '--tools',
    '+grep,+find',
    ...(sessionFile === undefined ? [] : [
      '--session',
      sessionFile,
    ]),
    ...options.piArguments,
  ];
}
