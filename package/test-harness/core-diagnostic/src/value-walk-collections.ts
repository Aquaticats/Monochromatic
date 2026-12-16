/**
 Key-by-key walks behind {@link ./value-walk.ts}:
 maps and records,
 each recursing into values both sides hold differently.

 Split out so each walk file stays under the line limit;
 the recursion arrives as {@link WalkChild} so this module never
 imports the dispatcher back.

 @module
 */

import {
  readPropertyOutcome,
} from './harness-frames.ts';
import {
  enumerableKeys,
  renderValue,
  UNREPRESENTABLE,
} from './value-representation.ts';
import {
  type EntryKeyRegistry,
  entryKey,
} from './value-entry-key.ts';
import {
  type Ancestors,
  type DifferenceSink,
  pushLine,
} from './difference-sink.ts';

/**
 Signature of the recursion the dispatcher hands in,
 matching the dispatcher's destructured parameter.
 */
export type WalkChild = (parameters: {
  readonly actual: unknown;
  readonly expected: unknown;
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
  readonly ancestors: Ancestors;
}) => void;


/**
 Walks two maps key by key,
 naming keys one side holds without the other
 and recursing into values both hold differently.

 Map keys pair by deep equality copy for copy,
 matching how chai's deep equality matches them,
 so two distinct deep-equal expected keys never overwrite each other.

 @param actual - map the comparison found

 @param expected - map the comparison listed

 @param prefix - text opening every line

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @param ancestors - container pairs being walked above this one

 @param walkChild - recursion into shared values, handed in so this module never imports the dispatcher

 @mutates actual - Key and value reads may invoke getters or proxy traps.

 @mutates expected - The same reads run over the listed map.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.

 @example
 ```ts
 walkMap({ actual: m1, expected: m2, prefix: '', sink, registry, ancestors: [], walkChild, },);
 ```
 */
export function walkMap({
  actual,
  expected,
  prefix,
  sink,
  registry,
  ancestors,
  walkChild,
}: {
  readonly actual: ReadonlyMap<unknown, unknown>;
  readonly expected: ReadonlyMap<unknown, unknown>;
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
  readonly ancestors: Ancestors;
  readonly walkChild: WalkChild;
},): void {
  /**
   Expected keys grouped by their pairing key,
   preserving every deep-equal duplicate so each actual key pairs with one and the rest report as extra.
   */
  const expectedByKey = new Map<string, unknown[]>();
  for (const key of expected.keys()) {
    /**
     Pairing key shared by deep-equal map keys.
     */
    const keyKey = entryKey({
      value: key,
      registry,
    },);
    /**
     Deep-equal expected keys already queued under this pairing key, if any.
     */
    const group = expectedByKey.get(keyKey,);
    if (group === undefined) {
      expectedByKey.set(
        keyKey,
        [key,],
      );
    }
    else {
      group.push(key,);
    }
  }
  /**
   Actual keys paired one for one with their expected counterparts,
   actual order preserved for the recursion below.
   */
  const shared: {
    readonly actualKey: unknown;
    readonly expectedKey: unknown;
  }[] = [];
  for (const key of actual.keys()) {
    /**
     Expected keys still awaiting a pair with this pairing key.
     */
    const expectedKeys = expectedByKey.get(entryKey({
      value: key,
      registry,
    },),);
    if ((expectedKeys === undefined) || (expectedKeys.length === 0)) {
      pushLine({
        sink,
        line: `${prefix}only in actual: ${renderValue(key,)} => ${renderValue(actual.get(key,),)}`,
      },);
      continue;
    }
    /**
     One expected key consumed by this actual key,
     leaving any duplicate deep-equal expected keys to report as extra.
     */
    const expectedKey = expectedKeys.shift();
    shared.push({
      actualKey: key,
      expectedKey,
    },);
  }
  for (const keys of expectedByKey.values()) {
    for (const key of keys) {
      pushLine({
        sink,
        line: `${prefix}only in expected: ${renderValue(key,)} => ${renderValue(expected.get(key,),)}`,
      },);
    }
  }
  for (const pair of shared) {
    walkChild({
      actual: actual.get(pair.actualKey,),
      expected: expected.get(pair.expectedKey,),
      prefix: `${prefix}${renderValue(pair.actualKey,)}: `,
      sink,
      registry,
      ancestors,
    },);
  }
}

