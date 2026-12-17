/**
 Building the record table's per-check states and its detail line from what the reads settled.

 @module
 */

import type {
  PushCheck,
  RecordState,
} from './ci-push-checks-types.ts';
import type { RecordTable, } from './ci-push-checks-records.ts';

/**
 The table of every check's state, with the line the run's log carries.

 @param stateOf - each check's state as the reads settled it

 @param checks - every check whose record the run list may hold

 @param note - the note a failed read is recorded in

 @returns each check's state and the detail line

 @example
 ```ts
 tableOf({ stateOf, checks, note });
 ```
 */
export function tableOf({
  stateOf,
  checks,
  note,
}: {
  readonly stateOf: ReadonlyMap<string, RecordState>;
  readonly checks: readonly PushCheck[];
  readonly note: {
    failure: string;
    runsRead: number;
    missing: number;
    deepening: string
  };
},): RecordTable {
  /**
   The states the reads already settled, by check id.
   */
  const settled = stateOf;
  /**
   Each check's state, in the order the checks are listed, with a check no successful read covered taking the failure.
   */
  const states: RecordState[] = checks.map(function stateOfCheck(check: PushCheck,): RecordState {
    /**
     The state the reads already settled for this check, when they settled one.
     */
    const found = settled.get(check.id,);
    if (found !== undefined) return found;
    return note.failure === ''
      ? { kind: 'absent', }
      : {
        kind: 'unreadable',
        message: note.failure,
      };
  },);
  /**
   How many checks hold a record.
   */
  const found = states.filter(function isFound(state: RecordState,): boolean {
    return state.kind === 'found';
  },)
    .length;
  /**
   How many checks no successful read covered.
   */
  const unreadable = states.filter(function isUnreadable(state: RecordState,): boolean {
    return state.kind === 'unreadable';
  },)
    .length;
  /**
   What the deepening did, as its own clause, or nothing when this read compared no history at all.
   */
  const deepened = note.deepening === ''
    ? ''
    : `; ${note.deepening}`;
  /**
   The runs the fetched history could not reach, as its own clause, or nothing when it reached every one of them.
   */
  const skipped = note.missing === 0
    ? ''
    : `, ${String(note.missing,)} run(s) skipped: head not in the fetched history`;
  /**
   The counts, then what the history held, then the runs it could not reach, then what a read failed to look for.
   */
  const counts = `${String(note.runsRead,)} run(s) read, ${String(found,)} of ${String(checks.length,)} checks hold a record`;
  return {
    stateOf: new Map(checks.map(function pairOf(
      check: PushCheck,
      at: number,
    ): readonly [
      string,
      RecordState
    ] {
      /**
       The state this check ended with, which the list above settled for every check.
       */
      const state = states[at] ?? { kind: 'absent', };
      return [
        check.id,
        state,
      ] as const;
    },),),
    detail: `${counts}${deepened}${skipped}${unreadable > 0
      ? `, ${String(unreadable,)} could not be looked for: ${note.failure}`
      : ''}`,
  };
}
