/**
 Narrowing for JSON-like objects whose fields are read without trusting them.

 Shared by the cast parser, the scenario validator, the comparison and the
 recording flow.
 */

/**
 A JSON-like object with unknown fields, read-only at every level this module
 relies on.
 */
export type UnknownRecord = Readonly<Record<string, unknown>>;

/**
 Whether a value is a non-array object whose fields can be read by name.

 @param value - unknown value to narrow

 @returns whether the value is an {@link UnknownRecord}

 @example
 ```ts
 if (isUnknownRecord(parsed)) { parsed.version; }
 ```
 */
export function isUnknownRecord(value: unknown,): value is UnknownRecord {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value));
}
