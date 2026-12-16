/**
 Canonical entry keys for the copy-for-copy list difference in
 `list-difference.ts`.

 Two values share a key exactly when they should pair up in the multiset
 walk:
 primitives by value with the spellings apart that chai's deep
 equality keeps apart (`NaN` against `NaN` equal,
 `+0` against `-0` not),
 containers by canonical rendering with record keys,
 map entries,
 and set items sorted so order never changes a key,
 and reference kinds (functions,
 symbols,
 promises,
 weak collections) by identity through a shared registry.

 @module
 */

import {
  readProperty,
} from './harness-frames.ts';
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

//region Identity registry

/**
 Shared identity table for reference kinds,
 so one function or symbol seen from both sides of a comparison receives one
 key and two distinct same-named functions never pair up.
 */
export type EntryKeyRegistry = {
  /**
   Tokens already assigned, by reference.
   */
  readonly identities: Map<object | symbol, string>;
  /**
   Token counter for references seen next.
   */
  next: number;
};

/**
 Creates a registry to pass through one difference computation.
 Keys are only comparable within one registry.

 @returns Fresh identity registry

 @example
 ```ts
 const registry = createEntryKeyRegistry();
 ```
 */
export function createEntryKeyRegistry(): EntryKeyRegistry {
  return {
    identities: new Map(),
    next: 0,
  };
}

/**
 The identity token of a reference-kind value,
 minted once per registry so the same reference keys alike on both sides.

 @param value - function, symbol, promise, or weak collection

 @param registry - shared identity table

 @returns Stable token for the reference

 @mutates registry - First sight of a value assigns its token.
 */
function identityKey({
  value,
  registry,
}: {
  readonly value: object | symbol;
  readonly registry: EntryKeyRegistry;
},): string {
  /**
   Token already assigned to this reference, if any.
   */
  const existing = registry.identities
    .get(value,);
  if (existing !== undefined)
    return existing;
  /**
   Fresh token for a reference seen for the first time.
   */
  const minted = `#${registry.next}`;
  registry.identities
    .set(
    value,
    minted,
    );
  registry.next += 1;
  return minted;
}

//endregion Identity registry

//region Canonical entry key

/**
 The canonical key of one value,
 equal for exactly the values a copy-for-copy difference should pair.

 Cycles mark their position in the open stack so same-shape cycles key
 alike and a cycle against a flat value never does.

 @param value - value to key

 @param registry - shared identity table for reference kinds

 @returns Canonical key string

 @mutates value - Keying may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates registry - Reference kinds mint identity tokens.

 @example
 ```ts
 const registry = createEntryKeyRegistry();
 entryKey({ value: { a: 1, b: 2, }, registry, });
 // equals entryKey({ value: { b: 2, a: 1, }, registry, })
 ```
 */
export function entryKey({
  value,
  registry,
}: {
  readonly value: unknown;
  readonly registry: EntryKeyRegistry;
},): string {
  return keyValue({
    value,
    registry,
  },);
}

/**
 Instruction on the iterative key-building stack.
 */
type KeyFrame =
  | {
    readonly kind: 'evaluate';
    readonly value: unknown;
  }
  | {
    readonly kind: 'evaluateProperty';
    readonly source: object;
    readonly key: string | symbol;
  }
  | {
    readonly kind: 'combineList';
    readonly container: object;
    readonly prefix: string;
    readonly count: number;
  }
  | {
    readonly kind: 'combineMap';
    readonly container: object;
    readonly count: number;
  }
  | {
    readonly kind: 'combineSet';
    readonly container: object;
    readonly count: number;
  }
  | {
    readonly kind: 'combineRecord';
    readonly container: object;
    readonly keyCount: number;
  };

/**
 Iterative worker behind {@link entryKey},
 carrying open containers in the walk state so a self-referential value marks
 its cycle position instead of recursing forever, and a deep spine never
 overflows the call stack.

 @param value - value to key

 @param registry - shared identity table for reference kinds

 @returns Canonical key string

 @mutates value - Keying may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates registry - Reference kinds mint identity tokens.
 */
function keyValue({
  value,
  registry,
}: {
  readonly value: unknown;
  readonly registry: EntryKeyRegistry;
},): string {
  /**
   Finished child keys in evaluation order.
   */
  const results: string[] = [];
  /**
   Containers still being keyed above the current value, for cycle positions.
   */
  const openStack: object[] = [];
  /**
   Position of each open container in {@link openStack}, so a cycle lookup is one map read.
   */
  const openIndex = new Map<object, number>();
  /**
   Pending instructions; flattened so deep values need no call stack.
   */
  const frames: KeyFrame[] = [
    {
      kind: 'evaluate',
      value,
    },
  ];

  while (frames.length > 0) {
    const frame = frames.pop();
    if (frame === undefined)
      continue;
    processKeyFrame({
      frame,
      frames,
      results,
      openStack,
      openIndex,
      registry,
    },);
  }

  return results[0] ?? '';
}

/**
 Processes one instruction on the iterative key stack.

 @param frame - instruction to execute

 @param frames - pending instructions

 @param results - finished child keys in evaluation order

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @param registry - shared identity table for reference kinds

 @throws Error when a value of an unhandled typeof reaches the worker

 @mutates frame.value - Evaluation may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates frames - Pushes child and combine instructions.

 @mutates results - Pushes completed keys and consumes child keys when combining.

 @mutates openStack - Opens and closes containers.

 @mutates openIndex - Mirrors {@link openStack}.

 @mutates registry - Reference kinds mint identity tokens.
 */
