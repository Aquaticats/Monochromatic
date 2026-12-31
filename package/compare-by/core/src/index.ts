/**
 One owner for comparators built from named keys.

 `compareBy` applies each key in order, states how text is compared before a
 string key can pass the type system,
 and keeps each key's direction its own.
 The package README lists the comparators this package owns.

 @module
 */

export {
  compareBy,
  type CompareByDirection,
  type CompareByKey,
  type CompareByStringOrder,
} from './compare-by.ts';
