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
  closeContainer,
  pairResults,
  takeResults,
  type KeyFrame,
} from './entry-key-frames.ts';
import {
  evaluateKeyValue,
} from './entry-key-value.ts';
import type {
  EntryKeyRegistry,
} from './entry-key-registry.ts';

export {
  createEntryKeyRegistry,
} from './entry-key-registry.ts';
export type {
  EntryKeyRegistry,
} from './entry-key-registry.ts';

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
    /**
     Next instruction to execute, when the work stack is not empty.
     */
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

 @mutates frame - Evaluation may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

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
    /**
     Finished child keys for this list, in evaluation order.
     */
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
    /**
     Finished key/value pairs, sorted so map order never changes a map key.
     */
    const parts = pairResults({
      results,
      pairCount: frame.count,
      separator: '=>',
    },)
      .toSorted();
    results.push(`M:{${parts.join(',',)}}`,);
    return;
  }
  if (frame.kind === 'combineSet') {
    closeContainer({
      container: frame.container,
      openStack,
      openIndex,
    },);
    /**
     Finished set item keys, sorted so set order never changes a set key.
     */
    const parts = takeResults({
      results,
      count: frame.count,
    },)
      .toSorted();
    results.push(`S:{${parts.join(',',)}}`,);
    return;
  }
  closeContainer({
    container: frame.container,
    openStack,
    openIndex,
  },);
  /**
   Finished record member pairs, sorted so record key order never changes a record key.
   */
  const parts = pairResults({
    results,
    pairCount: frame.keyCount,
    separator: '=',
  },)
    .toSorted();
  results.push(`o:{${parts.join(',',)}}`,);
}


//endregion Canonical entry key
