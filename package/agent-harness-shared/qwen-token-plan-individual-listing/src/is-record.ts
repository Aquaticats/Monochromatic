/**
 The narrow every external read in this package starts from.

 It lives in its own module because the build step that writes the generated
 facts file reads external data too, and importing the listing mapping for this
 one predicate would load the facts table, which needs the file the step has
 not written yet. @module
 */

//region Public API

/**
 Narrow one external value to a plain record, the shape every external read
 starts from; arrays and null describe no object of named fields.

 @param value - value read out of external JSON

 @returns `true` when `value` carries named fields

 @example
 ```ts
 const body = isRecord(decoded) ? decoded : {};
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value));
}

//endregion Public API
