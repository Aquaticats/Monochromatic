/**
 Error thrown when a deadline expires before the raced promise settles.
 
 Callers distinguish a deadline failure from the promise's own rejection with
 `instanceof TimeoutError` rather than by matching the message text.
 
 @module
 */

/**
 Deadline failure naming how long the wait was and what it waited for.
 
 @example
 ```ts
 try {
   await withTimeout({ promise, ms: 100, label: 'load', },);
 } catch (error) {
   if (error instanceof TimeoutError)
     reportTimeout(error.ms, error.label);
 }
 ```
 */
export class TimeoutError extends Error {
  /**
   Deadline duration in milliseconds that expired.
   */
  readonly ms: number;

  /**
   Human-readable label of the operation that timed out.
   */
  readonly label: string;

  /**
   Build a deadline failure carrying the deadline and label.
   
   @param ms - Deadline duration in milliseconds that expired
   
   @param label - Human-readable label of the operation that timed out
   */
  constructor(
    {
      ms,
      label,
    }: {
      readonly label: string;
      readonly ms: number;
    },
  ) {
    super(`Timed out after ${String(ms,)}ms: ${label}`,);
    this.name = 'TimeoutError';
    this.ms = ms;
    this.label = label;
  }
}
