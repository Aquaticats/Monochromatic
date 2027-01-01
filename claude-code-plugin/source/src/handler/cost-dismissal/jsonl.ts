/**
 Shared sentinel for JSONL parsing across the cost-dismissal modules.

 Absence is modeled with {@link NOT_PARSED},
 never with a `| undefined` union.

 @module
 */

/**
 Sentinel returned when a line does not parse into its record shape.
 */
const NOT_PARSED: unique symbol = Symbol('cost-dismissal/jsonl-not-parsed',);

/**
 Reports whether a parsed JSON value is a record rather than a primitive or array.

 @param value - parsed JSON value under test

 @returns whether the value is a non-null object that is not an array

 @example
 ```ts
 isRecord({ type: 'assistant' }); // => true
 isRecord(42); // => false
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

export {
  isRecord,
  NOT_PARSED,
};
