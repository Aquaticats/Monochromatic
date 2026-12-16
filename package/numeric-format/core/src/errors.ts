/**
 Errors raised by the numeric formatters.
 
 @module
 */

/**
 Error raised when a formatter receives a value that has no finite display string.
 
 @example
 ```ts
 throw new NonFiniteNumberError({ formatter: 'formatBytes', value: Number.NaN });
 ```
 */
export class NonFiniteNumberError extends Error {
  /**
   Name of the formatter that rejected the value.
   
   @example
   ```ts
   error.formatter;
   ```
   */
  readonly formatter: string;

  /**
   Rejected input value.
   
   @example
   ```ts
   error.value;
   ```
   */
  readonly value: number;

  /**
   Creates an error naming the formatter and the rejected value.
   
   @param formatter - Formatter that rejected the value
   
   @param value - Rejected numeric input
   
   @example
   ```ts
   new NonFiniteNumberError({ formatter: 'formatDuration', value: Number.POSITIVE_INFINITY });
   ```
   */
  public constructor({
    formatter,
    value,
  }: {
    readonly formatter: string;
    readonly value: number;
  },) {
    super(`${formatter} requires a finite number, received ${String(value,)}`,);
    this.name = 'NonFiniteNumberError';
    this.formatter = formatter;
    this.value = value;
  }
}
