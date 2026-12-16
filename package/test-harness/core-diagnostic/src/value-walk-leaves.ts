/**
 Leaf and list rendering behind {@link ./value-walk.ts}: unequal scalar pairs,
 list membership, and order reports.

 @module
 */

import {
  renderValue,
} from './value-representation.ts';
import {
  type DifferenceSink,
  pushLine,
} from './difference-sink.ts';
import type {
  EntryKeyRegistry,
} from './entry-key-registry.ts';
import {
  entryDifference,
  orderMismatches,
} from './list-difference.ts';

//region Leaf rendering

/**
 Walks two unequal leaves of one kind,
 printing both values where their renderings differ
 and naming a reference difference where they render alike.

 @param actual - value the comparison found

 @param expected - value the comparison listed

 @param prefix - text opening the line

 @param sink - collector for this difference computation

 @mutates actual - Rendering may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates expected - The same reads run over the listed value.

 @mutates sink - Appends the line or counts it past the cap.
 
 @example
 ```ts
 walkLeaf({ actual: 1, expected: 2, prefix: '', sink, });
 ```
 */
export function walkLeaf({
  actual,
  expected,
  prefix,
  sink,
}: {
  readonly actual: unknown;
  readonly expected: unknown;
  readonly prefix: string;
  readonly sink: DifferenceSink;
},): void {
  /**
   Rendering of the value the comparison found.
   */
  const actualText = renderValue(actual,);
  /**
   Rendering of the value the comparison listed.
   */
  const expectedText = renderValue(expected,);
  if (actualText === expectedText) {
    pushLine({
      sink,
      line: `${prefix}different references with the same rendering: ${actualText}`,
    },);
    return;
  }
  pushLine({
    sink,
    line: `${prefix}actual ${actualText} and expected ${expectedText}`,
  },);
}

//endregion Value walk

//region List walk

/**
 Walks two entry lists copy for copy,
 naming entries one side holds without the other
 and naming diverging positions when the entries match in another order.

 Order only speaks up for order-sensitive kinds,
 since unordered kinds never fail on order alone.

 @param actual - entries the comparison found

 @param expected - entries the comparison listed

 @param prefix - text opening every line

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @param orderMatters - whether the kind compares positionally

 @mutates actual - Keying may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates expected - The same reads run over the listed entries.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.
 
 @example
 ```ts
 walkList({ actual: [1,], expected: [2,], prefix: '', sink, registry, orderMatters: true, });
 ```
 */
export function walkList({
  actual,
  expected,
  prefix,
  sink,
  registry,
  orderMatters,
}: {
  readonly actual: readonly unknown[];
  readonly expected: readonly unknown[];
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
  readonly orderMatters: boolean;
},): void {
  /**
   Copy-for-copy difference between the two entry lists.
   */
  const difference = entryDifference({
    actual,
    expected,
    registry,
  },);
  for (const entry of difference.actualNotExpected) {
    pushLine({
      sink,
      line: `${prefix}only in actual: ${renderValue(entry,)}`,
    },);
  }
  for (const entry of difference.expectedNotActual) {
    pushLine({
      sink,
      line: `${prefix}only in expected: ${renderValue(entry,)}`,
    },);
  }
  if ((!orderMatters) || (!difference.reordered))
    return;
  pushLine({
    sink,
    line: `${prefix}the same entries sit in another order`,
  },);
  for (const mismatch of orderMismatches({
    actual,
    expected,
    registry,
  },)) {
    pushLine({
      sink,
      line: `${prefix}at position ${mismatch.index}: actual ${renderValue(mismatch.actual,)} and expected ${renderValue(mismatch.expected,)}`,
    },);
  }
}
