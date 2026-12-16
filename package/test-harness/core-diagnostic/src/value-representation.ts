/**
 Value kinds and one-line renders for the failure difference walker in
 `value-difference.ts`.

 A "role" is how the differ compares two values of one kind:
 text by lines,
 ordered lists and typed buffers copy-for-copy with order,
 unordered collections copy-for-copy without order,
 records key by key,
 and leaves by identity or scalar equality.
 Kinds outside their role's reach render as leaves.

 @module
 */

import {
  readProperty,
} from './harness-frames.ts';
import {
  BYTE_KINDS,
  valueKind,
} from './value-kinds.ts';
import {
  enumerableKeys,
  renderValue,
} from './value-rendering.ts';

export {
  valueKind,
  valueRole,
} from './value-kinds.ts';
export {
  arrayLikeEntries,
  byteEntries,
  enumerableKeys,
  mapEntries,
  renderValue,
  setEntries,
} from './value-rendering.ts';

//region Side summary for kind mismatches

/**
 Describes one side of a kind mismatch.
 Scalars render whole since they are small by nature;
 containers name their kind and size so a large container never floods a line
 that already answers how the kinds differ.

 @param value - mismatched side

 @returns Side description

 @mutates value - Kind and size reads may invoke getters or proxy traps.

 @example
 ```ts
 describeSide([1, 2,],); // 'Array of 2 items'
 describeSide(3,);       // '3'
 ```
 */
export function describeSide(value: unknown,): string {
  /**
   Kind of the mismatched side,
   read once so the size lookup below names one unit per family.
   */
  const kind = valueKind(value,);
  if ((typeof value) === 'string')
    return `String of ${value.length} characters`;
  if (((typeof value) !== 'object') || (value === null))
    return renderValue(value,);
  if ((kind === 'Array') || (kind === 'Arguments'))
    return sizedText({
      value,
      kind,
      sizeKey: 'length',
      unit: 'items',
    },);
  if (BYTE_KINDS.has(kind,))
    return sizedText({
      value,
      kind,
      sizeKey: 'byteLength',
      unit: 'bytes',
    },);
  if (kind.endsWith('Array',))
    return sizedText({
      value,
      kind,
      sizeKey: 'length',
      unit: 'items',
    },);
  if ((kind === 'Map') || (kind === 'Set'))
    return sizedText({
      value,
      kind,
      sizeKey: 'size',
      unit: 'entries',
    },);
  if (kind === 'Object')
    return `Object with ${enumerableKeys(value,)
      .length} keys`;
  return renderValue(value,);
}

/**
 Names a container's kind and size,
 keeping the size read defensive so a malformed value degrades to its bare
 kind instead of throwing mid-diagnosis.

 @param value - container to size

 @param kind - kind label already read

 @param sizeKey - property holding the count

 @param unit - what the count counts

 @returns `Kind of N unit` or the bare kind

 @mutates value - The size read may invoke a getter or proxy trap.
 */
function sizedText({
  value,
  kind,
  sizeKey,
  unit,
}: {
  readonly value: object;
  readonly kind: string;
  readonly sizeKey: string;
  readonly unit: string;
},): string {
  /**
   Container size read defensively,
   absent when the property is missing or not a number.
   */
  const size = readProperty({
    source: value,
    key: sizeKey,
  },);
  return (typeof size) === 'number'
    ? `${kind} of ${size} ${unit}`
    : kind;
}

//endregion Side summary for kind mismatches
