/**
 Pi's command line for one start of a run: the mode, the extensions this package loads, the provider and the model, the session it
 resumes, and the words the caller added.

 Kept in a file of its own because the line holds three extensions now, beside the guard's and the masking's.

 @module
 */

import type { DriverOptions, } from './driver-types.ts';

/**
 Builds Pi's command line. `--session` is its own word, so a path holding spaces stays one argument.

 The masking extension's words come first, then the main-checkout guard's, then the words that load the extension giving a command's
 standard error a file, so an operator's own arguments are read after them: Pi loads an explicitly named extension even with
 `--no-extensions`, so a run cannot be started with any of the three left out by the arguments a caller adds.

 @param options - options of this run

 @param maskingArguments - the words that load the extension masking this run's secret values

 @param mainCheckoutGuardArguments - the words that load the extension refusing a change of the main checkout

 @param standardErrorFileArguments - the words that load the extension giving a command's standard error a file

 @returns the arguments for Pi

 @example
 ```ts
 const words = piCommandLine({ options, maskingArguments: [], mainCheckoutGuardArguments: [], standardErrorFileArguments: [], });
 ```
 */
export function piCommandLine({
  options,
  maskingArguments,
  mainCheckoutGuardArguments,
  standardErrorFileArguments,
  sessionFile,
}: {
  readonly options: DriverOptions;
  readonly maskingArguments: readonly string[];
  readonly mainCheckoutGuardArguments: readonly string[];
  readonly standardErrorFileArguments: readonly string[];
  readonly sessionFile?: string;
},): readonly string[] {
  return [
    '--mode',
    'rpc',
    ...maskingArguments,
    ...mainCheckoutGuardArguments,
    ...standardErrorFileArguments,
    '--provider',
    options.provider,
    '--model',
    options.model,
    ...(sessionFile === undefined ? [] : [
      '--session',
      sessionFile,
    ]),
    ...options.piArguments,
  ];
}
