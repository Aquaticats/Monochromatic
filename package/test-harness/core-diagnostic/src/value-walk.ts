/**
 Internal walks behind {@link ./value-difference.ts}:
 dispatch on shared value shape,
 list and map and record walks,
 and the leaf rendering of scalar pairs.

 Split out so the public difference module stays small;
 the walk recurses through {@link walkValue} and never imports back.

 @module
 */

import {
  readProperty,
} from './harness-frames.ts';
import {
  arrayLikeEntries,
  byteEntries,
  enumerableKeys,
  renderValue,
} from './value-representation.ts';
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
import {
  type EntryKeyRegistry,
  entryKey,
} from './value-entry-key.ts';
import {
  entryDifference,
  orderMismatches,
} from './list-difference.ts';
import {
  walkMap,
  walkRecord,
} from './value-walk-collections.ts';
import {
  stringDifferenceLines,
} from './string-difference.ts';

//region Value walk

/**
 Instruction on the difference walk's work stack:
 a pair to compare, or the close of an active container pair after its children.
 */
type WalkTask =
  | {
    readonly kind: 'pair';
    readonly step: WalkStep;
  }
  | {
    readonly kind: 'leave';
    readonly actual: object;
    readonly expected: object;
  };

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

 @mutates step.actual - Walking may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.

 @mutates step.expected - The same reads run over the listed value.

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
    && ((typeof expected) === 'object') && (expected !== null);
  if (!bothObjects) {
    if (entryKey({
      value: actual,
      registry,
    },) === entryKey({
      value: expected,
      registry,
    },))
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

/**
 Walks one container pair through its key walk,
 collecting child pairs first so the container stays active on the path while
 its children run, then queueing them in depth-first order.

 @param actual - map or record the comparison found

 @param expected - map or record the comparison listed

 @param prefix - text opening every line

 @param sink - collector for this difference computation

 @param registry - shared identity table for reference kinds

 @param pending - work stack receiving child pairs

 @param activePairs - container pairs on the current path

 @param walk - key walk for the container kind

 @mutates actual - Key and value reads may invoke getters or proxy traps.

 @mutates expected - The same reads run over the listed container.

 @mutates pending - Child pairs are queued after this pair's lines.

 @mutates activePairs - The pair is active while its children are queued.

 @mutates sink - Appends lines or counts them past the cap.

 @mutates registry - Reference kinds mint identity tokens.
 */
function walkMapInto<ActualType extends object, ExpectedType extends object>({
  actual,
  expected,
  prefix,
  sink,
  registry,
  pending,
  activePairs,
  walk,
}: {
  readonly actual: ActualType;
  readonly expected: ExpectedType;
  readonly prefix: string;
  readonly sink: DifferenceSink;
  readonly registry: EntryKeyRegistry;
  readonly pending: WalkTask[];
  readonly activePairs: Map<object, Set<object>>;
  readonly walk: (parameters: {
    readonly actual: ActualType;
    readonly expected: ExpectedType;
    readonly prefix: string;
    readonly sink: DifferenceSink;
    readonly registry: EntryKeyRegistry;
    readonly scheduleChild: (step: WalkStep,) => void;
  }) => void;
},): void {
  /**
   Child pairs collected in visit order before queueing.
   */
  const children: WalkStep[] = [];
  enterPair({
    activePairs,
    actual,
    expected,
  },);
  walk({
    actual,
    expected,
    prefix,
    sink,
    registry,
    scheduleChild: function collectChild(child,) {
      children.push(child,);
    },
  },);
  pending.push({
    kind: 'leave',
    actual,
    expected,
  },);
  for (let index = children.length - 1; index >= 0; index -= 1) {
    const child = children[index];
    if (child !== undefined) {
      pending.push({
        kind: 'pair',
        step: child,
      },);
    }
  }
}

/**
 Records one container pair as active on the current path.

 @param activePairs - container pairs on the current path

 @param actual - first container of the pair

 @param expected - second container of the pair

 @mutates activePairs - Adds the pair to the active map.
 */
function enterPair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): void {
  const seen = activePairs.get(actual,);
  if (seen === undefined)
    activePairs.set(
      actual,
      new Set([expected,],),
    );
  else
    seen.add(expected,);
}

/**
 Drops one container pair from the active path.

 @param activePairs - container pairs on the current path

 @param actual - first container of the pair

 @param expected - second container of the pair

 @mutates activePairs - Removes the pair and any empty actual entry.
 */
function leavePair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): void {
  const seen = activePairs.get(actual,);
  if (seen === undefined)
    return;
  seen.delete(expected,);
  if (seen.size === 0)
    activePairs.delete(actual,);
}

/**
 Reports whether one container pair is already on the current path.

 @param activePairs - container pairs on the current path

 @param actual - first container of the pair

 @param expected - second container of the pair

 @returns Whether the pair is active

 @example
 ```ts
 isActivePair({ activePairs, actual: {}, expected: {}, }); // false
 ```
 */
function isActivePair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): boolean {
  return activePairs.get(actual,)
    ?.has(expected,) === true;
}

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
 */
function walkLeaf({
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
 */
function walkList({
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
