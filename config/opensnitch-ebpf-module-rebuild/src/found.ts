// The repository's "a value, or nothing" answer, without a nullish union: the caller narrows once on `found`
// and every later read is the value alone.

/**
 A value that may be absent, narrowed once.
 */
export type Found<T,> = Readonly<{
  found: true;
  value: T;
}> | Readonly<{
  found: false;
}>;

/**
 Wraps a value that is there.

 @param value - the value

 @returns the found branch carrying it

 @example
 ```ts
 found(3,).value; // 3
 ```
 */
export function found<T,>(value: T,): Found<T> {
  return {
    found: true,
    value,
  };
}

/**
 The absent branch, as one shared value.
 */
export const ABSENT: Found<never> = {
  found: false,
};
