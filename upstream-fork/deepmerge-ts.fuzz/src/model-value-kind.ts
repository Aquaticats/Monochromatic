import {
  expectedKindOf,
  NO_EXPECTED_KIND,
} from './expected-kind.ts';
import {
  isAnyMap,
  isAnySet,
  isObjectPrototype,
} from './realm.ts';

/**
 Merge category of a value, mirroring the documented type buckets.
 */
export type ValueKind = 'array' | 'map' | 'other' | 'record' | 'set';

/**
 Classify a value into its documented merge bucket. Plain and null-prototype
 objects are records; class instances, dates, and other objects are leaves.
 Buckets are realm-independent (`./realm.ts`): a Set or plain object from
 `node:vm` classifies like a local one. Objects with other prototypes that a
 generator registered (`./expected-kind.ts`) take the registered kind.

 @param value - Any merge input or output, inspected by prototype only.

 @returns Bucket that decides how the value merges.

 @example
 ```ts
 kindOf(Object.create(null)); // 'record'
 ```
 */
export function kindOf(value: unknown,): ValueKind {
  if (((typeof value) !== 'object') || (value === null))
    return 'other';
  if (Array.isArray(value,))
    return 'array';
  /**
   Kind a generator registered for this object, if any.
   */
  const expected = expectedKindOf(value,);
  if (expected !== NO_EXPECTED_KIND)
    return expected;
  /**
   Prototype deciding whether an object counts as a plain record.
   */
  const prototype: unknown = Object.getPrototypeOf(value,);
  if ((prototype === null) || isObjectPrototype(prototype,))
    return 'record';
  if (isAnySet(value,))
    return 'set';
  if (isAnyMap(value,))
    return 'map';
  return 'other';
}
