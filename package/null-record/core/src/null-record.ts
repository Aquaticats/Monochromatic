/**
 Builds a keyed record that inherits nothing.

 Keys from outside a program,
 such as parsed file contents,
 response headers,
 or environment names,
 can spell `__proto__`,
 `constructor`,
 or `toString`.
 A record with no prototype keeps every such key as an ordinary own property
 and answers nothing for a key it was not given.

 @module
 */

/**
 Builds a record with no prototype,
 so keys such as `__proto__` and `constructor` from untrusted input cannot reach
 `Object.prototype`.

 @typeParam TKey - Key type the record is read and written with.

 @typeParam TValue - Value type stored under each key.

 @returns an empty record whose only properties are the ones assigned to it


 @remarks Prototype methods are absent by design,
 so `record.hasOwnProperty` throws.
 Use `Object.hasOwn(record, key)` at call sites that need the check.
 Absent keys read as `undefined` at runtime; check membership with
 `Object.hasOwn` where absence matters.

 @example
 ```ts
 import { nullRecord, } from '@monochromatic-dev/null-record-core';

 const record = nullRecord<string, string>();
 record['__proto__'] = 'value';
 Object.getPrototypeOf(record); // null
 Object.hasOwn(record, '__proto__'); // true
 ```
 */
export function nullRecord<
  TKey extends PropertyKey = string,
  TValue = unknown,
  >(): Record<TKey, TValue> {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Object.create(null) returns `any`; the caller's type parameters name the record shape
  return Object.create(null,) as Record<TKey, TValue>;
}
