/**
 The shape a parsed JSON value takes before a reader reads one of its fields.

 A data file is parsed as `unknown`, and a reader that read a field through a cast would take the compiler's word for a
 shape the file never promised. This guard is what the readers of the data files ask instead, so a file of another shape
 is refused by the name of its section rather than read as an object that holds no fields.

 @module
 */

/**
 Narrows a parsed JSON value to an object whose fields can be read by name.

 An array is no such object: a section written as a list is a shape the data file does not owe, and reading it as an
 object with no fields would answer an empty reading where the file owes a refusal.

 @param value - the value `JSON.parse` answered

 @returns whether the value is a JSON object whose fields can be read

 @example
 ```ts
 isAJsonObject({ placements: {} }); // true
 isAJsonObject([]); // false
 ```
 */
export function isAJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}
