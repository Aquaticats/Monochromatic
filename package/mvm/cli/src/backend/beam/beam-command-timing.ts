/**
 Shared millisecond settings and environment overrides for the Beam command
 start watch.

 @module
 */

//region Constants

/**
 Milliseconds in one second, the unit the messages show a bound in.
 */
export const MILLISECONDS_PER_SECOND: number = 1_000;

//endregion Constants

//region Helpers

/**
 Reads a positive millisecond bound from an environment variable, keeping the
 default on unset, empty or unusable values.

 @param name - environment variable name

 @param fallback - default bound

 @returns the bound in milliseconds

 @example
 ```ts
 const bound = millisecondsFromEnv({ fallback: 20_000, name: 'MVM_BEAM_COMMAND_START_WAIT_MS' });
 ```
 */
export function millisecondsFromEnv({
  fallback,
  name,
}: {
  readonly fallback: number;
  readonly name: string;
},): number {
  /**
   Value parsed from the variable.
   */
  const parsed = Number(process.env[name] ?? '',);
  return (Number.isFinite(parsed,) && (parsed > 0)) ? parsed : fallback;
}

/**
 Shows one millisecond bound in whole seconds for a message.

 @param milliseconds - bound in milliseconds

 @returns the bound in seconds as text

 @example
 ```ts
 const seconds = wholeSecondsOf(20_000);
 ```
 */
export function wholeSecondsOf(milliseconds: number,): string {
  return String(Math.round(milliseconds / MILLISECONDS_PER_SECOND,),);
}

//endregion Helpers
