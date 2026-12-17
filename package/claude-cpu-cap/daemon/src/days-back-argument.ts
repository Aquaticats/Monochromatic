/**
 Parsing of the summarize-samples CLI look-back argument.
 
 @module claude-cpu-cap-days-back-argument
 */

/**
 Look-back window in days when the argument is omitted.
 */
export const DEFAULT_DAYS_BACK = 1;

/**
 Raised when the days-back argument is blank or not a positive finite number.
 */
export class DaysBackArgumentError extends Error {
  /**
   Creates one invalid days-back argument error.
   
   @param raw - argument text that was rejected
   
   @example
   ```ts
   new DaysBackArgumentError('abc');
   ```
   */
  public constructor(raw: string,) {
    super(`days-back must be a positive finite number, got ${JSON.stringify(raw,)}; pass a number of days, for example ${
      String(DEFAULT_DAYS_BACK,)
    }`,);
    this.name = 'DaysBackArgumentError';
  }
}

/**
 Parses the optional days-back argument for summarize-samples.
 
 @param raw - first CLI argument text, absent when the argument is omitted
 
 @returns positive finite number of days, or {@link DEFAULT_DAYS_BACK} when omitted
 
 @throws DaysBackArgumentError when the argument is blank or not a positive finite number
 
 @example
 ```ts
 parseDaysBack('7'); // 7
 ```
 */
export function parseDaysBack(raw?: string,): number {
  if (raw === undefined)
    return DEFAULT_DAYS_BACK;
  /**
   Number parsed from the argument text.
   */
  const value = Number(raw,);
  if (
    (raw.trim() === '')
      || (!Number.isFinite(value,))
      || (value <= 0)
  )
    throw new DaysBackArgumentError(raw,);
  return value;
}
