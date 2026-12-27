/**
 The bounds of one Windows machine exec through PowerShell Direct: how long
 this computer waits for the session to open and the command to start, and how
 long it waits before trying once more when the session never handed the
 command over. Tests move both through the environment.

 @module
 */

//region Constants

/**
 Environment variable naming the milliseconds a Windows exec waits for its
 command to start before reporting that its result is unknown.
 */
export const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV = 'MVM_WINDOWS_EXEC_START_TIMEOUT_MS';

/**
 Environment variable naming the milliseconds between the first session-open
 failure and the one more try, when the command had not started.
 */
export const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV = 'MVM_WINDOWS_EXEC_RETRY_DELAY_MS';

/**
 Longest this computer waits for a Windows exec's session to open and its
 command to start, unless the environment says otherwise.
 */
const DEFAULT_START_TIMEOUT_MS = 60_000;

/**
 Milliseconds between the first session-open failure and the one more try,
 unless the environment says otherwise.
 */
const DEFAULT_RETRY_DELAY_MS = 2_000;

//endregion Constants

//region Readers

/**
 Reads one positive whole number from an environment variable, or the default.

 @param variable - environment variable to read

 @param fallback - value used when the variable is unset or empty

 @returns the number
 */
function positiveNumber({
  fallback,
  variable,
}: {
  readonly fallback: number;
  readonly variable: string;
},): number {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[variable] ?? '';
  if (value === '')
    return fallback;
  /**
   The number the variable names.
   */
  const number = Number(value,);
  return ((Number.isInteger(number,)) && (number > 0)) ? number : fallback;
}

/**
 Longest this computer waits for a Windows exec's session to open and its
 command to start.

 @returns milliseconds, from the environment when set

 @example
 ```ts
 windowsMachineExecStartTimeoutMs(); // 60000
 ```
 */
export function windowsMachineExecStartTimeoutMs(): number {
  return positiveNumber({
    fallback: DEFAULT_START_TIMEOUT_MS,
    variable: WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
  },);
}

/**
 Milliseconds between the first session-open failure and the one more try when
 the command had not started.

 @returns milliseconds, from the environment when set

 @example
 ```ts
 windowsMachineExecRetryDelayMs(); // 2000
 ```
 */
export function windowsMachineExecRetryDelayMs(): number {
  return positiveNumber({
    fallback: DEFAULT_RETRY_DELAY_MS,
    variable: WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV,
  },);
}

//endregion Readers
