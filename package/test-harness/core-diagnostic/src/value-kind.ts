/**
 Value kinds and comparison roles for the failure difference walker.

 A "role" is how the differ compares two values of one kind:
 text by lines,
 ordered lists and typed buffers copy-for-copy with order,
 unordered collections copy-for-copy without order,
 records key by key,
 and leaves by identity or scalar equality.
 Kinds outside their role's reach render as leaves.

 @module
 */

/**
 Characters before the kind name inside `Object.prototype.toString`
 output (`'[object '.length`),
 sized as a named constant so tag slicing names what it cuts.
 */
const TYPED_TAG_PREFIX_LENGTH = 8;

/**
 Kinds whose values carry bytes rather than entries:
 an `ArrayBuffer` holds bytes directly,
 a `DataView` holds a window onto them.
 */
export const BYTE_KINDS: ReadonlySet<string> = new Set([
  'ArrayBuffer',
  'DataView',
],);

/**
 Kinds compared as one opaque value rather than walked key by key:
 time and pattern kinds by their payload,
 errors by name,
 message,
 and own enumerable keys,
 boxed primitives by their inner value alone
 (chai ignores extra boxed props),
 and reference kinds by identity.
 */
const LEAF_KINDS: ReadonlySet<string> = new Set([
  'null',
  'Date',
  'RegExp',
  'Error',
  'String',
  'Number',
  'Boolean',
  'Promise',
  'WeakMap',
  'WeakSet',
],);

//region Value kinds

/**
 The display kind of a value, matching how chai's deep equality groups it:
 boxed primitives keep their box kind,
 class instances read as `Object` since chai ignores constructor identity,
 and errors get their own kind since chai compares their message.

 @param value - value read

 @returns Kind label such as `Array`,
   `Uint8Array`,
   `Object`,
   or `number`

 @mutates value - Tag reads may invoke `Symbol.toStringTag` getters or proxy traps.

 @example
 ```ts
 valueKind([1,]);       // 'Array'
 valueKind(new Map(,),); // 'Map'
 ```
 */
export function valueKind(value: unknown,): string {
  if (value === null)
    return 'null';
  if ((typeof value) !== 'object')
    return typeof value;
  if (Array.isArray(value,))
    return 'Array';
  /**
   Object tag of the value,
   read after the real-array check since an object inheriting
   `Array.prototype` claims `Array` without being one.
   */
  const tag = Object.prototype
    .toString
    .call(value,)
    .slice(
    TYPED_TAG_PREFIX_LENGTH,
    -1,
    );
  return tag === 'Array'
    ? 'ArrayLike'
    : tag;
}

/**
 How the differ walks two values of the same kind.
 `text` splits into lines,
 `ordered` compares entries copy-for-copy with order,
 `unordered` compares entries copy-for-copy without order,
 `record` compares keys,
 and `leaf` renders both values on one line.

 @param value - value read

 @returns Role name for the value's kind

 @example
 ```ts
 valueRole(new Set([1,],),); // 'unordered'
 ```
 */
export function valueRole(value: unknown,): 'text' | 'ordered' | 'unordered' | 'record' | 'leaf' {
  /**
   Kind of the value read once,
   so each family below names its member kinds in one place.
   */
  const kind = valueKind(value,);
  if (kind === 'string')
    return 'text';
  if ((kind === 'Array') || (kind === 'Arguments'))
    return 'ordered';
  /**
   Whether the kind names a typed-array class,
   checked by suffix since each element type brings its own class name.
   */
  const isTypedArray = kind
    .endsWith('Array',);
  if (BYTE_KINDS.has(kind,) || isTypedArray)
    return 'ordered';
  if ((kind === 'Map') || (kind === 'Set'))
    return 'unordered';
  if ((typeof value) !== 'object')
    return 'leaf';
  if (LEAF_KINDS.has(kind,))
    return 'leaf';
  return 'record';
}

//endregion Value kinds
