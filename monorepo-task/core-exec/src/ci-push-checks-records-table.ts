/**
 Building the record table's per-check states and its detail line from what the reads settled.

 @module
 */

import type {
  PushCheck,
  RecordState,
} from './ci-push-checks-types.ts';
import type { RecordTable, } from './ci-push-checks-records.ts';
import type { ReadNote, } from './ci-push-checks-records-run-list.ts';

/**
 The clauses of the run's log line that say which runs gave no record and why, one for each reason that applies.

 @param note - what the reads noted

 @returns the clauses, each led by its separator, or an empty string when every run was read and held records

 @example
 ```ts
 leftOutOf({ note });
 // ', 3 run(s) since 2026-12-24T13:27:13.000Z left out unread: they did not end in success or failure (replaced while waiting, cancelled or not finished)'
 ```
 */
function leftOutOf({ note, }: { readonly note: Readonly<ReadNote>; },): string {
  return [
    note.leftOut === 0
      ? ''
      : `, ${String(note.leftOut,)} run(s) since ${note.leftOutSince} left out unread: they did not end in success or failure (replaced while waiting, cancelled or not finished)`,
    note.withoutRecordSteps === 0
      ? ''
      : `, ${String(note.withoutRecordSteps,)} run(s) read held no record step and did not count against the limit`,
    note.elsewhere === 0
      ? ''
      : `, ${String(note.elsewhere,)} run(s) skipped: this head does not descend from theirs`,
    note.missing === 0
      ? ''
      : `, ${String(note.missing,)} run(s) skipped: head not in the fetched history`,
    note.countFailure === ''
      ? ''
      : `, the runs left out could not be counted: ${note.countFailure}`,
  ].join('',);
}

/**
 The table of every check's state, with the line the run's log carries.

 @param stateOf - each check's state as the reads settled it

 @param checks - every check whose record the run list may hold

 @param note - the note a failed read is recorded in

 @param addedSince - ids of checks a run read before any failed read left out of its record steps

 @returns each check's state and the detail line

 @example
 ```ts
 tableOf({ stateOf, checks, note, addedSince: new Set() });
 ```
 */
export function tableOf({
  stateOf,
  checks,
  note,
  addedSince,
}: {
  readonly stateOf: ReadonlyMap<string, RecordState>;
  readonly checks: readonly PushCheck[];
  readonly addedSince: ReadonlySet<string>;
  readonly note: ReadNote;
},): RecordTable {
  /**
   The states the reads already settled, by check id.
   */
  const settled = stateOf;
  /**
   Each check's state, in the order the checks are listed, with a check a failed read could have answered taking the
   failure.

   A failed read could not answer for two kinds of check, which stay absent. Only a push to `main` writes a record and a
   push starts no macOS or Windows job, so no run this store reads holds a pass for one. And a check that a newer run
   left out of its record steps was added after every run that could not be read.
   */
  const states: RecordState[] = checks.map(function stateOfCheck(check: PushCheck,): RecordState {
    /**
     The state the reads already settled for this check, when they settled one.
     */
    const found = settled.get(check.id,);
    if (found !== undefined) return found;
    /**
     Whether a run that could not be read may hold a pass for this check.
     */
    const mayBeHeld = (check.platform === 'linux') && (!addedSince.has(check.id,));
    return (note.failure === '') || (!mayBeHeld)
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
   The counts, then what the history held, then the runs left out and why, then what a read failed to look for.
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
    detail: `${counts}${deepened}${leftOutOf({ note, },)}${unreadable > 0
      ? `, ${String(unreadable,)} could not be looked for: ${note.failure}`
      : ''}`,
  };
}
