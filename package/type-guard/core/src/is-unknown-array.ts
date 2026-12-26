/**
 Narrows an untrusted value to a read-only array of unknown items.

 @module
 */

/**
 Returns whether a value is an array, narrowing it to `readonly unknown[]`.

 The accepted set is exactly `Array.isArray`'s, which narrows to the mutable
 `unknown[]`; a value that arrived as `unknown` has not been validated past
 being an array, so this guard keeps the view read-only. Callers that want to
 change the array build a new one instead.

 @param value - Candidate value, usually straight from `JSON.parse` or a
 parsed state file.

 @returns Whether value is an array the caller may read elements from.

 @example
 ```ts
 isUnknownArray([1]); // true
 isUnknownArray({}); // false
 ```
 */
export function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}
