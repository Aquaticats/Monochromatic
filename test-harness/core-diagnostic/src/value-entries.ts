/**
 Shared value entry readers, scalar text renderers, and the unrepresentable
 marker used by the one-line renderer, the canonical key walk, and the
 difference walk.

 @module
 */

//region One-line value render

/**
 Marker rendered in place of a value whose read or rendering throws,
 so one hostile getter or proxy trap never derails the failure formatter.
 */
export const UNREPRESENTABLE = '[unrepresentable]';

/**
 Renders a number,
 keeping the sign of zero and naming the non-finite spellings so `+0`
 against `-0` and `NaN` against `1` read apart.

 @param value - number to render

 @returns Number text

 @example
 ```ts
 numberText(-0,); // '-0'
 ```
 */
export function numberText(value: number,): string {
  if (Object.is(
    value,
    -0,
  ))
    return '-0';
  if (value === 0)
    return '+0';
  return String(value,);
}

/**
 Renders a function by name so two named functions with one body read apart
 from one anonymous function.

 @param name - function name read; absent where the function is anonymous

 @returns `[Function: name]` or `[Function]`

 @example
 ```ts
 functionText({ name: 'go', },); // '[Function: go]'
 ```
 */
export function functionText({ name, }: { readonly name?: string; },): string {
  return (name !== undefined) && (name !== '')
    ? `[Function: ${name}]`
    : '[Function]';
}

/**
 The indexed entries of an array-like value (array, arguments object,
 or typed array),
 read through one guarded view so the dispatch never casts inline.

 @param value - array-like value read

 @returns Entries by index

 @mutates value - `Array.from` may invoke an iterator or proxy trap.

 @example
 ```ts
 arrayLikeEntries([1, 2,],); // [1, 2]
 ```
 */
export function arrayLikeEntries(value: object,): readonly unknown[] {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Array', 'Arguments', or a typed-array class, all array-like at runtime
  return Array.from(value as ArrayLike<unknown>,);
}

/**
 The bytes an `ArrayBuffer` or `DataView` holds,
 read through one guarded view so byte renders and byte diffs agree.

 @param value - byte-bearing value read

 @returns Byte values

 @mutates value - Buffer reads may invoke proxy traps.

 @example
 ```ts
 byteEntries(new Uint8Array([1,],),); // [1]
 ```
 */
export function byteEntries(value: object,): readonly number[] {
  if (value instanceof DataView)
    return [...new Uint8Array(
      value.buffer,
      value.byteOffset,
      value.byteLength,
    )];
  if (value instanceof ArrayBuffer)
    return [...new Uint8Array(value,)];
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'ArrayBuffer' or 'DataView'; the instanceof guards above catch same-realm values and this covers cross-realm ones
  return [...new Uint8Array(value as ArrayBuffer,)];
}

/**
 The entries of a kind-confirmed `Map`,
 read through one guarded view so the dispatch never casts inline.

 @param value - map value read

 @returns Map entries

 @mutates value - Map reads may invoke proxy traps.

 @example
 ```ts
 mapEntries(new Map([[1, 'a',],],),); // Map { 1 => 'a' }
 ```
 */
export function mapEntries(value: object,): ReadonlyMap<unknown, unknown> {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Map'
  return value as ReadonlyMap<unknown, unknown>;
}

/**
 The items of a kind-confirmed `Set`,
 read through one guarded view so the dispatch never casts inline.

 @param value - set value read

 @returns Set items

 @mutates value - Set iteration may invoke proxy traps.

 @example
 ```ts
 setEntries(new Set([1,],),); // [1]
 ```
 */
export function setEntries(value: object,): readonly unknown[] {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Set'
  return [...(value as ReadonlySet<unknown>)];
}

/**
 A kind-confirmed `Date`,
 read through one guarded view so date rendering never casts inline.

 @param value - date value read

 @returns Date view

 @mutates value - Later `toJSON` may invoke a user hook.
 
 @example
 ```ts
 dateValue(new Date(0,),);
 ```
 */
export function dateValue(value: object,): Date {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'Date'
  return value as Date;
}

/**
 Renders a kind-confirmed `RegExp` as its literal,
 through one guarded view so the dispatch never casts inline.

 @param value - regular expression read

 @returns `/source/flags` rendering

 @mutates value - Source and flags reads may invoke proxy traps.
 
 @example
 ```ts
 regExpText(/a/,); // '/a/'
 ```
 */
export function regExpText(value: object,): string {
  /* oxlint-disable typescript/no-unsafe-type-assertion -- callers dispatch on `valueKind`, which returned 'RegExp' */
  /**
   Kind-confirmed expression,
   read once so the source and flags below cannot disagree.
   */
  const pattern = value as RegExp;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  return `/${pattern.source}/${pattern.flags}`;
}

/**
 Renders a date by its ISO text,
 naming `Invalid Date` where no time exists.

 @param value - date to render

 @returns Date rendering

 @mutates value - `toJSON` may invoke a user hook.

 @example
 ```ts
 dateText(new Date(0,),); // '1970-01-01T00:00:00.000Z'
 ```
 */
export function dateText(value: Date,): string {
  /**
   ISO text of the date,
   absent exactly when the date holds no valid time.
   */
  const json = value.toJSON();
  return json ?? 'Invalid Date';
}

/**
 Prints an error message field,
 keeping an absent or non-string message visible as a marker.

 @param message - message field read

 @returns Message text or marker

 @mutates message - `String` conversion may invoke `Symbol.toPrimitive`, `toString`, or `valueOf`.
 
 @example
 ```ts
 messageText('boom',); // 'boom'
 ```
 */
export function messageText(message: unknown,): string {
  if ((typeof message) === 'string')
    return message;
  if (((typeof message) === 'number') || ((typeof message) === 'boolean')
    || ((typeof message) === 'bigint'))
    return String(message,);
  return message === undefined
    ? '<no message>'
    : '<unprintable message>';
}

/**
 The own enumerable string and symbol keys of a record,
 in the order chai's deep equality compares them.
 Non-enumerable keys stay out since deep equality ignores them.

 @param value - record to read

 @returns Own enumerable keys

 @mutates value - `Reflect.ownKeys` and the enumerability read may invoke proxy traps.

 @example
 ```ts
 enumerableKeys({ a: 1, },); // ['a']
 ```
 */
export function enumerableKeys(value: object,): (string | symbol)[] {
  /**
   Enumerable own keys in `Reflect.ownKeys` order,
   filtered through `propertyIsEnumerable` so hidden keys drop out.
   */
  const keys: (string | symbol)[] = [];
  for (const key of Reflect.ownKeys(value,)) {
    if (Object.prototype
      .propertyIsEnumerable
      .call(
      value,
      key,
      ))
      keys.push(key,);
  }
  return keys;
}
