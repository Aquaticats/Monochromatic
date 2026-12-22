/**
 Field readers for validating a committed scenario object.

 Each reader returns either the checked value or the absence sentinel, and
 throws a scenario error naming the field when a present value has the wrong
 shape.
 */

import { ScenarioError, } from './errors.ts';
import type { UnknownRecord, } from './unknown-record.ts';

/**
 Sentinel for an optional scenario field that is absent.

 @example
 ```ts
 const label = optionalString({ record, field: 'label', where });
 if (label !== ABSENT) { label.trim(); }
 ```
 */
export const ABSENT: unique symbol = Symbol('absent optional scenario field',);

/**
 Reads an optional positive integer field.

 @param record - object holding the field
 
 @param field - field name
 
 @param where - step or scenario description used in the error

 @returns the value, or {@link ABSENT} when the field is absent

 @example
 ```ts
 const timeout = optionalPositiveInteger({ record, field: 'timeoutMs', where });
 ```
  */
export function optionalPositiveInteger({
  record,
  field,
  where,
}: {
  readonly record: UnknownRecord;
  readonly field: string;
  readonly where: string;
},): number | typeof ABSENT {
  /**
   Raw field value read from the record.
   */
  const value = record[field];
  if (value === undefined) {
    return ABSENT;
  }
  if (((typeof value) !== 'number')
    || (!Number.isInteger(value,))
    || (value <= 0))
    throw new ScenarioError(`${where}: "${field}" must be a positive integer`,);
  return value;
}

/**
 Reads an optional non-negative integer field.

 @param record - object holding the field
 
 @param field - field name
 
 @param where - step or scenario description used in the error

 @returns the value, or {@link ABSENT} when the field is absent

 @example
 ```ts
 const code = optionalNonNegativeInteger({ record, field: 'code', where });
 ```
  */
export function optionalNonNegativeInteger({
  record,
  field,
  where,
}: {
  readonly record: UnknownRecord;
  readonly field: string;
  readonly where: string;
},): number | typeof ABSENT {
  /**
   Raw field value read from the record.
   */
  const value = record[field];
  if (value === undefined) {
    return ABSENT;
  }
  if (((typeof value) !== 'number')
    || (!Number.isInteger(value,))
    || (value < 0))
    throw new ScenarioError(`${where}: "${field}" must be a non-negative integer`,);
  return value;
}

/**
 Reads an optional string field.

 @param record - object holding the field
 
 @param field - field name
 
 @param where - step or scenario description used in the error

 @returns the value, or {@link ABSENT} when the field is absent

 @example
 ```ts
 const label = optionalString({ record, field: 'label', where });
 ```
  */
export function optionalString({
  record,
  field,
  where,
}: {
  readonly record: UnknownRecord;
  readonly field: string;
  readonly where: string;
},): string | typeof ABSENT {
  /**
   Raw field value read from the record.
   */
  const value = record[field];
  if (value === undefined) {
    return ABSENT;
  }
  if ((typeof value) !== 'string')
    throw new ScenarioError(`${where}: "${field}" must be a string`,);
  return value;
}

/**
 Reads a required non-empty string field.

 @param record - object holding the field
 
 @param field - field name
 
 @param where - step or scenario description used in the error

 @returns the non-empty string

 @example
 ```ts
 const name = requiredString({ record, field: 'name', where: 'scenario' });
 ```
  */
export function requiredString({
  record,
  field,
  where,
}: {
  readonly record: UnknownRecord;
  readonly field: string;
  readonly where: string;
},): string {
  /**
   Raw field value read from the record.
   */
  const value = record[field];
  if (((typeof value) !== 'string') || (value.length === 0))
    throw new ScenarioError(`${where}: "${field}" must be a non-empty string`,);
  return value;
}
