/**
 Iterative dispatcher behind {@link ./value-difference.ts}:
 shapes one compared pair and queues its children on the work stack.

 @module
 */

import {
  valueKind,
  valueRole,
} from './value-kind.ts';
import {
  describeSide,
} from './value-side-summary.ts';
import {
  type DifferenceSink,
  pushLine,
  type WalkStep,
} from './difference-sink.ts';
import type {
  EntryKeyRegistry,
} from './entry-key-registry.ts';
import {
  entryKey,
} from './value-entry-key.ts';
import {
  arrayLikeEntries,
  byteEntries,
  renderValue,
} from './value-representation.ts';
import {
  stringDifferenceLines,
} from './string-difference.ts';
import {
  walkMap,
  walkRecord,
} from './value-walk-collections.ts';
import {
  enterPair,
  isActivePair,
  leavePair,
  walkMapInto,
  type WalkTask,
} from './value-walk-children.ts';
import {
  walkLeaf,
  walkList,
} from './value-walk-leaves.ts';

//region Value walk

/**
 The entries of an ordered kind in comparison order:
 bytes for byte-bearing kinds and indexed elements otherwise.

 @param value - ordered-kind value read

 @returns Entries in comparison order

 @mutates value - Entry reads may invoke proxy traps.
 */
function orderedEntries(value: object,): readonly unknown[] {
  /**
   Display tag of the value,
   deciding whether entries are bytes or indexed elements.
   */
  const tag = valueKind(value,);
  return ((tag === 'ArrayBuffer') || (tag === 'DataView'))
    ? byteEntries(value,)
    : arrayLikeEntries(value,);
}

/**
 Walks one compared pair into the sink,
 dispatching on the shape both sides share.

 A kind mismatch names both sides by kind and size,
 matching kinds walk their structure,
 and a cycle revisited stops with no extra lines since the ancestor walk
 already names its difference.

 The walk is iterative so a deep value never overflows the call stack,
 and active ancestor pairs live in one map so each level costs no copy or
 scan of the ancestor spine.

 @param actual - value the comparison found

 @param expected - value the comparison listed

 @param prefix - text opening every line

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @mutates actual - Walking may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates expected - The same reads run over the listed value.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.

 @example
 ```ts
 walkValue({ actual: [1,], expected: [2,], prefix: '', sink, registry, },);
 ```
 */
export function walkValue({
  actual,
  expected,
  prefix,
  sink,
  registry,
}: {
  readonly actual: unknown;
  readonly expected: unknown;
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
},): void {
  /**
   Compared pairs and container closes waiting for their turn,
   driven in depth-first order so output matches the recursive walk.
   */
  const pending: WalkTask[] = [
    {
      kind: 'pair',
      step: {
        actual,
        expected,
        prefix,
      },
    },
  ];
  /**
   Container pairs on the current path, keyed by identity,
   so a self-referential pair stops on revisit while a value shared by two
   sibling keys still reports under both.
   */
  const activePairs = new Map<object, Set<object>>();

  while (pending.length > 0) {
    /**
     Next instruction to execute, when the work stack is not empty.
     */
    const task = pending.pop();
    if (task === undefined)
      continue;
    if (task.kind === 'leave') {
      leavePair({
        activePairs,
        actual: task.actual,
        expected: task.expected,
      },);
      continue;
    }
    walkStep({
      step: task.step,
      pending,
      activePairs,
      sink,
      registry,
    },);
  }
}

/**
 Walks one queued pair,
 queueing child pairs for containers so no call stack grows with depth.

 @param step - pair to compare

 @param pending - work stack receiving child pairs

 @param activePairs - container pairs on the current path

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @throws Error when an unordered role is met without Map or Set

 @mutates step - Walking may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates pending - Child pairs are queued in depth-first order.

 @mutates activePairs - Entering and leaving a container pair updates the path.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.
 */
function walkStep({
  step,
  pending,
  activePairs,
  sink,
  registry,
}: {
  readonly step: WalkStep;
  readonly pending: WalkTask[];
  readonly activePairs: Map<object, Set<object>>;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
},): void {
  /**
   Actual, expected, and prefix of the pair being walked.
   */
  const {
    actual,
    expected,
    prefix,
  } = step;
  /**
   Whether both sides are non-null objects whose structure is walked below,
   rather than leaf objects compared by one canonical key.
   */
  const bothObjects = ((typeof actual) === 'object') && (actual !== null)
    && ((typeof expected) === 'object')
    && (expected !== null);
  if (!bothObjects) {
    /**
     Whether the two non-container values share one canonical key.
     */
    const sameKey = entryKey({
      value: actual,
      registry,
    },) === entryKey({
      value: expected,
      registry,
    },);
    if (sameKey)
      return;
  }
  /**
   Kind of the value the comparison found.
   */
  const actualKind = valueKind(actual,);
  /**
   Kind of the value the comparison listed.
   */
  const expectedKind = valueKind(expected,);
  if (actualKind !== expectedKind) {
    pushLine({
      sink,
      line: `${prefix}kind differs: actual is ${describeSide(actual,)}, expected is ${describeSide(expected,)}`,
    },);
    return;
  }
  if (((typeof actual) === 'string') && ((typeof expected) === 'string')) {
    for (const line of stringDifferenceLines({
      actual,
      expected,
      prefix,
    },)) {
      pushLine({
        sink,
        line,
      },);
    }
    return;
  }
  if (((typeof actual) !== 'object') || (actual === null)
    || ((typeof expected) !== 'object')
    || (expected === null)) {
    walkLeaf({
      actual,
      expected,
      prefix,
      sink,
    },);
    return;
  }
  /**
   How both sides' kind is walked.
   */
  const role = valueRole(actual,);
  if ((role === 'leaf') && (entryKey({
    value: actual,
    registry,
  },) === entryKey({
    value: expected,
    registry,
  },)))
    return;
  if (isActivePair({
    activePairs,
    actual,
    expected,
  },)) {
    return;
  }
  if (role === 'ordered') {
    walkList({
      actual: orderedEntries(actual,),
      expected: orderedEntries(expected,),
      prefix,
      sink,
      registry,
      orderMatters: true,
    },);
    return;
  }
  if (role === 'unordered') {
    if ((actual instanceof Map) && (expected instanceof Map)) {
      walkMapInto({
        actual,
        expected,
        prefix,
        sink,
        registry,
        pending,
        activePairs,
        walk: walkMap,
      },);
      return;
    }
    if ((actual instanceof Set) && (expected instanceof Set)) {
      walkList({
        actual: [...actual],
        expected: [...expected],
        prefix,
        sink,
        registry,
        orderMatters: false,
      },);
      return;
    }
    /* v8 ignore next -- @preserve */
    throw new Error('unreachable: unordered role without Map or Set',);
  }
  if (role === 'record') {
    walkMapInto({
      actual,
      expected,
      prefix,
      sink,
      registry,
      pending,
      activePairs,
      walk: walkRecord,
    },);
    return;
  }
  walkLeaf({
    actual,
    expected,
    prefix,
    sink,
  },);
}

//endregion Value walk
