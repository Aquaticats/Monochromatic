/**
 The extremes of a list of timings, shared by the measurements of this package.

 @module
 */

/**
 Smallest of a list of timings,
 folded one element at a time
 so no unbounded argument list reaches a call.

 @param values - Timings to fold; at least one

 @returns Smallest value,
 or the positive infinity placeholder when the list is empty

 @example
 ```ts
 smallest([3, 1, 2,],); // 1
 ```
 */
export function smallest(values: readonly number[],): number {
  /**
   Smallest value seen so far.
   */
  let best = Number.POSITIVE_INFINITY;
  for (const value of values) {
    if (value < best) best = value;
  }
  return best;
}

/**
 Largest of a list of timings,
 folded one element at a time
 so no unbounded argument list reaches a call.

 @param values - Timings to fold; at least one

 @returns Largest value,
 or the negative infinity placeholder when the list is empty

 @example
 ```ts
 largest([3, 1, 2,],); // 3
 ```
 */
export function largest(values: readonly number[],): number {
  /**
   Largest value seen so far.
   */
  let worst = Number.NEGATIVE_INFINITY;
  for (const value of values) {
    if (value > worst) worst = value;
  }
  return worst;
}
