/**
 Reads a positive integer fuzz run count from one environment variable.

 A missing or empty variable takes the caller's documented default, while a
 malformed value or an explicit zero throws so a campaign that would run no
 property does not pass silently.

 @module
 */

//region Error

/**
 Error thrown when a fuzz run-count variable holds a value that is not a
 plain positive integer, including an explicit request for zero runs.
 */
export class FuzzRunCountError extends Error {
  /**
   @param message - Refusal naming the variable and the offending value.
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'FuzzRunCountError';
  }
}

//endregion Error

//region Reading

/**
 Reads a fuzz run count from an environment variable.

 @param variable - Environment variable to read.

 @param defaultRuns - Documented run count used when the variable is missing
   or empty.

 @returns Positive integer run count.

 @throws {@link FuzzRunCountError} When the variable holds a malformed value
   or asks for zero runs.

 @example
 ```ts
 const fuzzRuns = fuzzRunCount({
   variable: 'PIFY_FORK_FUZZ_RUNS',
   defaultRuns: 200,
 });
 ```
 */
export function fuzzRunCount({
  variable,
  defaultRuns,
}: {
  readonly variable: string;
  readonly defaultRuns: number;
},): number {
  /**
   Raw value from the environment.
   */
  const raw = process.env[variable];
  if (raw === undefined)
    return defaultRuns;
  /**
   Raw value with surrounding whitespace removed.
   */
  const trimmed = raw.trim();
  if (trimmed === '')
    return defaultRuns;
  /**
   Numeric reading of the trimmed value.
   */
  const parsed = Number(trimmed,);
  if (!Number.isSafeInteger(parsed,)) {
    throw new FuzzRunCountError(`${variable} must be a positive integer, got ${JSON.stringify(raw,)}`,);
  }
  if (String(parsed,) !== trimmed) {
    throw new FuzzRunCountError(`${variable} must be a plain decimal positive integer, got ${JSON.stringify(raw,)}`,);
  }
  if (parsed === 0) {
    throw new FuzzRunCountError(`${variable} asks for zero runs, which would test nothing; it must be a positive integer`,);
  }
  if (parsed < 0) {
    throw new FuzzRunCountError(`${variable} must be a positive integer, got ${JSON.stringify(raw,)}`,);
  }
  return parsed;
}

//endregion Reading
