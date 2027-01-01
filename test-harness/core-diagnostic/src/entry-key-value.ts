/**
 Evaluates one value into the canonical key stack, pushing child instructions
 for containers and a finished key for leaves and cycles.

 @module
 */

import {
  readProperty,
} from './harness-frames.ts';
import {
  identityKey,
  type EntryKeyRegistry,
} from './entry-key-registry.ts';
import {
  openContainer,
  type KeyFrame,
} from './entry-key-frames.ts';
import {
  arrayLikeEntries,
  byteEntries,
  enumerableKeys,
  mapEntries,
  renderValue,
  setEntries,
} from './value-representation.ts';
import {
  valueKind,
} from './value-kind.ts';

//region Canonical entry key

/**
 Evaluates one value into the results stack,
 pushing combine and child instructions for containers.

 @param value - value to key

 @param frames - pending instructions

 @param results - finished keys in evaluation order

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @param registry - shared identity table for reference kinds

 @throws Error when a value of an unhandled typeof reaches the worker

 @mutates value - Keying may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates frames - Pushes combine and child instructions for containers.

 @mutates results - Pushes a finished key for leaves and cycles.

 @mutates openStack - Opens containers.

 @mutates openIndex - Mirrors {@link openStack}.

 @mutates registry - Reference kinds mint identity tokens.
 
 @example
 ```ts
 evaluateKeyValue({ value: 1, frames, results, openStack, openIndex, registry, });
 ```
 */
export function evaluateKeyValue({
  value,
  frames,
  results,
  openStack,
  openIndex,
  registry,
}: {
  readonly value: unknown;
  readonly frames: KeyFrame[];
  readonly results: string[];
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
  readonly registry: EntryKeyRegistry;
},): void {
  if (value === null) {
    results.push('null',);
    return;
  }
  if ((typeof value) === 'string') {
    results.push(`s:${JSON.stringify(value,)}`,);
    return;
  }
  if ((typeof value) === 'number') {
    results.push(`n:${numberKey(value,)}`,);
    return;
  }
  if ((typeof value) === 'bigint') {
    results.push(`i:${value.toString()}`,);
    return;
  }
  if ((typeof value) === 'boolean') {
    results.push(`b:${String(value,)}`,);
    return;
  }
  if (value === undefined) {
    results.push('undefined',);
    return;
  }
  if ((typeof value) === 'symbol') {
    results.push(`y:${identityKey({
      value,
      registry,
    },)}`,);
    return;
  }
  if ((typeof value) === 'function') {
    results.push(`f:${identityKey({
      value,
      registry,
    },)}`,);
    return;
  }
  if ((typeof value) !== 'object') {
    throw new Error(`unreachable: typeof ${typeof value} was not handled`,);
  }
  /**
   Position of the object on the open stack when it is an ancestor, undefined otherwise.
   */
  const cyclePosition = openIndex.get(value,);
  if (cyclePosition !== undefined) {
    results.push(`c:${cyclePosition}`,);
    return;
  }
  /**
   Kind label choosing how this object keys.
   */
  const tag = valueKind(value,);
  if ((tag === 'Array') || (tag === 'Arguments')
    || (tag === 'ArrayBuffer')
    || (tag === 'DataView')
    || tag.endsWith('Array',)) {
    openContainer({
      value,
      openStack,
      openIndex,
    },);
    /**
     Entries or bytes to key for this array-like kind.
     */
    const entries = ((tag === 'ArrayBuffer') || (tag === 'DataView'))
      ? byteEntries(value,)
      : arrayLikeEntries(value,);
    frames.push({
      kind: 'combineList',
      container: value,
      prefix: tag === 'Array'
        ? 'A:['
        : (tag === 'Arguments'
          ? 'G:['
          : `T:${tag}:[`),
      count: entries.length,
    },);
    for (let index = entries.length - 1; index >= 0; index -= 1) {
      frames.push({
        kind: 'evaluate',
        value: entries[index],
      },);
    }
    return;
  }
  if (tag === 'Map') {
    openContainer({
      value,
      openStack,
      openIndex,
    },);
    /**
     Snapshot of the map entries in iteration order.
     */
    const pairs = [...mapEntries(value,),];
    frames.push({
      kind: 'combineMap',
      container: value,
      count: pairs.length,
    },);
    for (let index = pairs.length - 1; index >= 0; index -= 1) {
      /**
       One map entry to key, when the index is in range.
       */
      const pair = pairs[index];
      if (pair === undefined)
        continue;
      frames.push(
        {
          kind: 'evaluate',
          value: pair[1],
        },
        {
          kind: 'evaluate',
          value: pair[0],
        }
      );
    }
    return;
  }
  if (tag === 'Set') {
    openContainer({
      value,
      openStack,
      openIndex,
    },);
    /**
     Set items to key.
     */
    const items = setEntries(value,);
    frames.push({
      kind: 'combineSet',
      container: value,
      count: items.length,
    },);
    for (let index = items.length - 1; index >= 0; index -= 1) {
      frames.push({
        kind: 'evaluate',
        value: items[index],
      },);
    }
    return;
  }
  if ((tag === 'Promise') || (tag === 'WeakMap')
    || (tag === 'WeakSet')) {
    results.push(`w:${identityKey({
      value,
      registry,
    },)}`,);
    return;
  }
  if ((tag === 'Date') || (tag === 'RegExp')
    || (tag === 'Error')
    || (tag === 'String')
    || (tag === 'Number')
    || (tag === 'Boolean')) {
    results.push(`L:${renderValue(value,)}`,);
    return;
  }
  openContainer({
    value,
    openStack,
    openIndex,
  },);
  /**
   Own enumerable record keys to key, sorted inside the record key.
   */
  const keys = enumerableKeys(value,);
  frames.push({
    kind: 'combineRecord',
    container: value,
    keyCount: keys.length,
  },);
  for (let index = keys.length - 1; index >= 0; index -= 1) {
    /**
     One record key to key, when the index is in range.
     */
    const key = keys[index];
    if (key === undefined)
      continue;
    frames.push(
      {
        kind: 'evaluateProperty',
        source: value,
        key,
      },
      {
        kind: 'evaluate',
        value: key,
      }
    );
  }
}

/**
 The canonical key of a number,
 keeping `NaN`,
 `+0`,
 and `-0` apart since chai's deep equality treats each as its own value.

 @param value - number to key

 @returns Number key

 @example
 ```ts
 numberKey(-0,); // '-0'
 ```
 */
function numberKey(value: number,): string {
  if (Number.isNaN(value,))
    return 'NaN';
  if (Object.is(
    value,
    -0,
  ))
    return '-0';
  return String(value,);
}


//endregion Canonical entry key
