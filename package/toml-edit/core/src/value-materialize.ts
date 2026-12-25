/**
 Materialize a {@link ValueNode} (and dotted-key chains) into plain JS.
 
 Reads (`tomlGetValue` / `tomlHas` / `tomlKeys`) walk the current tree and
 materialize the addressed node, so they always agree with what `tomlStringify`
 would emit.
 
 Materialized objects are built prototype-safely, and no value held by the
 document is written to: every key is defined as a property (never plain
 assignment) and every read goes through {@link Object.hasOwn}, so a
 `__proto__` key becomes a normal own property instead of mutating a prototype.
 A build writes into the records it made itself instead of copying them for
 each key, which would take the square of the number of keys.
 
 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import { isUnknownArray, } from '@monochromatic-dev/type-guard-core/ts';

import type { ValueNode, } from './document.ts';
import { assertValueDepth, } from './nesting-depth.ts';

/**
 Whether `value` is a plain (non-array) object record.
 
 @param value - Candidate whose object-ness decides whether descent continues
   into it or replaces it with a fresh table.
 
 @returns Whether `value` is a non-null, non-array object.
 
 @example
 ```ts
 isRecord({},); // true
 isRecord([],); // false
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  return (value !== null) && ((typeof value) === 'object')
    && (!Array.isArray(value,));
}

/**
 Objects and arrays one materialization made itself, and so may write into.
 A value the document holds, such as a date, is never among them.
 */
export type MadeHere = WeakSet<object>;

/**
 Write `value` at `key` of `target` as an own data property.

 `Object.defineProperty` rather than assignment, so a `__proto__` key becomes
 an own property instead of invoking the prototype setter.

 @param target - Record being built.

 @param key - Property name written, safe for `__proto__` and friends.

 @param value - Value stored at `key`.

 @mutates target - Defines the property, which can invoke proxy hooks.

 @example
 ```ts
 writeOwn({ target: record, key: 'b', value: 2, },);
 ```
 */
export function writeOwn(
  {
    target,
    key,
    value,
  }: {
    readonly target: Record<string, unknown>;
    readonly key: string;
    readonly value: unknown;
  },
): void {
  Object.defineProperty(
    target,
    key,
    {
      configurable: true,
      enumerable: true,
      value,
      writable: true,
    },
  );
}

/**
 The record that keys below `value` are written into: `value` itself when this
 materialization made it, else a copy of it, or a fresh record when it is none.

 Copying once keeps a value held by the document unwritten, and writing into
 the same record from then on keeps the whole build in proportion to the
 document rather than to its square.

 @param value - What stands where a record is needed.

 @param made - Records and arrays this materialization made.

 @returns Record that may be written into.

 @mutates made - Gains the record when one is created.

 @example
 ```ts
 const record = recordToWriteInto({ value: undefined, made, },);
 ```
 */
function recordToWriteInto(
  {
    value,
    made,
  }: {
    readonly value: unknown;
    readonly made: MadeHere;
  },
): Record<string, unknown> {
  if (isRecord(value,) && made.has(value,))
    return value;
  /**
   Own copy of the record found there, empty when there was none.
   */
  const record: Record<string, unknown> = isRecord(value,) ? { ...value, } : {};
  made.add(record,);
  return record;
}

/**
 Whether this materialization made `holder.array`, and so may write into it:
 only arrays it made itself are ever added to `made`.

 @param holder - Array found at a slot, and the record of what was made.

 @returns Whether the array may be written into.

 @example
 ```ts
 isArrayMadeHere({ array: [], made, },); // false
 ```
 */
function isArrayMadeHere(
  holder: {
    readonly array: readonly unknown[];
    readonly made: MadeHere;
  },
): holder is {
  readonly array: unknown[];
  readonly made: MadeHere;
} {
  return holder.made
    .has(holder.array,);
}

/**
 The array at a slot, as one this materialization may write into: the array
 itself when it made it, else a copy.

 @param array - Array found at the slot.

 @param made - Records and arrays this materialization made.

 @returns Array that may be written into.

 @mutates made - Gains the copy when one is made.

 @example
 ```ts
 const own = arrayToWriteInto({ array: [1,], made, },);
 ```
 */
export function arrayToWriteInto(
  {
    array,
    made,
  }: {
    readonly array: readonly unknown[];
    readonly made: MadeHere;
  },
): unknown[] {
  /**
   The array with the record it is looked up in, so the guard narrows both.
   */
  const holder = {
    array,
    made,
  };
  if (isArrayMadeHere(holder,))
    return holder.array;
  /**
   Own copy of the array found there.
   */
  const copy = [...array,];
  made.add(copy,);
  return copy;
}

