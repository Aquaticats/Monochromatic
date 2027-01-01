/**
 Lookups a schema definition is read through, each made once for a definition.

 Both a definition and the values that are read through it come from the file,
 so preparing or searching a definition's fields again for every value takes
 the product of the two.

 @module
 */

import type {
  KiwiEnum,
  KiwiStruct,
  KiwiStructField,
} from './types.ts';

/**
 Fields of each message by wire tag, made once for a definition however many
 messages of it are read: making it for every message takes fields times
 messages, and both come from the file.
 */
const FIELDS_BY_TAG = new WeakMap<KiwiStruct, ReadonlyMap<number, KiwiStructField>>();

/**
 Names of each enum's values, made once for a definition: searching the fields
 for every value takes fields times values.
 */
const NAMES_BY_VALUE = new WeakMap<KiwiEnum, ReadonlyMap<number, string>>();

/**
 Fields of a message by the tag that precedes each on the wire. Of two fields
 with one tag the later counts.

 @param def - Message definition

 @returns Its fields by tag

 @mutates def - Remembered, so its fields are read once.

 @example
 ```ts
 const field = fieldsByTagOf(def,).get(1,);
 ```
 */
export function fieldsByTagOf(def: KiwiStruct,): ReadonlyMap<number, KiwiStructField> {
  /**
   Lookup made for this definition before, if any.
   */
  const known = FIELDS_BY_TAG.get(def,);
  if (known !== undefined)
    return known;
  /**
   Lookup made now.
   */
  const made = new Map(def.fields
    .map(function fieldEntry(field,): readonly [
      number,
      KiwiStructField
    ] {
      return [
        field.value,
        field,
      ];
    },),);
  FIELDS_BY_TAG.set(
    def,
    made,
  );
  return made;
}

/**
 Names of an enum by value. Of two fields with one value the first names it.

 @param definition - Enum definition

 @returns Its names by value

 @mutates definition - Remembered, so its fields are read once.

 @example
 ```ts
 const name = namesByValueOf(definition,).get(0,);
 ```
 */
export function namesByValueOf(definition: KiwiEnum,): ReadonlyMap<number, string> {
  /**
   Lookup made for this definition before, if any.
   */
  const known = NAMES_BY_VALUE.get(definition,);
  if (known !== undefined)
    return known;
  /**
   Lookup made now.
   */
  const made = new Map<number, string>();
  for (const field of definition.fields) {
    if (!made.has(field.value,))
      made.set(
        field.value,
        field.name,
      );
  }
  NAMES_BY_VALUE.set(
    definition,
    made,
  );
  return made;
}
