/**
 Whether a parsed JSON value is a plain record rather than an array or a primitive.

 @module
 */

/**
 Whether `value` is a plain record.

 @param value - candidate value

 @returns whether `value` is an object and not an array

 @example
 ```ts
 isRecord({ name: 'x' }); // true
 isRecord([]); // false
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}