/**
 Walk `path` down from `root`, making each record on the way, and answer the
 record the next key is written into.

 A segment that holds an array steps into the array's last element, since a
 sub-table belongs to the last element of an array of tables. Iterative over
 the flat `path`, and reads use {@link Object.hasOwn}, so a `__proto__` segment
 is a normal own property.

 @param root - Record the walk starts from.

 @param path - Segments to walk.

 @param made - Records and arrays this materialization made.

 @returns Record at the end of the walk.

 @mutates root - Creates or copies each record and array on the way.

 @mutates made - Gains each record and array created.

 @example
 ```ts
 recordAt({ root: {}, path: ['a', 'b'], made, },); // the record at a.b
 ```
 */
export function recordAt(
  {
    root,
    path,
    made,
  }: {
    readonly root: Record<string, unknown>;
    readonly path: readonly (string | number)[];
    readonly made: MadeHere;
  },
): Record<string, unknown> {
  /**
   Record reached so far.
   */
  let cursor = root;
  for (const segment of path) {
    /**
     Property name of this segment.
     */
    const key = String(segment,);
    /**
     Existing child, read own-only so a `__proto__` segment cannot reach the prototype.
     */
    const existing = Object.hasOwn(
      cursor,
      key,
    )
      ? cursor[key]
      : undefined;
    if (isUnknownArray(existing,)) {
      /**
       Array the walk passes through, writable.
       */
      const array = arrayToWriteInto({
        array: existing,
        made,
      },);
      /**
       Last element of the array, which the sub-table belongs to.
       */
      const last = recordToWriteInto({
        value: nonNullishOrThrow(array.at(-1,),),
        made,
      },);
      array[array.length - 1] = last;
      writeOwn({
        target: cursor,
        key,
        value: array,
      },);
      cursor = last;
      continue;
    }
    /**
     Record at this segment, writable.
     */
    const child = recordToWriteInto({
      value: existing,
      made,
    },);
    if (child !== existing) {
      writeOwn({
        target: cursor,
        key,
        value: child,
      },);
    }
    cursor = child;
  }
  return cursor;
}

/**
 Set `value` at nested `path` below `root`, writing into the records on the way.

 @param root - Record being built.

 @param path - Segment chain addressing the slot to set; empty sets nothing.

 @param value - Value written at `path`.

 @param made - Records and arrays this materialization made.

 @mutates root - Writes the value and creates the records on the way to it.

 @mutates made - Gains each record and array created.

 @example
 ```ts
 setDeep({ root: {}, path: ['a', 'b'], value: 1, made, },); // root is { a: { b: 1 } }
 ```
 */
export function setDeep(
  {
    root,
    path,
    value,
    made,
  }: {
    readonly root: Record<string, unknown>;
    readonly path: readonly (string | number)[];
    readonly value: unknown;
    readonly made: MadeHere;
  },
): void {
  /**
   Final segment; the ones before it are records to walk.
   */
  const lastSegment = path.at(-1,);
  if (lastSegment === undefined)
    return;
  writeOwn({
    target: recordAt({
      root,
      path: path.slice(
        0,
        -1,
      ),
      made,
    },),
    key: String(lastSegment,),
    value,
  },);
}

/**
 Materialize a value node to its plain JS value.
 
 @param value - Value node whose materialized JS value reads return.
 
 @returns Computed JS value.
 
 @example
 ```ts
 materializeValue({ value: kv.value, },); // 42 | 'x' | [1,2] | { a: 1 }
 ```
 */
export function materializeValue({
  value,
  depth = 0,
}: {
  readonly value: ValueNode;
  readonly depth?: number;
},): unknown {
  if (value.kind
    === 'scalar')
    return value.jsValue;
  if (value.kind
    === 'array') {
    assertValueDepth({ depth, },);
    return value.elements
      .map(function each(el,) {
        return materializeValue({
          value: el,
          depth: depth + 1,
        },);
      },);
  }
  assertValueDepth({ depth, },);
  /**
   Plain object the inline table's entries are written into.
   */
  const table: Record<string, unknown> = {};
  /**
   What this fold made, so a dotted key writes into the table it opened before.
   */
  const made: MadeHere = new WeakSet([table,],);
  for (const entry of value.entries) {
    setDeep({
      root: table,
      path: entry.keySegments,
      value: materializeValue({
        value: entry.value,
        depth: depth + 1,
      },),
      made,
    },);
  }
  return table;
}