function processKeyFrame({
  frame,
  frames,
  results,
  openStack,
  openIndex,
  registry,
}: {
  readonly frame: KeyFrame;
  readonly frames: KeyFrame[];
  readonly results: string[];
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
  readonly registry: EntryKeyRegistry;
},): void {
  if (frame.kind === 'evaluate') {
    evaluateKeyValue({
      value: frame.value,
      frames,
      results,
      openStack,
      openIndex,
      registry,
    },);
    return;
  }
  if (frame.kind === 'evaluateProperty') {
    evaluateKeyValue({
      value: readProperty({
        source: frame.source,
        key: frame.key,
      },),
      frames,
      results,
      openStack,
      openIndex,
      registry,
    },);
    return;
  }
  if (frame.kind === 'combineList') {
    closeContainer({
      container: frame.container,
      openStack,
      openIndex,
    },);
    const parts = takeResults({
      results,
      count: frame.count,
    },);
    results.push(`${frame.prefix}${parts.join(',',)}]`,);
    return;
  }
  if (frame.kind === 'combineMap') {
    closeContainer({
      container: frame.container,
      openStack,
      openIndex,
    },);
    const parts = pairResults({
      results,
      pairCount: frame.count,
      separator: '=>',
    },).toSorted();
    results.push(`M:{${parts.join(',',)}}`,);
    return;
  }
  if (frame.kind === 'combineSet') {
    closeContainer({
      container: frame.container,
      openStack,
      openIndex,
    },);
    const parts = takeResults({
      results,
      count: frame.count,
    },).toSorted();
    results.push(`S:{${parts.join(',',)}}`,);
    return;
  }
  closeContainer({
    container: frame.container,
    openStack,
    openIndex,
  },);
  const parts = pairResults({
    results,
    pairCount: frame.keyCount,
    separator: '=',
  },).toSorted();
  results.push(`o:{${parts.join(',',)}}`,);
}

/**
 Removes a finished container from the open stack and its index map.

 @param container - container whose children finished keying

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @mutates openStack - Pops the container.

 @mutates openIndex - Drops the container's entry.
 */
function closeContainer({
  container,
  openStack,
  openIndex,
}: {
  readonly container: object;
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
},): void {
  openStack.pop();
  openIndex.delete(container,);
}

/**
 Removes the last count finished keys, keeping their evaluation order.

 @param results - finished child keys in evaluation order

 @param count - how many trailing keys belong to this container

 @returns Keys in evaluation order

 @mutates results - Removes the consumed keys.
 */
function takeResults({
  results,
  count,
}: {
  readonly results: string[];
  readonly count: number;
},): string[] {
  return results.splice(
    results.length - count,
    count,
  );
}

/**
 Joins finished keys as adjacent key/value pairs.

 @param results - finished child keys in evaluation order

 @param pairCount - number of key/value pairs to consume

 @param separator - text placed between each key and value

 @returns One joined text per pair in evaluation order

 @mutates results - Removes the consumed keys.
 */
function pairResults({
  results,
  pairCount,
  separator,
}: {
  readonly results: string[];
  readonly pairCount: number;
  readonly separator: string;
},): string[] {
  const values = takeResults({
    results,
    count: pairCount * 2,
  },);
  const pairs: string[] = [];
  for (let index = 0; index < pairCount; index += 1) {
    pairs.push(`${values[index * 2] ?? ''}${separator}${values[(index * 2) + 1] ?? ''}`,);
  }
  return pairs;
}

/**
 Evaluates one value into {@link results},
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
 */
function evaluateKeyValue({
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
  const cyclePosition = openIndex.get(value,);
  if (cyclePosition !== undefined) {
    results.push(`c:${cyclePosition}`,);
    return;
  }
  const tag = valueKind(value,);
  if ((tag === 'Array') || (tag === 'Arguments')
    || (tag === 'ArrayBuffer') || (tag === 'DataView')
    || tag.endsWith('Array',)) {
    openContainer({
      value,
      openStack,
      openIndex,
    },);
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
    const pairs = [...mapEntries(value,),];
    frames.push({
      kind: 'combineMap',
      container: value,
      count: pairs.length,
    },);
    for (let index = pairs.length - 1; index >= 0; index -= 1) {
      const pair = pairs[index];
      if (pair === undefined)
        continue;
      frames.push({
        kind: 'evaluate',
        value: pair[1],
      },);
      frames.push({
        kind: 'evaluate',
        value: pair[0],
      },);
    }
    return;
  }
  if (tag === 'Set') {
    openContainer({
      value,
      openStack,
      openIndex,
    },);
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
    || (tag === 'Error') || (tag === 'String')
    || (tag === 'Number') || (tag === 'Boolean')) {
    results.push(`L:${renderValue(value,)}`,);
    return;
  }
  openContainer({
    value,
    openStack,
    openIndex,
  },);
  const keys = enumerableKeys(value,);
  frames.push({
    kind: 'combineRecord',
    container: value,
    keyCount: keys.length,
  },);
  for (let index = keys.length - 1; index >= 0; index -= 1) {
    const key = keys[index];
    if (key === undefined)
      continue;
    frames.push({
      kind: 'evaluateProperty',
      source: value,
      key,
    },);
    frames.push({
      kind: 'evaluate',
      value: key,
    },);
  }
}

/**
 Adds one container to the open stack with its cycle position.

 @param value - container about to be keyed

 @param openStack - containers currently being keyed

 @param openIndex - position of each open container

 @mutates openStack - Pushes the container.

 @mutates openIndex - Records the container's position.
 */
function openContainer({
  value,
  openStack,
  openIndex,
}: {
  readonly value: object;
  readonly openStack: object[];
  readonly openIndex: Map<object, number>;
},): void {
  openIndex.set(
    value,
    openStack.length,
  );
  openStack.push(value,);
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
