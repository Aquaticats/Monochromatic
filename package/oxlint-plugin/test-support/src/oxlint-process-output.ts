import dedent from 'string-dedent';

/**
 Oxlint process output shapes, parse failures and failed-spawn output recovery.

 @module
 */

//region Oxlint process output
// What an oxlint run printed and the command line that printed it, the error
// for output that is not the JSON the runner asked for, and the reader that
// rescues output nano-spawn attaches to a non-zero exit.

/**
 Text oxlint printed, and the command line that printed it.

 EXPORTED FOR ITS TESTS, per `XPT`: it is the return type of {@link outputFromSpawnError}, which the unit tests
 call directly, so the type has to be nameable from the built artifact.
 */
export type OxlintProcessOutput = {
  /**
   Command line oxlint was started with, as nano-spawn reports it.
   */
  readonly command: string;
  /**
   Captured standard output.
   */
  readonly stdout: string;
  /**
   Captured standard error.
   */
  readonly stderr: string;
};

/**
 Error thrown when oxlint prints text that is not the JSON the runner asked for.

 Oxlint prints a failure text instead of JSON when it cannot load a plugin or read its config, such as when a
 plugin's `createOnce` throws, so the message carries the whole output for the reader to act on.
 */
export class OxlintOutputParseError extends Error {
  /**
   Builds the error from the run that printed the text.

   @param params - target, config and process output of the run, and the JSON parse failure

   @example
   ```ts
   new OxlintOutputParseError({ target, fixtureConfig, output, cause });
   ```
   */
  constructor(
    params: {
      readonly target: string;
      readonly fixtureConfig: string;
      readonly output: OxlintProcessOutput;
      readonly cause: unknown;
    },
  ) {
    /**
     Run details the message reports.
     */
    const {
      target,
      fixtureConfig,
      output,
      cause,
    } = params;
    super(
      dedent`
        oxlint did not print JSON while linting ${target} with the config ${fixtureConfig}.
        Command: ${output.command}
        Standard output:
        ${output.stdout}
        Standard error:
        ${output.stderr}
      `,
      { cause, },
    );
    this.name = 'OxlintOutputParseError';
  }
}

/**
 Text the guard throws when the value a failed oxlint spawn rejected with carries no standard output.

 A value that is not an object and an object without a `stdout` property are the same failure to the caller, so one
 condition reports both and the message has one owner.
 */
const SPAWN_STDOUT_MISSING_MESSAGE = 'oxlint spawn failure did not expose stdout.';

/**
 Returns the output nano-spawn stores on errors when oxlint exits non-zero.

 EXPORTED FOR ITS TESTS, per `XPT`. Every decision about a failed spawn lives here: which values count as carrying
 stdout, which do not, and what the command line and standard error fall back to. `runOxlintFixture` reaches it
 only through a real oxlint process, which cannot be made to reject with a value that is not an object, so the guard
 would stay unexercised through the runner.

 @param error - thrown value from `spawn`

 @returns captured stdout, with stderr and the command line when nano-spawn stored them

 @throws {@link Error} naming the missing stdout, with the thrown value as `cause`, when it carries none

 @example
 ```ts
 const output = outputFromSpawnError({ error });
 ```
 */
export function outputFromSpawnError({ error, }: { readonly error: unknown; },): OxlintProcessOutput {
  if (
    ((typeof error) !== 'object') || (error === null)
      || (!('stdout' in error))
  ) {
    throw new Error(
      SPAWN_STDOUT_MISSING_MESSAGE,
      { cause: error, },
    );
  }
  /**
   Captured process stdout attached by nano-spawn.
   */
  const { stdout, } = error;
  if ((typeof stdout) !== 'string') {
    throw new Error(
      'oxlint spawn failure stdout was not a string.',
      { cause: error, },
    );
  }
  return {
    command: ('command' in error) && ((typeof error.command) === 'string') ? error.command : 'oxlint',
    stdout,
    stderr: ('stderr' in error) && ((typeof error.stderr) === 'string') ? error.stderr : '',
  };
}

//endregion Oxlint process output
