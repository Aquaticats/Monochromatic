// The median of a list of numbers, averaging the two middle values of an even-length list.
// What: the middle value of an odd-length sorted list, or the midpoint of the two middle values of an even-length list.
// Why: the watch-scope and idle-cost reports print a median, and taking the upper middle sample of an even-length list
//      overstated it.
// Tested in median.test.ts.

/**
 Median of a list of numbers, in any order.

 @param values - the samples to summarise; the list is copied and not changed

 @returns the median, or undefined when the list is empty

 @example
 ```ts
 median([1, 2]); // 1.5
 median([3, 1, 2]); // 2
 ```
 */
export function median(values: readonly number[]): number | undefined {
  if (values.length === 0) return undefined;
  /**
   The sorted value.
   */
  const sorted = [...values].toSorted(function sortLeft(
    left,
    right
  ) { return left - right; });
  /**
   The middle value.
   */
  const middle = Math.floor(sorted.length / 2);
  // An odd-length list has one middle sample; an even-length list has two and their midpoint is the median.
  if ((sorted.length % 2)
    === 1) return sorted[middle];
  return ((sorted[middle - 1] ?? 0) + (sorted[middle] ?? 0)) / 2;
}