//endregion List walk

//region Record walk

/**
 Renders one record property value for an only-side or unreadable line,
 degrading a throwing getter to the unrepresentable marker.

 @param source - record holding the property

 @param key - own enumerable key to read

 @returns Rendered value or the unrepresentable marker

 @mutates source - Reading the property may invoke getters or proxy traps.
 */
function recordPropertyText({
  source,
  key,
}: {
  readonly source: object;
  readonly key: string | symbol;
},): string {
  /**
   Defensive read separating an unreadable getter from a readable value.
   */
  const read = readPropertyOutcome({
    source,
    key,
  },);
  return read.readable
    ? renderValue(read.value,)
    : UNREPRESENTABLE;
}

/**
 Walks two records key by key,
 naming keys one side holds without the other
 and recursing into values both hold differently.

 Keys pair by identity,
 matching how chai's deep equality matches symbol keys,
 and only own enumerable keys enter the walk,
 the only keys chai's deep equality reads.

 @param actual - record the comparison found

 @param expected - record the comparison listed

 @param prefix - text opening every line

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @param ancestors - container pairs being walked above this one

 @param walkChild - recursion into shared values, handed in so this module never imports the dispatcher

 @mutates actual - Key and value reads may invoke getters or proxy traps.

 @mutates expected - The same reads run over the listed record.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.

 @example
 ```ts
 walkRecord({ actual: { a: 1, }, expected: { a: 2, }, prefix: '', sink, registry, ancestors: [], walkChild, },);
 ```
 */
export function walkRecord({
  actual,
  expected,
  prefix,
  sink,
  registry,
  ancestors,
  walkChild,
}: {
  readonly actual: object;
  readonly expected: object;
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
  readonly ancestors: Ancestors;
  readonly walkChild: WalkChild;
},): void {
  /**
   Keys the expected record holds, by pairing key,
   so each actual key finds its counterpart or proves itself extra.
   */
  const expectedByKey = new Map<string, string | symbol>();
  for (const key of enumerableKeys(expected,)) {
    expectedByKey.set(
      entryKey({
        value: key,
        registry,
      },),
      key,
    );
  }
  /**
   Keys both records hold,
   actual order preserved for the recursion below.
   */
  const shared: (string | symbol)[] = [];
  for (const key of enumerableKeys(actual,)) {
    /**
     Text labelling the key on every line naming it.
     */
    const label = renderValue(key,);
    if (expectedByKey.has(entryKey({
      value: key,
      registry,
    },))) {
      shared.push(key,);
      continue;
    }
    pushLine({
      sink,
      line: `${prefix}key ${label}: only in actual: ${recordPropertyText({
        source: actual,
        key,
      },)}`,
    },);
  }
  for (const [keyKey, key] of expectedByKey) {
    /**
     Text labelling the key on every line naming it.
     */
    const label = renderValue(key,);
    /**
     Whether some shared key already pairs with this expected key.
     */
    const paired = shared.some(function isSameKey(known,) {
      return entryKey({
        value: known,
        registry,
      },) === keyKey;
    },);
    if (paired)
      continue;
    pushLine({
      sink,
      line: `${prefix}key ${label}: only in expected: ${recordPropertyText({
        source: expected,
        key,
      },)}`,
    },);
  }
  for (const key of shared) {
    /**
     Defensive read of both sides so a throwing getter degrades to a marker line instead of crashing the formatter.
     */
    const actualRead = readPropertyOutcome({
      source: actual,
      key,
    },);
    /**
     Defensive read of the expected side's value for the same key.
     */
    const expectedRead = readPropertyOutcome({
      source: expected,
      key,
    },);
    if ((!actualRead.readable) || (!expectedRead.readable)) {
      pushLine({
        sink,
        line: `${prefix}key ${renderValue(key,)}: actual ${actualRead.readable
          ? renderValue(actualRead.value,)
          : UNREPRESENTABLE} and expected ${expectedRead.readable
          ? renderValue(expectedRead.value,)
          : UNREPRESENTABLE}`,
      },);
      continue;
    }
    walkChild({
      actual: actualRead.value,
      expected: expectedRead.value,
      prefix: `${prefix}key ${renderValue(key,)}: `,
      sink,
      registry,
      ancestors,
    },);
  }
}

//endregion Record walk
