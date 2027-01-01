/**
 Small value readers shared by the advisor call modules: non-blank text with a
 domain sentinel for absence, and the user path options builders pass to the
 settings, ledger and finder readers.

 @module
 */

import type { AdvisorUserPathOptions, } from './advisor-user-paths.ts';

//region Constants

/**
 Sentinel returned when a value is absent, not a string, or blank.
 */
export const NOT_A_NON_BLANK_STRING: unique symbol = Symbol(
  'advisor/not-a-non-blank-string',
);

//endregion Constants

//region Public API

/**
 Read a non-blank string, returning a sentinel when none exists.

 @param value - candidate value from the environment or request metadata

 @returns the string when it has non-whitespace text, otherwise {@link NOT_A_NON_BLANK_STRING}

 @example
 ```ts
 nonBlankText('  '); // NOT_A_NON_BLANK_STRING
 ```
 */
export function nonBlankText(value: unknown,): string | typeof NOT_A_NON_BLANK_STRING {
  if ((typeof value) !== 'string')
    return NOT_A_NON_BLANK_STRING;
  if (value
    .trim()
    .length
    === 0)
    return NOT_A_NON_BLANK_STRING;
  return value;
}

/**
 Resolve options passed to the settings, ledger and finder readers.

 @param home - optional home folder override

 @param environment - environment holding folder overrides

 @returns user path options with home present only when supplied

 @example
 ```ts
 userPathOptionsOf({ home: '/home/owner', environment: {} });
 ```
 */
export function userPathOptionsOf(
  {
    home,
    environment,
  }: {
    readonly home?: string;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
  },
): AdvisorUserPathOptions {
  return {
    environment,
    ...(home === undefined ? {} : { home, }),
  };
}

//endregion Public API
