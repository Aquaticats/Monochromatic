/**
 Materialize a whole {@link TomlEditState} into a nested JS value, and
 navigate it by {@link TomlPath}.
 
 Folds top-level key-values and table sections into one object the same way
 `getStaticTOMLValue` folds an AST: dotted keys and `[a.b]` headers nest into
 objects, `[[foo]]` headers append objects to an array. Because it walks the
 current tree, reads reflect every prior mutation.
 
 The fold is prototype-safe: it builds a fresh root through {@link setDeep} /
 {@link recordAt}, which define keys as own properties, so a `__proto__` key
 round-trips as a normal own property.
 
 @module
 */

import { isUnknownArray, } from '@monochromatic-dev/type-guard-core/ts';

import type { TableNode, } from './document.ts';
import { headerKeysOf, } from './path.ts';
import type {
  TomlEditState,
  TomlPath,
} from './types.ts';
import {
  arrayToWriteInto,
  isRecord,
  type MadeHere,
  materializeValue,
  recordAt,
  setDeep,
  writeOwn,
} from './value-materialize.ts';

/**
 Sentinel for "no value at this path". A unique symbol so it never collides
 with a real materialized value (which may legitimately be `undefined`-free
 but never this symbol).
 */
export const MISSING: unique symbol = Symbol('toml-edit/document-navigate-path-missing',);

/**
 Materialize the whole document into a nested JS object.

 @param edit - Current document state whose blocks are folded into one object.

 @returns Root object.

 @example
 ```ts
 materializeDocument({ edit, },); // { title: 'x', tools: { bun: 'latest' } }
 ```
 */
export function materializeDocument(
  { edit, }: { readonly edit: TomlEditState; },
): Record<string, unknown> {
  /**
   Object every block is folded into.
   */
  const root: Record<string, unknown> = {};
  /**
   Records and arrays this fold made, which it may write into again.
   */
  const made: MadeHere = new WeakSet([root,],);
  for (const block of edit.blocks) {
    if (block.kind
      === 'filler')
      continue;
    if (block.kind
      === 'keyvalue') {
      setDeep({
        root,
        path: block.keySegments,
        value: materializeValue({ value: block.value, },),
        made,
      },);
      continue;
    }
    foldTable({
      root,
      table: block,
      made,
    },);
  }
  return root;
}

/**
 Append a fresh instance to the array at `path` and answer it, for an `[[foo]]`
 header. Anything but an array at the slot is replaced with a one-instance
 array.

 @param root - Document object being built.

 @param path - Header keys of the array of tables.

 @param made - Records and arrays the fold made.

 @returns Instance the table's body is written into.

 @mutates root - Appends to the array at `path`, creating what leads to it.

 @mutates made - Gains what is created.

 @example
 ```ts
 const instance = appendInstance({ root, path: ['item'], made, },);
 ```
 */
function appendInstance(
  {
    root,
    path,
    made,
  }: {
    readonly root: Record<string, unknown>;
    readonly path: readonly string[];
    readonly made: MadeHere;
  },
): Record<string, unknown> {
  /**
   Record holding the array.
   */
  const parent = recordAt({
    root,
    path: path.slice(
      0,
      -1,
    ),
    made,
  },);
  /**
   Key of the array in that record.
   */
  const key = String(path.at(-1,),);
  /**
   What stands at the key already, read own-only.
   */
  const existing = Object.hasOwn(
    parent,
    key,
  )
    ? parent[key]
    : undefined;
  /**
   Array the instance goes on: the one there, writable, or a fresh one.
   */
  const array = arrayToWriteInto({
    array: isUnknownArray(existing,) ? existing : [],
    made,
  },);
  /**
   Empty instance this header opens.
   */
  const instance: Record<string, unknown> = {};
  made.add(instance,);
  array.push(instance,);
  writeOwn({
    target: parent,
    key,
    value: array,
  },);
  return instance;
}

/**
 Fold one table section (standard or array-of-tables) into `root`.

 @param root - Document object the section folds into.

 @param table - Table section whose header and body entries are folded.

 @param made - Records and arrays the fold made.

 @mutates root - Writes the section's records and values.

 @mutates made - Gains what is created.

 @example
 ```ts
 foldTable({ root: {}, table, made, },);
 ```
 */
function foldTable(
  {
    root,
    table,
    made,
  }: {
    readonly root: Record<string, unknown>;
    readonly table: TableNode;
    readonly made: MadeHere;
  },
): void {
  /**
   Header keys both kinds fold their body entries under. Element indices are
   left out: blocks fold in document order, so the last element of each array
   passed through is the one this table belongs to, as in the printed text.
   */
  const header = headerKeysOf({ headerSegments: table.headerSegments, },);
  /**
   Record the body is written into, found once for the whole body: a fresh
   appended instance for an array-of-tables header, else the standard record.
   */
  const target = table.tableKind
    === 'array'
    ? appendInstance({
      root,
      path: header,
      made,
    },)
    : recordAt({
      root,
      path: header,
      made,
    },);
  for (const block of table.body) {
    if (block.kind
      !== 'keyvalue')
      continue;
    setDeep({
      root: target,
      path: block.keySegments,
      value: materializeValue({ value: block.value, },),
      made,
    },);
  }
}

/**
 Navigate `path` through a materialized root, returning {@link MISSING} when a
 segment does not resolve.
 
 @param root - Materialized document object to walk.
 
 @param path - Segment chain addressing the value to read.
 
 @returns Value at the path, or {@link MISSING}.
 
 @mutates root - `Object.hasOwn` can invoke caller-owned proxy descriptor hooks while navigating.
 
 @example
 ```ts
 navigate({ root, path: ['tools', 'bun'], },);
 ```
 */
export function navigate(
  {
    root,
    path,
  }: {
    readonly root: Readonly<Record<string, unknown>>;
    readonly path: TomlPath;
  },
): unknown {
  /**
   Cursor descending one segment per step; short-circuits to MISSING on a miss.
   */
  let cursor: unknown = root;
  for (const seg of path) {
    if (isUnknownArray(cursor,)) {
      if ((typeof seg) !== 'number')
        return MISSING;
      if ((seg < 0) || (seg >= cursor.length))
        return MISSING;
      cursor = cursor[seg];
      continue;
    }
    if (!isRecord(cursor,))
      return MISSING;
    /**
     Object property key for this segment, read own-only for prototype safety.
     */
    const key = String(seg,);
    if (!Object.hasOwn(
      cursor,
      key,
    ))
      return MISSING;
    cursor = cursor[key];
  }
  return cursor;
}
