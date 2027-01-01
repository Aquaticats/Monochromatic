/**
 Active ancestor pairs and container child queueing for the iterative
 difference walk.

 @module
 */

import {
  type DifferenceSink,
  pushLine,
  type WalkStep,
} from './difference-sink.ts';
import type {
  EntryKeyRegistry,
} from './entry-key-registry.ts';

//region Value walk

/**
 Instruction on the difference walk's work stack:
 a pair to compare, or the close of an active container pair after its children.
 */
export type WalkTask =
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
 
 @example
 ```ts
 walkMapInto({ actual, expected, prefix: '', sink, registry, pending, activePairs, walk: walkMap, });
 ```
 */
export function walkMapInto<ActualType extends object, ExpectedType extends object>({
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
    /**
     Child pair queued next, when the index is in range.
     */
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
 
 @example
 ```ts
 enterPair({ activePairs, actual, expected, });
 ```
 */
export function enterPair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): void {
  /**
   Expected counterparts already active for this actual container.
   */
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
 
 @example
 ```ts
 leavePair({ activePairs, actual, expected, });
 ```
 */
export function leavePair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): void {
  /**
   Expected counterparts active for this actual container.
   */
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
export function isActivePair({
  activePairs,
  actual,
  expected,
}: {
  readonly activePairs: Map<object, Set<object>>;
  readonly actual: object;
  readonly expected: object;
},): boolean {
  /**
   Expected counterparts active for this actual container.
   */
  const seen = activePairs.get(actual,);
  return seen?.has(expected,) === true;
}


//endregion Value walk
