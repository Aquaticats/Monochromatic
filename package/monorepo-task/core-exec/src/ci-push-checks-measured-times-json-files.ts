/**
 Reading and rewriting the JSON data files that hold measured times, and checking every value is a whole number of
 milliseconds.
 */

/**
 One whole number from a parsed JSON value.

 @param value - the parsed value

 @param label - what the value names, for the error

 @returns the whole number

 @throws Error when the value is not a non-negative safe integer

 @example
 ```ts
 wholeNumberInJson(1, 'a'); // 1
 ```
 */
function wholeNumberInJson(value: unknown, label: string,): number {
  if (((typeof value) !== 'number') || (!Number.isSafeInteger(value,)) || (value < 0)) throw new Error(
    `measured time of ${label} is not a whole number`,
  );
  return value;
}

/**
 Whether a parsed JSON value is an object with keys and values, and no array or null.

 @param value - the parsed value

 @returns whether it is an object

 @example
 ```ts
 isJsonObject({}); // true
 ```
 */
function isJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 The values of one JSON object of numbers, by key.

 @param text - the JSON file's text

 @returns the numbers by key

 @throws Error when the JSON holds anything but whole numbers

 @example
 ```ts
 jsonValuesOf('{"a": 1}'); // Map { 'a' => 1 }
 ```
 */
export function jsonValuesOf(text: string,): ReadonlyMap<string, number> {
  /**
   The parsed value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isJsonObject(parsed,)) throw new Error('measured-time JSON is not an object',);
  /**
   The numbers found so far.
   */
  const values = new Map<string, number>();
  for (const [key, value,] of Object.entries(parsed,)) values.set(
    key,
    wholeNumberInJson(
      value,
      key,
    ),
  );
  return values;
}

/**
 A record of numbers from a map, keys in the order the map holds them.

 @param values - the numbers by key

 @returns the record

 @example
 ```ts
 numberRecordOf(new Map([['b', 2], ['a', 1]]));
 ```
 */
function numberRecordOf(values: ReadonlyMap<string, number>,): Record<string, number> {
  /**
   The record.
   */
  const record: Record<string, number> = {};
  for (const [key, value,] of values) record[key] = value;
  return record;
}

/**
 A JSON data file rewritten from the values given, keys in the order the map holds them.

 @param values - every key and its number

 @returns the JSON text

 @example
 ```ts
 renewedJsonValuesText(new Map([['b', 2], ['a', 1]]));
 ```
 */
export function renewedJsonValuesText(values: ReadonlyMap<string, number>,): string {
  return `${JSON.stringify(
    numberRecordOf(values,),
    undefined,
    2,
  )}\n`;
}

/**
 The values of a nested JSON object of numbers, by outer and inner key.

 @param text - the JSON file's text

 @returns the numbers by outer key and inner key

 @throws Error when the JSON holds anything but nested whole numbers

 @example
 ```ts
 nestedJsonValuesOf('{"a": {"b": 1}}');
 ```
 */
export function nestedJsonValuesOf(text: string,): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The parsed value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isJsonObject(parsed,)) throw new Error('measured-time JSON is not an object',);
  /**
   The tables found so far.
   */
  const values = new Map<string, ReadonlyMap<string, number>>();
  for (const [outer, inner,] of Object.entries(parsed,)) {
    if (!isJsonObject(inner,)) throw new Error(`measured times of ${outer} are not an object`,);
    /**
     This outer key's inner numbers.
     */
    const innerValues = new Map<string, number>();
    for (const [name, value,] of Object.entries(inner,)) innerValues.set(
      name,
      wholeNumberInJson(
        value,
        `${outer}/${name}`,
      ),
    );
    values.set(
      outer,
      innerValues,
    );
  }
  return values;
}

/**
 A nested JSON data file rewritten from the values given, keys in the order the map holds them at each level.

 @param values - every outer key and its inner values

 @returns the JSON text

 @example
 ```ts
 renewedNestedJsonText(new Map([['a', new Map([['b', 1]])]]));
 ```
 */
export function renewedNestedJsonText(values: ReadonlyMap<string, ReadonlyMap<string, number>>,): string {
  /**
   The nested record.
   */
  const record: Record<string, Record<string, number>> = {};
  for (const [outer, inner,] of values) record[outer] = numberRecordOf(inner,);
  return `${JSON.stringify(
    record,
    undefined,
    2,
  )}\n`;
}
