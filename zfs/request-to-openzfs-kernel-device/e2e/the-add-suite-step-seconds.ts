// Measuring one add-suite step's seconds, rounded to one decimal for the timing log.

//region Constants

/**
 Milliseconds in one second, for turning a clock difference into seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Tenths in one second, for rounding a step duration to one decimal.
 */
const TENTHS_PER_SECOND = 10;

//endregion Constants

//region Measuring a step

/**
 Seconds since a start, rounded to one decimal for the timing log.

 @param startedAt - milliseconds the step started at

 @returns seconds with one decimal

 @example
 ```ts
 secondsSince(startedAt);
 ```
 */
export function secondsSince(startedAt: number,): number {
  return Math.round(((Date.now() - startedAt) / MILLISECONDS_PER_SECOND) * TENTHS_PER_SECOND,)
    / TENTHS_PER_SECOND;
}

//endregion Measuring a step
